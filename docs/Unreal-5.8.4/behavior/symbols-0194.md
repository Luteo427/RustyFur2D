# Записи 193001–194000

[По модулям](README.md) · [Предыдущий том](symbols-0193.md) · [Следующий том](symbols-0195.md)

<a id="sym-193001"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FPatchMesh::GetSingleContent

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 393 · function

```
bool UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FPatchMesh::GetSingleContent(FAlDagNodePtr & OutMeshNode)
```

AST · строки 393–404

```
395 Если (MeshNodes.Num() == 1)
397   Объявляет — FAlDagNodePtr& MeshNode = MeshNodes.Last();
398   Записывает в OutMeshNode значение MoveTemp(MeshNode)
399   Вызывает MeshNodes.SetNum(0, EAllowShrinking::No)
400   Возвращает true
403 Возвращает false
```

<a id="sym-193002"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FPatchMesh::GetName

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 406 · function

```
const FString & UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FPatchMesh::GetName() const
```

Границы Ctags · строки 406–406

```
406 Возвращает Name
```

<a id="sym-193003"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FPatchMesh::GetHash

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 408 · function

```
uint32 UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FPatchMesh::GetHash() const
```

AST · строки 408–408

```
408 Возвращает Hash
```

<a id="sym-193004"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FPatchMesh::GetUniqueID

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 410 · function

```
const FString & UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FPatchMesh::GetUniqueID() const
```

Границы Ctags · строки 410–410

```
410 Возвращает UniqueID
```

<a id="sym-193005"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FPatchMesh::GetLayer

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 412 · function

```
const TAlObjectPtr<AlLayer> & UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FPatchMesh::GetLayer() const
```

Границы Ctags · строки 412–412

```
412 Возвращает Layer
```

<a id="sym-193006"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FPatchMesh::AddMeshNode

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 414 · function

```
void UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FPatchMesh::AddMeshNode(FAlDagNodePtr & MeshNode)
```

AST · строки 414–418

```
416 Вызывает ensureWire(Layer == MeshNode.GetLayer())
417 Вызывает MeshNodes.Add(MeshNode)
```

<a id="sym-193007"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FPatchMesh::IterateOnMeshNodes

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 420 · function

```
void UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FPatchMesh::IterateOnMeshNodes(const TFunction<void (const FAlDagNodePtr & MeshNode)> & Callback) const
```

AST · строки 420–426

```
422 Перебор — for (const FAlDagNodePtr& MeshNode : MeshNodes)
424   Вызывает Callback(MeshNode)
```

<a id="sym-193008"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FPatchMesh::Initialize

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 428 · prototype

```
bool UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FPatchMesh::Initialize()
```

[Разбор связанной реализации](symbols-0193.md#sym-192951)

<a id="sym-193009"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FBodyNode::FBodyNode

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 442 · function

```
UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FBodyNode::FBodyNode(const FString & InName,TAlObjectPtr<AlLayer> & InLayer,int32 Count)
```

AST · строки 442–447

```
443 Инициализирует — : Name(InName) , Layer(InLayer)
446 Вызывает DagNodes.Reserve(Count)
```

<a id="sym-193010"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FBodyNode::HasContent

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 449 · function

```
bool UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FBodyNode::HasContent()
```

AST · строки 449–452

```
451 Возвращает Initialize() && !DagNodes.IsEmpty()
```

<a id="sym-193011"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FBodyNode::HasSingleContent

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 454 · function

```
bool UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FBodyNode::HasSingleContent() const
```

AST · строки 454–457

```
456 Возвращает DagNodes.Num() == 1
```

<a id="sym-193012"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FBodyNode::GetSingleContent

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 459 · function

```
bool UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FBodyNode::GetSingleContent(FAlDagNodePtr & OutDagNode) const
```

AST · строки 459–470

```
461 Если (HasSingleContent())
463   Объявляет — FAlDagNodePtr& DagNode = DagNodes.Last();
464   Записывает в OutDagNode значение MoveTemp(DagNode)
465   Вызывает DagNodes.SetNum(0, EAllowShrinking::No)
466   Возвращает true
469 Возвращает false
```

<a id="sym-193013"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FBodyNode::GetName

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 472 · function

```
const FString & UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FBodyNode::GetName() const
```

Границы Ctags · строки 472–472

```
472 Возвращает Name
```

<a id="sym-193014"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FBodyNode::GetHash

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 474 · function

```
uint32 UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FBodyNode::GetHash() const
```

AST · строки 474–474

```
474 Возвращает Hash
```

<a id="sym-193015"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FBodyNode::GetUniqueID

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 476 · function

```
const FString & UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FBodyNode::GetUniqueID() const
```

Границы Ctags · строки 476–476

```
476 Возвращает UniqueID
```

<a id="sym-193016"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FBodyNode::GetLayer

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 478 · function

```
const TAlObjectPtr<AlLayer> & UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FBodyNode::GetLayer() const
```

Границы Ctags · строки 478–478

```
478 Возвращает Layer
```

<a id="sym-193017"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FBodyNode::AddNode

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 480 · prototype

```
bool UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FBodyNode::AddNode(FAlDagNodePtr & DagNode)
```

[Разбор связанной реализации](symbols-0193.md#sym-192955)

<a id="sym-193018"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FBodyNode::IterateOnDagNodes

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 482 · function

```
void UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FBodyNode::IterateOnDagNodes(const TFunction<void (const FAlDagNodePtr &)> & Callback) const
```

AST · строки 482–491

```
484 Перебор — for (const FAlDagNodePtr& DagNode : DagNodes)
486   Если (DagNode)
488     Вызывает Callback(DagNode)
```

<a id="sym-193019"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FBodyNode::IterateOnSlotIndices

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 493 · function

```
void UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FBodyNode::IterateOnSlotIndices(const TFunction<void (int SlotIndex,const TAlObjectPtr<AlShader> & Shader)> & Callback) const
```

AST · строки 493–499

```
495 Перебор — for (const TPair<int, TAlObjectPtr<AlShader>>& Entry : SlotIndexToShader)
497   Вызывает Callback(Entry.Key, Entry.Value)
```

<a id="sym-193020"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FBodyNode::Initialize

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 501 · prototype

```
bool UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FBodyNode::Initialize()
```

[Разбор связанной реализации](symbols-0193.md#sym-192953)

<a id="sym-193021"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FBodyNode::GetSlotIndex

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 503 · prototype

```
int32 UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FBodyNode::GetSlotIndex(const FAlDagNodePtr & DagNode)
```

[Разбор связанной реализации](symbols-0193.md#sym-192952)

<a id="sym-193022"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FDagNodeGeometry::FDagNodeGeometry

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 540 · function

```
UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FDagNodeGeometry::FDagNodeGeometry(int32 InType,EAliasObjectReference InReference,const FAlDagNodePtr & InDagNode)
```

AST · строки 540–545

```
541 Инициализирует — : DagNode(InDagNode)
543 Записывает в Type значение InType
544 Записывает в Reference значение InReference
```

<a id="sym-193023"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FBodyNodeGeometry::FBodyNodeGeometry

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 552 · function

```
UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FBodyNodeGeometry::FBodyNodeGeometry(int32 InType,EAliasObjectReference InReference,const TSharedPtr<FBodyNode> & InBodyNode)
```

AST · строки 552–557

```
554 Записывает в Type значение InType
555 Записывает в Reference значение InReference
556 Записывает в BodyNode значение InBodyNode
```

<a id="sym-193024"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::OpenModelUtils::GetCsvLayerString

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 563 · prototype

```
bool UE_DATASMITHWIRETRANSLATOR_NAMESPACE::OpenModelUtils::GetCsvLayerString(const TAlObjectPtr<AlLayer> & Layer,FString & CsvString)
```

[Разбор связанной реализации](symbols-0193.md#sym-192957)

Комментарий исходника

```
Following layer hierarchy, get list of layers an actor would be in as a csv string
```

<a id="sym-193025"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::OpenModelUtils::ActorHasContent

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 565 · prototype

```
bool UE_DATASMITHWIRETRANSLATOR_NAMESPACE::OpenModelUtils::ActorHasContent(const TSharedPtr<IDatasmithActorElement> & ActorElement)
```

[Разбор связанной реализации](symbols-0193.md#sym-192958)

<a id="sym-193026"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::OpenModelUtils::IsValidActor

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 567 · prototype

```
bool UE_DATASMITHWIRETRANSLATOR_NAMESPACE::OpenModelUtils::IsValidActor(const TSharedPtr<IDatasmithActorElement> & ActorElement)
```

[Разбор связанной реализации](symbols-0193.md#sym-192959)

<a id="sym-193027"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::OpenModelUtils::UuidToString

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 569 · function

```
FString UE_DATASMITHWIRETRANSLATOR_NAMESPACE::OpenModelUtils::UuidToString(const uint32 & Uuid)
```

AST · строки 569–572

```
571 Возвращает FString::Printf(TEXT("0x%08x"), Uuid)
```

<a id="sym-193028"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::OpenModelUtils::GetTypeHash

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 574 · function

```
uint32 UE_DATASMITHWIRETRANSLATOR_NAMESPACE::OpenModelUtils::GetTypeHash(AlPersistentID & GroupNodeId)
```

AST · строки 574–579

```
576 Объявляет — int IdA, IdB, IdC, IdD;
577 Вызывает GroupNodeId.id(IdA, IdB, IdC, IdD)
578 Возвращает HashCombine(IdA, HashCombine(IdB, HashCombine(IdC, IdD)))
```

<a id="sym-193029"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::OpenModelUtils::GetAlDagNodeUuid

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 581 · function

```
uint32 UE_DATASMITHWIRETRANSLATOR_NAMESPACE::OpenModelUtils::GetAlDagNodeUuid(AlDagNode & DagNode)
```

AST · строки 581–591

```
583 Если (DagNode.hasPersistentID() == sSuccess)
585   Объявляет — AlPersistentID* PersistentID;
586   Вызывает DagNode.persistentID(PersistentID)
587   Возвращает GetTypeHash(*PersistentID)
589 Объявляет — FString Label(StringCast<TCHAR>(DagNode.name()).Get());
590 Возвращает GetTypeHash(Label)
```

<a id="sym-193030"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::OpenModelUtils::TransferAlMeshToMeshDescription

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 593 · prototype

```
bool UE_DATASMITHWIRETRANSLATOR_NAMESPACE::OpenModelUtils::TransferAlMeshToMeshDescription(const AlMesh & Mesh,const TCHAR * SlotMaterialName,FMeshDescription & MeshDescription,CADLibrary::FMeshParameters & SymmetricParameters,const bool bMerge=false)
```

[Разбор связанной реализации](symbols-0193.md#sym-192960)

<a id="sym-193031"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::OpenModelUtils::TesselateDagLeaf

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 595 · prototype

```
FAlDagNodePtr UE_DATASMITHWIRETRANSLATOR_NAMESPACE::OpenModelUtils::TesselateDagLeaf(const AlDagNode & DagLeaf,ETesselatorType TessType,double Tolerance)
```

[Разбор связанной реализации](symbols-0193.md#sym-192961)

<a id="sym-193032"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::OpenModelUtils::GetMeshParameters

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/OpenModelUtils.h, строка 597 · prototype

```
CADLibrary::FMeshParameters UE_DATASMITHWIRETRANSLATOR_NAMESPACE::OpenModelUtils::GetMeshParameters(const TAlObjectPtr<AlLayer> & Layer)
```

[Разбор связанной реализации](symbols-0193.md#sym-192962)

<a id="sym-193033"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::MakeMeshVisible

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 81 · prototype

```
void UE_DATASMITHWIRETRANSLATOR_NAMESPACE::MakeMeshVisible(FMeshDescription & MeshDescription)
```

[Разбор связанной реализации](symbols-0194.md#sym-193075)

<a id="sym-193034"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::CreateShaderColorFromShaderName

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 170 · function

```
FColor UE_DATASMITHWIRETRANSLATOR_NAMESPACE::CreateShaderColorFromShaderName(const FString & ShaderName)
```

AST · строки 170–177

```
172 Объявляет — const uint32 ShaderHash = FCrc::Strihash_DEPRECATED(*ShaderName);
173 Объявляет — const uint32 Red = (ShaderHash & 0xff000000) >> 24;
174 Объявляет — const uint32 Green = (ShaderHash & 0x00ff0000) >> 16;
175 Объявляет — const uint32 Blue = (ShaderHash & 0x0000ff00) >> 8;
176 Возвращает FColor(Red, Green, Blue)
```

<a id="sym-193035"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::CreateShaderId

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 179 · function

```
int32 UE_DATASMITHWIRETRANSLATOR_NAMESPACE::CreateShaderId(const FColor & ShaderColor)
```

AST · строки 179–182

```
181 Возвращает FMath::Abs((int32)GetTypeHash(ShaderColor))
```

<a id="sym-193036"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::GetSceneFileHash

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 184 · function

```
uint32 UE_DATASMITHWIRETRANSLATOR_NAMESPACE::GetSceneFileHash(const FString & FullPath,const FString & FileName)
```

AST · строки 184–196

```
186 Объявляет — FFileStatData FileStatData = IFileManager::Get().GetStatData(*FullPath);
188 Объявляет — int64 FileSize = FileStatData.FileSize;
189 Объявляет — FDateTime ModificationTime = FileStatData.ModificationTime;
191 Объявляет — uint32 FileHash = GetTypeHash(FileName);
192 Записывает в FileHash значение HashCombine(FileHash, GetTypeHash(FileSize))
193 Записывает в FileHash значение HashCombine(FileHash, GetTypeHash(ModificationTime))
195 Возвращает FileHash
```

<a id="sym-193037"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::GetConsoleBoolValue

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 198 · function

```
bool UE_DATASMITHWIRETRANSLATOR_NAMESPACE::GetConsoleBoolValue(const TCHAR * CVarName,bool bDefault)
```

AST · строки 198–202

```
200 Объявляет — const IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(CVarName);
201 Возвращает ConsoleVariable ? ConsoleVariable->GetBool() : bDefault
```

<a id="sym-193038"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::Initialize

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 204 · function

```
bool UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::Initialize(const TCHAR * InSceneFullName)
```

AST · строки 204–230

```
206 Если (InSceneFullName)
208   Объявляет — statusCode Status = AlUniverse::initialize();
209   Если (Status != sSuccess && Status != sAlreadyCreated)
211     Вызывает UE_LOGF(LogWireInterface, Error, "Cannot initialize OpenModel SDK. Import is aborted.")
212     Возвращает false
215   Объявляет — const TStringConversion Result = StringCast<ANSICHAR>(InSceneFullName);
216   Объявляет — char OpenModelVersion[10];
217   Если (bool(AlUniverse::isWireFile(Result.Get(), OpenModelVersion)))
219     Записывает в SceneFullPath значение InSceneFullName
220     Записывает в SceneVersion значение StringCast<TCHAR>(OpenModelVersion).Get()
222   Иначе
224     Вызывает UE_LOGF(LogWireInterface, Error, "Cannot load %ls with the selected OpenModel SDK.", InSceneFullName)
225     Возвращает false
229 Возвращает true
```

<a id="sym-193039"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::~FWireTranslatorImpl

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 232 · function

```
UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::~FWireTranslatorImpl()
```

AST · строки 232–261

```
234 Если (bSceneLoaded)
236   Вызывает FLayerContainer::Reset()
237   Вызывает MeshElementToParametricNode.Reset()
238   Вызывает MeshElementToMeshNode.Reset()
239   Вызывает MeshElementToBodyNode.Reset()
240   Вызывает MeshElementToPatchMesh.Reset()
241   Вызывает EncounteredNodes.Reset()
242   Ветка препроцессора — #if WIRE_MEMORY_CHECK
243     Если (!ensure(AllocatedObjects == 0))
245       Перебор — for (AlObject* Object : ObjectSet)
247         Если (AlIsValid(Object))
249           Объявляет — AlObjectType Type = Object->type();
250           Вызывает printf(">>> %d\n", Type)
252         Иначе
254           Вызывает ensure(false)
260 Записывает в bSceneLoaded значение false
```

<a id="sym-193040"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::SetImportSettings

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 263 · function

```
void UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::SetImportSettings(const FWireSettings & Settings)
```

AST · строки 263–271

```
265 Записывает в WireSettings значение Settings
266 Записывает в WireSettings.bUseCADKernel значение !CADLibrary::FImportParameters::bGDisableCADKernelTessellation
267 Если (CADModelConverter)
269   Вызывает CADModelConverter->SetImportParameters(Settings.ChordTolerance, Settings.MaxEdgeLength, Settings.NormalTolerance, (CADLibrary::EStitchingTechnique)Settings.StitchingTechnique)
```

<a id="sym-193041"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::Load

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 274 · function

```
bool UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::Load(TSharedPtr<IDatasmithScene> InScene)
```

AST · строки 274–361

```
276 Вызывает UE_LOGF(LogWireInterface, Display, "CAD translation [%ls].", *SceneFullPath)
277 Вызывает UE_LOGF(LogWireInterface, Display, " - File version:         Alias %ls", *SceneVersion)
278 Вызывает UE_LOGF(LogWireInterface, Display, " - Parsing Library:      Alias %ls", *AliasSdkVersion)
279 Вызывает UE_LOGF(LogWireInterface, Display, " - Tessellation Library: %ls", WireSettings.bUseCADKernel ? TEXT("CADKernel") : TEXT("TechSoft"))
281 Вызывает UE_LOGF(LogWireInterface, Display, " - Translation parameters:")
282 Вызывает UE_LOGF(LogWireInterface, Display, "     - Merge By Group:      %ls", WireSettings.bMergeGeometryByGroup ? TEXT("True") : TEXT("False"))
283 Вызывает UE_LOGF(LogWireInterface, Display, "     - Layer As actor:      %ls", WireSettings.bUseLayerAsActor ? TEXT("True") : TEXT("False"))
285 Вызывает UE_LOGF(LogWireInterface, Display, " - Tessellation parameters:")
286 Вызывает UE_LOGF(LogWireInterface, Display, "     - ChordTolerance:      %lf", WireSettings.ChordTolerance)
287 Вызывает UE_LOGF(LogWireInterface, Display, "     - MaxEdgeLength:       %lf", WireSettings.MaxEdgeLength)
288 Вызывает UE_LOGF(LogWireInterface, Display, "     - MaxNormalAngle:      %lf", WireSettings.NormalTolerance)
290 Объявляет — FString StitchingTechnique;
291 Выбор ветви — switch (WireSettings.StitchingTechnique)
293   Ветка EDatasmithCADStitchingTechnique::StitchingHeal
294     Записывает в StitchingTechnique значение TEXT("Heal")
295     Выходит из ближайшего цикла или switch — break;
296   Ветка EDatasmithCADStitchingTechnique::StitchingSew
297     Записывает в StitchingTechnique значение TEXT("Sew")
298     Выходит из ближайшего цикла или switch — break;
299   Ветка default
300     Записывает в StitchingTechnique значение TEXT("None")
301     Выходит из ближайшего цикла или switch — break;
303 Вызывает UE_LOGF(LogWireInterface, Display, "     - StitchingTechnique:  %ls", *StitchingTechnique)
304 Вызывает UE_LOGF(LogWireInterface, Display, "     - GeometricTolerance:  %lf", WireSettings.GetGeometricTolerance())
305 Вызывает UE_LOGF(LogWireInterface, Display, "     - Stitching Tolerance: %lf", WireSettings.GetStitchingTolerance())
317 Записывает в DatasmithScene значение InScene
319 Объявляет — const FString AliasProductVersion = FString::Printf(TEXT("Alias %s"), *AliasSdkVersion);
320 Вызывает DatasmithScene->SetHost(TEXT("Alias"))
321 Вызывает DatasmithScene->SetVendor(TEXT("Autodesk"))
322 Вызывает DatasmithScene->SetProductName(TEXT("Alias Tools"))
323 Вызывает DatasmithScene->SetExporterSDKVersion(*AliasSdkVersion)
324 Вызывает DatasmithScene->SetProductVersion(*AliasProductVersion)
326 Записывает в WireSettings.bAliasUseNative значение GetConsoleBoolValue(TEXT("ds.Wiretranslator.UseNative"), false)
327 Если (!WireSettings.bAliasUseNative)
329   Объявляет — CADLibrary::FImportParameters ImportParameters;
330   Если (CADLibrary::FImportParameters::bGDisableCADKernelTessellation)
332     Записывает в CADModelConverter значение MakeShared<FAliasModelToTechSoftConverter>(ImportParameters)
334   Иначе
336     Записывает в CADModelConverter значение MakeShared<FAliasModelToCADKernelConverter>(WireSettings, ImportParameters)
339 Иначе
342   Записывает в WireSettings.bMergeGeometryByGroup значение false
346 Объявляет — statusCode Status = AlUniverse::initialize();
347 Если (Status != sSuccess && Status != sAlreadyCreated)
349   Вызывает UE_LOGF(LogWireInterface, Error, "Cannot initialize OpenModel SDK. Import is aborted.")
350   Возвращает false
353 Если (AlUniverse::retrieve(TCHAR_TO_UTF8(*SceneFullPath)) != sSuccess)
355   Возвращает false
358 Записывает в bSceneLoaded значение true
360 Возвращает TraverseModel()
```

<a id="sym-193042"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::TraverseModel

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 363 · function

```
bool UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::TraverseModel()
```

AST · строки 363–409

```
365 Ветка препроцессора — #if WIRE_MEMORY_CHECK
366   Записывает в AllocatedObjects значение 0
367   Записывает в MaxAllocatedObjects значение 0
368   Вызывает ObjectSet.Reset()
369   Вызывает DagNodeSet.Reset()
371 Объявляет — FAlDagNodePtr DagNode = FindOrAddDagNode(AlUniverse::firstDagNode());
372 Цикл с условием — while (DagNode)
374   Объявляет — TSharedPtr<IDatasmithActorElement> ActorElement = TraverseDag(DagNode);
375   Если (ActorElement)
377     Вызывает DatasmithScene->AddActor(ActorElement)
380   Записывает в DagNode значение FindOrAddDagNode(DagNode->nextNode())
383 Объявляет — TAlObjectPtr<AlSet> Set(AlUniverse::firstSet());
384 Объявляет — statusCode Status = Set ? sSuccess : sFailure;
385 Цикл с условием — while (Status == sSuccess)
388   Объявляет — TAlObjectPtr<AlSetMember> SetMember(Set->firstMember());
389   Объявляет — statusCode MemberStatus = SetMember ? sSuccess : sFailure;
390   Цикл с условием — while (MemberStatus == sSuccess)
392     Объявляет — FAlDagNodePtr DagNodeInSet(SetMember->object() ? SetMember->object()->asDagNodePtr() : nullptr);
393     Если (DagNodeInSet)
395       Объявляет — TSharedPtr<IDatasmithActorElement> ActorElement = TraverseDag(DagNodeInSet);
396       Если (ActorElement)
398         Вызывает DatasmithScene->AddActor(ActorElement)
402     Записывает в MemberStatus значение SetMember->nextSetMemberD()
405   Записывает в Status значение Set->nextSetD()
408 Возвращает true
```

<a id="sym-193043"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::TraverseDag

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 411 · function

```
TSharedPtr<IDatasmithActorElement> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::TraverseDag(const FAlDagNodePtr & RootNode)
```

AST · строки 411–423

```
413 Если (RootNode.IsAGroup())
415   Возвращает WireSettings.bMergeGeometryByGroup ? ProcessGroupNode(RootNode) : TraverseGroupNode(RootNode)
417 Иначе
417   Если (RootNode.HasGeometry())
419     Возвращает ProcessGeometryNode(RootNode)
422 Возвращает TSharedPtr<IDatasmithActorElement>()
```

<a id="sym-193044"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::TraverseGroupNode

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 425 · function

```
TSharedPtr<IDatasmithActorElement> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::TraverseGroupNode(const FAlDagNodePtr & GroupNode,const TAlObjectPtr<AlLayer> & ParentLayer)
```

AST · строки 425–510

```
427 Если (!GroupNode.IsAGroup())
429   Возвращает TSharedPtr<IDatasmithActorElement>()
432 Объявляет — TArray<FAlDagNodePtr> Children;
434 Объявляет — FAlDagNodePtr ChildNode = FindOrAddDagNode(GroupNode->asGroupNodePtr()->childNode());
435 Цикл с условием — while (ChildNode)
437   Вызывает Children.Add(ChildNode)
438   Записывает в ChildNode значение FindOrAddDagNode(ChildNode->nextNode())
441 Объявляет — const int32 ChildrenCount = Children.Num();
442 Если (ChildrenCount == 0)
444   Возвращает TSharedPtr<IDatasmithActorElement>()
447 Объявляет — TArray<TSharedPtr<IDatasmithActorElement>> ChildActors;
448 Вызывает ChildActors.Reserve(ChildrenCount)
450 Объявляет — TAlObjectPtr<AlLayer> GroupLayer = FLayerContainer::FindOrAdd(GroupNode->layer());
451 Перебор — for (FAlDagNodePtr& Child : Children)
453   Если (TSharedPtr<IDatasmithActorElement> ActorElement = TraverseGroupNode(Child, GroupLayer))
455     Вызывает ChildActors.Emplace(MoveTemp(ActorElement))
457   Иначе
457     Если (Child.IsAMesh() || Child.IsASurface())
459       Если (TSharedPtr<IDatasmithActorElement> ChildActorElement = ProcessGeometryNode(Child, ParentLayer))
461         Вызывает ChildActors.Emplace(MoveTemp(ChildActorElement))
466 Если (ChildActors.Num() == 0)
468   Возвращает TSharedPtr<IDatasmithActorElement>()
471 Объявляет — TSharedPtr<IDatasmithActorElement> ActorElement = FDatasmithSceneFactory::CreateActor(*GroupNode.GetUniqueID(GROUPNODE_TYPE));
472 Если (!ActorElement.IsValid())
474   Возвращает ActorElement
477 Объявляет — FString Label = GroupNode.GetName();
478 Вызывает ActorElement->SetLabel(Label.Len() > 0 ? *Label : TEXT("UnnamedGroup"))
480 Объявляет — FString CsvLayerString;
481 Если (OpenModelUtils::GetCsvLayerString(GroupLayer, CsvLayerString))
483   Вызывает ActorElement->SetLayer(*CsvLayerString)
486 Вызывает GroupNode.SetActorTransform(*ActorElement)
488 Перебор — for (TSharedPtr<IDatasmithActorElement>& ChildActor : ChildActors)
490   Если (OpenModelUtils::ActorHasContent(ChildActor))
492     Вызывает ActorElement->AddChild(ChildActor)
496 Если (WireSettings.bUseLayerAsActor && GroupLayer != ParentLayer)
498   Если (OpenModelUtils::ActorHasContent(ActorElement))
500     Если (TSharedPtr<IDatasmithActorElement> LayerActor = FindOrAddLayerActor(GroupLayer))
502       Вызывает LayerActor->AddChild(ActorElement)
506   Возвращает TSharedPtr<IDatasmithActorElement>()
509 Возвращает ActorElement
```

<a id="sym-193045"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::ProcessGroupNode

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 512 · function

```
TSharedPtr<IDatasmithActorElement> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::ProcessGroupNode(const FAlDagNodePtr & GroupNode,const TAlObjectPtr<AlLayer> & ParentLayer)
```

AST · строки 512–639

```
514 Если (!GroupNode.IsAGroup())
516   Возвращает TSharedPtr<IDatasmithActorElement>()
519 Объявляет — TArray<FAlDagNodePtr> Children;
520 Объявляет — FAlDagNodePtr ChildNode = FindOrAddDagNode(GroupNode->asGroupNodePtr()->childNode());
521 Цикл с условием — while (ChildNode)
523   Вызывает Children.Add(ChildNode)
524   Объявляет — AlDagNode* NextNode = ChildNode->nextNode();
525   Ветка препроцессора — #if WIRE_MEMORY_CHECK
526     Вызывает ensure(NextNode != ChildNode.Get())
528   Записывает в ChildNode значение FindOrAddDagNode(NextNode)
531 Объявляет — const int32 ChildrenCount = Children.Num();
532 Если (ChildrenCount == 0)
534   Возвращает TSharedPtr<IDatasmithActorElement>()
537 Объявляет — TArray<TSharedPtr<IDatasmithActorElement>> ChildActors;
538 Вызывает ChildActors.Reserve(ChildrenCount)
540 Объявляет — TAlObjectPtr<AlLayer> GroupLayer = FLayerContainer::FindOrAdd(GroupNode->layer());
542 Объявляет — TSharedPtr<FBodyNode> BodyNode = MakeShared<FBodyNode>(GroupNode.GetName() + TEXT("_surf"), GroupLayer, ChildrenCount);
543 Объявляет — TSharedPtr<FPatchMesh> PatchMesh = MakeShared<FPatchMesh>(GroupNode.GetName() + TEXT("_mesh"), GroupLayer, ChildrenCount);
545 Перебор — for(FAlDagNodePtr& Child : Children)
547   Если (TSharedPtr<IDatasmithActorElement> ActorElement = ProcessGroupNode(Child, GroupLayer))
549     Вызывает ChildActors.Emplace(MoveTemp(ActorElement))
551   Иначе
551     Если (Child.IsAMesh())
553       Вызывает PatchMesh->AddMeshNode(Child)
555     Иначе
555       Если (Child.IsASurface() || Child.IsAShell())
557         Вызывает BodyNode->AddNode(Child)
561 Если (ChildActors.IsEmpty() && !BodyNode->Initialize() && !PatchMesh->Initialize())
563   Возвращает TSharedPtr<IDatasmithActorElement>()
566 Если (TSharedPtr<IDatasmithActorElement> ActorElement = ProcessBodyNode(BodyNode, GroupNode, GroupLayer))
568   Если (OpenModelUtils::ActorHasContent(ActorElement))
570     Вызывает ChildActors.Emplace(MoveTemp(ActorElement))
574 Если (TSharedPtr<IDatasmithActorElement> ActorElement = ProcessPatchMesh(PatchMesh, GroupNode, GroupLayer))
576   Если (OpenModelUtils::ActorHasContent(ActorElement))
578     Вызывает ChildActors.Emplace(MoveTemp(ActorElement))
582 Если (ChildActors.Num() == 0)
584   Возвращает TSharedPtr<IDatasmithActorElement>()
587 Объявляет — TSharedPtr<IDatasmithActorElement> ActorElement;
588 Если (WireSettings.bMergeGeometryByGroup && ChildActors.Num() == 1)
590   Записывает в ActorElement значение ChildActors[0]
592 Иначе
594   Записывает в ActorElement значение FDatasmithSceneFactory::CreateActor(*GroupNode.GetUniqueID(GROUPNODE_TYPE))
597 Если (!ActorElement.IsValid())
599   Возвращает ActorElement
602 Объявляет — FString Label = GroupNode.GetName();
603 Вызывает ActorElement->SetLabel(Label.Len() > 0 ? *Label : TEXT("UnnamedGroup"))
605 Объявляет — FString CsvLayerString;
606 Если (OpenModelUtils::GetCsvLayerString(GroupLayer, CsvLayerString))
608   Вызывает ActorElement->SetLayer(*CsvLayerString)
611 Если (WireSettings.bMergeGeometryByGroup && ChildActors.Num() > 1)
613   Вызывает GroupNode.SetActorTransform(*ActorElement)
615   Перебор — for (TSharedPtr<IDatasmithActorElement>& ChildActor : ChildActors)
617     Если (OpenModelUtils::ActorHasContent(ChildActor))
619       Вызывает ActorElement->AddChild(ChildActor)
625 Если (WireSettings.bUseLayerAsActor && GroupLayer != ParentLayer)
627   Если (OpenModelUtils::ActorHasContent(ActorElement))
629     Если (TSharedPtr<IDatasmithActorElement> LayerActor = FindOrAddLayerActor(GroupLayer))
631       Вызывает LayerActor->AddChild(ActorElement)
635   Возвращает TSharedPtr<IDatasmithActorElement>()
638 Возвращает ActorElement
```

<a id="sym-193046"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::ProcessGeometryNode

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 641 · function

```
TSharedPtr<IDatasmithActorElement> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::ProcessGeometryNode(const FAlDagNodePtr & GeomNode,const TAlObjectPtr<AlLayer> & ParentLayer)
```

AST · строки 641–685

```
643 Объявляет — const TAlObjectPtr<AlLayer>& Layer = GeomNode.GetLayer();
644 Если (Layer && Layer->invisible())
646   Возвращает TSharedPtr<IDatasmithActorElement>()
649 Объявляет — TSharedPtr<IDatasmithMeshElement> MeshElement = FindOrAddMeshElement(GeomNode);
650 Если (!MeshElement.IsValid())
652   Возвращает TSharedPtr<IDatasmithActorElement>()
655 Объявляет — TSharedPtr<IDatasmithMeshActorElement> ActorElement = FDatasmithSceneFactory::CreateMeshActor(*GeomNode.GetUniqueID(MESHNODE_TYPE));
656 Если (!ActorElement.IsValid())
658   Возвращает TSharedPtr<IDatasmithActorElement>()
661 Объявляет — FString Label = GeomNode.GetName();
662 Вызывает ActorElement->SetLabel(Label.Len() > 0 ? *Label : TEXT("NoName"))
663 Вызывает ActorElement->SetStaticMeshPathName(MeshElement->GetName())
665 Объявляет — FString CsvLayerString;
666 Если (OpenModelUtils::GetCsvLayerString(Layer, CsvLayerString))
668   Вызывает ActorElement->SetLayer(*CsvLayerString)
671 Вызывает GeomNode.SetActorTransform(*ActorElement)
673 Если (WireSettings.bUseLayerAsActor && Layer != ParentLayer)
675   Если (TSharedPtr<IDatasmithActorElement> LayerActor = FindOrAddLayerActor(Layer))
677     Вызывает LayerActor->AddChild(ActorElement)
678     Возвращает TSharedPtr<IDatasmithActorElement>()
681   Вызывает ensureWire(false)
684 Возвращает ActorElement
```

<a id="sym-193047"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::ProcessBodyNode

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 687 · function

```
TSharedPtr<IDatasmithActorElement> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::ProcessBodyNode(TSharedPtr<FBodyNode> & BodyNode,const FAlDagNodePtr & GroupNode,const TAlObjectPtr<AlLayer> & ParentLayer)
```

AST · строки 687–739

```
689 Если (!BodyNode->HasContent())
691   Возвращает TSharedPtr<IDatasmithActorElement>()
694 Объявляет — FAlDagNodePtr Singleton;
695 Если (BodyNode->GetSingleContent(Singleton))
697   Возвращает ProcessGeometryNode(Singleton, ParentLayer)
700 Объявляет — TSharedPtr<IDatasmithMeshElement> MeshElement = FindOrAddMeshElement(BodyNode);
701 Если (!MeshElement.IsValid())
703   Возвращает TSharedPtr<IDatasmithActorElement>()
706 Объявляет — TSharedPtr<IDatasmithMeshActorElement> ActorElement = FDatasmithSceneFactory::CreateMeshActor(*BodyNode->GetUniqueID());
707 Если (!ActorElement.IsValid())
709   Возвращает TSharedPtr<IDatasmithActorElement>()
712 Объявляет — FString Label = BodyNode->GetName();
713 Вызывает ActorElement->SetLabel(Label.Len() > 0 ? *Label : TEXT("NoName"))
714 Вызывает ActorElement->SetStaticMeshPathName(MeshElement->GetName())
716 Объявляет — FString CsvLayerString;
717 Если (OpenModelUtils::GetCsvLayerString(BodyNode->GetLayer(), CsvLayerString))
719   Вызывает ActorElement->SetLayer(*CsvLayerString)
722 Если (BodyNode->GetLayer() && !BodyNode->GetLayer()->isSymmetric())
724   Вызывает GroupNode.SetActorTransform(*ActorElement)
727 Если (WireSettings.bUseLayerAsActor && BodyNode->GetLayer() != ParentLayer)
729   Если (TSharedPtr<IDatasmithActorElement> LayerActor = FindOrAddLayerActor(BodyNode->GetLayer()))
731     Вызывает LayerActor->AddChild(ActorElement)
732     Возвращает TSharedPtr<IDatasmithActorElement>()
735   Вызывает ensureWire(false)
738 Возвращает ActorElement
```

<a id="sym-193048"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::ProcessPatchMesh

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 741 · function

```
TSharedPtr<IDatasmithActorElement> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::ProcessPatchMesh(TSharedPtr<FPatchMesh> & PatchMesh,const FAlDagNodePtr & GroupNode,const TAlObjectPtr<AlLayer> & ParentLayer)
```

AST · строки 741–795

```
743 Если (!PatchMesh->HasContent())
745   Возвращает TSharedPtr<IDatasmithActorElement>()
748 Если (!GroupNode.IsVisible())
750   Возвращает TSharedPtr<IDatasmithActorElement>()
753 Объявляет — FAlDagNodePtr Singleton;
754 Если (PatchMesh->GetSingleContent(Singleton))
756   Возвращает ProcessGeometryNode(Singleton, ParentLayer)
759 Объявляет — TSharedPtr<IDatasmithMeshElement> MeshElement = FindOrAddMeshElement(PatchMesh);
760 Если (!MeshElement.IsValid())
762   Возвращает TSharedPtr<IDatasmithActorElement>()
765 Объявляет — TSharedPtr<IDatasmithMeshActorElement> ActorElement = FDatasmithSceneFactory::CreateMeshActor(*PatchMesh->GetUniqueID());
766 Если (!ActorElement.IsValid())
768   Возвращает TSharedPtr<IDatasmithActorElement>()
771 Объявляет — FString Label = PatchMesh->GetName();
772 Вызывает ActorElement->SetLabel(Label.Len() > 0 ? *Label : TEXT("NoName"))
773 Вызывает ActorElement->SetStaticMeshPathName(MeshElement->GetName())
775 Объявляет — FString CsvLayerString;
776 Если (OpenModelUtils::GetCsvLayerString(PatchMesh->GetLayer(), CsvLayerString))
778   Вызывает ActorElement->SetLayer(*CsvLayerString)
781 Вызывает GroupNode.SetActorTransform(*ActorElement)
783 Если (WireSettings.bUseLayerAsActor && PatchMesh->GetLayer() != ParentLayer)
785   Если (TSharedPtr<IDatasmithActorElement> LayerActor = FindOrAddLayerActor(PatchMesh->GetLayer()))
787     Вызывает LayerActor->AddChild(ActorElement)
788     Возвращает TSharedPtr<IDatasmithActorElement>()
791   Вызывает ensureWire(false)
794 Возвращает ActorElement
```

<a id="sym-193049"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FindOrAddMeshElement

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 797 · function

```
TSharedPtr<IDatasmithMeshElement> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FindOrAddMeshElement(const FAlDagNodePtr & GeomNode)
```

AST · строки 797–874

```
800 Если (TSharedPtr<IDatasmithMeshElement>* MeshElementPtr = GeomNodeToMeshElement.Find(GeomNode.GetHash()))
802   Возвращает *MeshElementPtr
805 Если (!GeomNode.HasGeometry())
808   Возвращает TSharedPtr<IDatasmithMeshElement>()
811 Объявляет — TSharedPtr<IDatasmithMeshElement> MeshElement = FDatasmithSceneFactory::CreateMesh(*GeomNode.GetUniqueID(MESH_TYPE));
813 Вызывает MeshElement->SetLabel(*GeomNode.GetName())
814 Вызывает MeshElement->SetLightmapSourceUV(-1)
815 Ветка препроцессора — #if TRACK_MESHELEMENT
817   Если (!ToTrack.Equals(MeshElement->GetLabel()))
819     Возвращает TSharedPtr<IDatasmithMeshElement>()
823 Объявляет — auto ApplyMaterial = [this, &MeshElement](const TAlObjectPtr<AlShader>& Shader, int32 SlotIndex) { if (TSharedPtr<IDatasmithBaseMaterialElement> MaterialElement = this->FindOrAddMaterial(Shader)) { MeshElement->SetMaterial(MaterialElement->GetName(), SlotIndex); } };
832 Объявляет — TAlObjectPtr<AlShell> Shell;
833 Если (GeomNode.GetShell(Shell))
835   Объявляет — TAlObjectPtr<AlShader> Shader(Shell->firstShader());
836   Объявляет — int32 SlotIndex = 0;
837   Цикл с условием — while (Shader)
839     Вызывает ApplyMaterial(Shader, SlotIndex++)
840     Записывает в Shader значение Shell->nextShader(Shader.Get())
843   Вызывает MeshElementToParametricNode.Add(MeshElement, GeomNode)
845 Иначе
847   Объявляет — TAlObjectPtr<AlSurface> Surface;
848   Если (GeomNode.GetSurface(Surface))
851     Вызывает ApplyMaterial(Surface->firstShader(), 0)
852     Вызывает MeshElementToParametricNode.Add(MeshElement, GeomNode)
854   Иначе
856     Объявляет — TAlObjectPtr<AlMesh> Mesh;
857     Если (GeomNode.GetMesh(Mesh))
859       Вызывает ApplyMaterial(Mesh->firstShader(), 0)
860       Вызывает MeshElementToMeshNode.Add(MeshElement, GeomNode)
862     Иначе
865       Возвращает TSharedPtr<IDatasmithMeshElement>()
870 Вызывает DatasmithScene->AddMesh(MeshElement)
871 Вызывает GeomNodeToMeshElement.Add(GeomNode.GetHash(), MeshElement)
873 Возвращает MeshElement
```

<a id="sym-193050"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FindOrAddMeshElement::__anonc345415a0102

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 824 · function

```
UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FindOrAddMeshElement::__anonc345415a0102(const TAlObjectPtr<AlShader>& Shader, int32 SlotIndex)
```

Лямбда AST · строки 824–829

```
823 Захват лямбды — [this, &MeshElement]
825 Если (TSharedPtr<IDatasmithBaseMaterialElement> MaterialElement = this->FindOrAddMaterial(Shader))
827   Вызывает MeshElement->SetMaterial(MaterialElement->GetName(), SlotIndex)
```

<a id="sym-193051"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FindOrAddMeshElement

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 876 · function

```
TSharedPtr<IDatasmithMeshElement> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FindOrAddMeshElement(TSharedPtr<FBodyNode> & BodyNode)
```

AST · строки 876–919

```
879 Если (TSharedPtr<IDatasmithMeshElement>* MeshElementPtr = BodyNodeToMeshElement.Find(BodyNode->GetHash()))
881   Возвращает *MeshElementPtr
884 Если (!BodyNode->HasContent())
887   Возвращает TSharedPtr<IDatasmithMeshElement>()
890 Объявляет — TSharedPtr<IDatasmithMeshElement> MeshElement = FDatasmithSceneFactory::CreateMesh(*BodyNode->GetUniqueID());
892 Вызывает MeshElement->SetLabel(*BodyNode->GetName())
893 Вызывает MeshElement->SetLightmapSourceUV(-1)
894 Ветка препроцессора — #if TRACK_MESHELEMENT
896   Если (!ToTrack.Equals(MeshElement->GetLabel()))
898     Возвращает TSharedPtr<IDatasmithMeshElement>()
903 Объявляет — auto ApplyMaterial = [this, &MeshElement](int32 SlotIndex, const TAlObjectPtr<AlShader>& Shader) { if (TSharedPtr<IDatasmithBaseMaterialElement> MaterialElement = this->FindOrAddMaterial(Shader)) { MeshElement->SetMaterial(MaterialElement->GetName(), SlotIndex); } };
912 Вызывает BodyNode->IterateOnSlotIndices(ApplyMaterial)
914 Вызывает DatasmithScene->AddMesh(MeshElement)
915 Вызывает BodyNodeToMeshElement.Add(BodyNode->GetHash(), MeshElement)
916 Вызывает MeshElementToBodyNode.Add(MeshElement, BodyNode)
918 Возвращает MeshElement
```

<a id="sym-193052"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FindOrAddMeshElement::__anonc345415a0202

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 904 · function

```
UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FindOrAddMeshElement::__anonc345415a0202(int32 SlotIndex, const TAlObjectPtr<AlShader>& Shader)
```

Лямбда AST · строки 904–909

```
903 Захват лямбды — [this, &MeshElement]
905 Если (TSharedPtr<IDatasmithBaseMaterialElement> MaterialElement = this->FindOrAddMaterial(Shader))
907   Вызывает MeshElement->SetMaterial(MaterialElement->GetName(), SlotIndex)
```

<a id="sym-193053"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FindOrAddMeshElement

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 921 · function

```
TSharedPtr<IDatasmithMeshElement> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FindOrAddMeshElement(TSharedPtr<FPatchMesh> & PatchMesh)
```

AST · строки 921–972

```
924 Если (TSharedPtr<IDatasmithMeshElement>* MeshElementPtr = PatchMeshToMeshElement.Find(PatchMesh->GetHash()))
926   Возвращает *MeshElementPtr
929 Если (!PatchMesh->HasContent())
932   Возвращает TSharedPtr<IDatasmithMeshElement>()
935 Объявляет — TSharedPtr<IDatasmithMeshElement> MeshElement = FDatasmithSceneFactory::CreateMesh(*PatchMesh->GetUniqueID());
937 Вызывает MeshElement->SetLabel(*PatchMesh->GetName())
938 Вызывает MeshElement->SetLightmapSourceUV(-1)
939 Ветка препроцессора — #if TRACK_MESHELEMENT
941   Если (!ToTrack.Equals(MeshElement->GetLabel()))
943     Возвращает TSharedPtr<IDatasmithMeshElement>()
948 Объявляет — auto ApplyMaterial = [this, &MeshElement](const TAlObjectPtr<AlShader>& Shader, int32 SlotIndex) { if (TSharedPtr<IDatasmithBaseMaterialElement> MaterialElement = this->FindOrAddMaterial(Shader)) { MeshElement->SetMaterial(MaterialElement->GetName(), SlotIndex); } };
957 Объявляет — int32 SlotIndex = 0;
958 Вызывает PatchMesh->IterateOnMeshNodes([&ApplyMaterial, &SlotIndex](const FAlDagNodePtr& MeshNode) { TAlObjectPtr<AlMesh> Mesh; if (MeshNode.GetMesh(Mesh)) { ApplyMaterial(Mesh->firstShader(), SlotIndex++); } })
967 Вызывает DatasmithScene->AddMesh(MeshElement)
968 Вызывает BodyNodeToMeshElement.Add(PatchMesh->GetHash(), MeshElement)
969 Вызывает MeshElementToPatchMesh.Add(MeshElement, PatchMesh)
971 Возвращает MeshElement
```

<a id="sym-193054"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FindOrAddMeshElement::__anonc345415a0302

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 949 · function

```
UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FindOrAddMeshElement::__anonc345415a0302(const TAlObjectPtr<AlShader>& Shader, int32 SlotIndex)
```

Лямбда AST · строки 949–954

```
948 Захват лямбды — [this, &MeshElement]
950 Если (TSharedPtr<IDatasmithBaseMaterialElement> MaterialElement = this->FindOrAddMaterial(Shader))
952   Вызывает MeshElement->SetMaterial(MaterialElement->GetName(), SlotIndex)
```

<a id="sym-193055"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FindOrAddMeshElement::__anonc345415a0402

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 959 · function

```
UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FindOrAddMeshElement::__anonc345415a0402(const FAlDagNodePtr& MeshNode)
```

Лямбда AST · строки 959–965

```
958 Захват лямбды — [&ApplyMaterial, &SlotIndex]
960 Объявляет — TAlObjectPtr<AlMesh> Mesh;
961 Если (MeshNode.GetMesh(Mesh))
963   Вызывает ApplyMaterial(Mesh->firstShader(), SlotIndex++)
```

<a id="sym-193056"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FindOrAddLayerActor

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 974 · function

```
TSharedPtr<IDatasmithActorElement> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FindOrAddLayerActor(const TAlObjectPtr<AlLayer> & Layer)
```

AST · строки 974–1017

```
976 Если (!WireSettings.bUseLayerAsActor || !Layer || Layer.GetName().IsEmpty())
978   Возвращает TSharedPtr<IDatasmithActorElement>()
981 Объявляет — TSharedPtr<IDatasmithActorElement>* LayerActorPtr = LayerToActor.Find(Layer.GetHash());
982 Если (LayerActorPtr)
984   Возвращает *LayerActorPtr
987 Объявляет — TSharedPtr<IDatasmithActorElement> ParentLayerActor;
988 Объявляет — TAlObjectPtr<AlLayer> ParentLayer = FLayerContainer::FindOrAdd(Layer->parentLayer());
989 Если (ParentLayer)
991   Записывает в ParentLayerActor значение FindOrAddLayerActor(ParentLayer)
994 Объявляет — TSharedPtr<IDatasmithActorElement> LayerActor = FDatasmithSceneFactory::CreateActor(*Layer.GetUniqueID(LAYER_TYPE));
996 Объявляет — FString LayerName = Layer.GetName();
997 Вызывает LayerActor->SetLabel(*LayerName)
999 Объявляет — FString CsvLayerString;
1000 Если (OpenModelUtils::GetCsvLayerString(Layer, CsvLayerString))
1002   Вызывает LayerActor->SetLayer(*CsvLayerString)
1005 Если (ParentLayerActor)
1007   Вызывает ParentLayerActor->AddChild(LayerActor)
1009 Иначе
1011   Вызывает DatasmithScene->AddActor(LayerActor)
1014 Вызывает LayerToActor.Add(Layer.GetHash(), LayerActor)
1016 Возвращает LayerActor
```

<a id="sym-193057"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::LoadStaticMesh

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 1021 · function

```
bool UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::LoadStaticMesh(const TSharedPtr<IDatasmithMeshElement> MeshElement,FDatasmithMeshElementPayload & OutMeshPayload,const FDatasmithTessellationOptions & InTessellationOptions)
```

AST · строки 1021–1055

```
1023 Объявляет — CADLibrary::FMeshParameters MeshParameters;
1025 Ветка препроцессора — #if WIRE_MEMORY_CHECK
1026   Объявляет — int32 PrevAllocatedObjects = AllocatedObjects;
1028 Если (TOptional<FMeshDescription> Mesh = GetMeshDescription(MeshElement, MeshParameters))
1030   Ветка препроцессора — #if TRACK_MESHELEMENT
1031     Объявляет — FMeshDescription& MeshDescription = OutMeshPayload.LodMeshes.Add_GetRef(MoveTemp(Mesh.GetValue()));
1032     Вызывает MakeMeshVisible(MeshDescription)
1033     Ветка препроцессора — #else
1034       Вызывает OutMeshPayload.LodMeshes.Add(MoveTemp(Mesh.GetValue()))
1036   Объявляет — const TCHAR* MeshFilename = MeshElement->GetFile();
1037   Если (!WireSettings.bAliasUseNative && FPaths::FileExists(MeshFilename))
1039     Вызывает CADModelConverter->AddSurfaceDataForMesh(MeshFilename, MeshParameters, InTessellationOptions, OutMeshPayload)
1042     Если (!CADLibrary::FImportParameters::bGEnableCADCache)
1044       Вызывает IFileManager::Get().Delete(MeshFilename)
1048   Ветка препроцессора — #if WIRE_MEMORY_CHECK
1049     Вызывает ensure(PrevAllocatedObjects == AllocatedObjects)
1051   Возвращает true
1054 Возвращает false
```

<a id="sym-193058"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::GetMeshDescription

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 1057 · function

```
TOptional<FMeshDescription> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::GetMeshDescription(TSharedPtr<IDatasmithMeshElement> MeshElement,CADLibrary::FMeshParameters & OutMeshParameters)
```

AST · строки 1057–1115

```
1059 Если (WireSettings.bAliasUseNative)
1061   Если (FAlDagNodePtr* GeomNodePtr = MeshElementToParametricNode.Find(MeshElement))
1063     Объявляет — FAlDagNodePtr& GeomNode = *GeomNodePtr;
1067     Объявляет — FAlDagNodePtr MeshNode = OpenModelUtils::TesselateDagLeaf(*GeomNode, ETesselatorType::Fast, WireSettings.ChordTolerance);
1069     Объявляет — TAlObjectPtr<AlMesh> Mesh;
1070     Если (MeshNode.GetMesh(Mesh))
1072       Объявляет — AlMatrix4x4 AlMatrix;
1073       Вызывает GeomNode->inverseGlobalTransformationMatrix(AlMatrix)
1074       Вызывает Mesh->transform(AlMatrix)
1078       Возвращает GetMeshDescriptionFromMeshNode(MeshNode, MeshElement, OutMeshParameters)
1082   Если (FAlDagNodePtr* MeshNodePtr = MeshElementToMeshNode.Find(MeshElement))
1084     Объявляет — FAlDagNodePtr MeshNode = *MeshNodePtr;
1085     Если (MeshNode)
1087       Возвращает GetMeshDescriptionFromMeshNode(MeshNode, MeshElement, OutMeshParameters)
1091   Возвращает TOptional<FMeshDescription>()
1094 Если (TSharedPtr<FBodyNode>* BodyNodePtr = MeshElementToBodyNode.Find(MeshElement))
1096   Возвращает GetMeshDescriptionFromBodyNode(*BodyNodePtr, MeshElement, OutMeshParameters)
1099 Если (FAlDagNodePtr* GeomNodePtr = MeshElementToParametricNode.Find(MeshElement))
1101   Возвращает GetMeshDescriptionFromParametricNode(*GeomNodePtr, MeshElement, OutMeshParameters)
1104 Если (TSharedPtr<FPatchMesh>* PatchMeshPtr = MeshElementToPatchMesh.Find(MeshElement))
1106   Возвращает GetMeshDescriptionFromPatchMesh(*PatchMeshPtr, MeshElement, OutMeshParameters)
1109 Если (FAlDagNodePtr* MeshNodePtr = MeshElementToMeshNode.Find(MeshElement))
1111   Возвращает GetMeshDescriptionFromMeshNode(*MeshNodePtr, MeshElement, OutMeshParameters)
1114 Возвращает TOptional<FMeshDescription>()
```

<a id="sym-193059"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::GetMeshDescriptionFromBodyNode

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 1117 · function

```
TOptional<FMeshDescription> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::GetMeshDescriptionFromBodyNode(TSharedPtr<FBodyNode> & BodyNode,TSharedPtr<IDatasmithMeshElement> MeshElement,CADLibrary::FMeshParameters & OutMeshParameters)
```

AST · строки 1117–1157

```
1119 Записывает в OutMeshParameters значение OpenModelUtils::GetMeshParameters(BodyNode->GetLayer())
1121 Объявляет — TSharedPtr<CADLibrary::ICADModelConverter> ModelConverter = GetModelConverter();
1123 Вызывает ModelConverter->InitializeProcess()
1125 Объявляет — EAliasObjectReference ObjectReference = EAliasObjectReference::LocalReference;
1126 Если (OutMeshParameters.bIsSymmetric)
1129   Записывает в ObjectReference значение EAliasObjectReference::WorldReference
1131 Иначе
1131   Если (WireSettings.bMergeGeometryByGroup)
1134     Записывает в ObjectReference значение EAliasObjectReference::ParentReference
1137 Объявляет — const FBodyNodeGeometry BodyNodeGeometry( (int32)ECADModelGeometryType::BodyNode, ObjectReference, BodyNode);
1138 Вызывает ModelConverter->AddGeometry(BodyNodeGeometry)
1140 Вызывает ModelConverter->RepairTopology()
1142 Вызывает ModelConverter->SaveModel(*OutputPath, MeshElement)
1144 Объявляет — FMeshDescription MeshDescription;
1145 Вызывает DatasmithMeshHelper::PrepareAttributeForStaticMesh(MeshDescription)
1147 Если (ModelConverter->Tessellate(OutMeshParameters, MeshDescription))
1149   Возвращает TOptional<FMeshDescription>(MoveTemp(MeshDescription))
1152 Объявляет — const TCHAR* StaticMeshLabel = MeshElement->GetLabel();
1153 Объявляет — const TCHAR* StaticMeshName = MeshElement->GetName();
1154 Вызывает UE_LOGF(LogWireInterface, Warning, "Failed to generate the mesh of \"%ls\" (%ls) StaticMesh.", StaticMeshLabel, StaticMeshName)
1156 Возвращает TOptional<FMeshDescription>()
```

<a id="sym-193060"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::GetMeshDescriptionFromPatchMesh

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 1159 · function

```
TOptional<FMeshDescription> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::GetMeshDescriptionFromPatchMesh(TSharedPtr<FPatchMesh> & PatchMesh,TSharedPtr<IDatasmithMeshElement> MeshElement,CADLibrary::FMeshParameters & OutMeshParameters)
```

AST · строки 1159–1196

```
1161 Записывает в OutMeshParameters значение OpenModelUtils::GetMeshParameters(PatchMesh->GetLayer())
1163 Объявляет — FMeshDescription MeshDescription;
1164 Вызывает DatasmithMeshHelper::PrepareAttributeForStaticMesh(MeshDescription)
1165 Вызывает MeshDescription.Empty()
1167 Объявляет — constexpr bool bMerge = true;
1168 Объявляет — int32 SlotIndex = 0;
1169 Вызывает PatchMesh->IterateOnMeshNodes([&](const FAlDagNodePtr& MeshNode) { TAlObjectPtr<AlMesh> Mesh; if (MeshNode.GetMesh(Mesh)) { AlMatrix4x4 AlMatrix; if (OutMeshParameters.bIsSymmetric) { MeshNode->globalTransformationMatrix(AlMatrix); } else { MeshNode->localTransformationMatrix(AlMatrix); } Mesh->transform(AlMatrix); const FString SlotMaterialName = DatasmithMeshHelper::DefaultSlotName(SlotIndex++).ToString(); OpenModelUtils::TransferAlMeshToMeshDescription(*Mesh, *SlotMaterialName, MeshDescription, OutMeshParameters, bMerge); } })
1193 Вызывает FStaticMeshOperations::DetermineEdgeHardnessesFromVertexInstanceNormals(MeshDescription)
1195 Возвращает MoveTemp(MeshDescription)
```

<a id="sym-193061"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::GetMeshDescriptionFromPatchMesh::__anonc345415a0502

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 1170 · function

```
UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::GetMeshDescriptionFromPatchMesh::__anonc345415a0502(const FAlDagNodePtr& MeshNode)
```

Лямбда AST · строки 1170–1190

```
1169 Захват лямбды — [&]
1171 Объявляет — TAlObjectPtr<AlMesh> Mesh;
1172 Если (MeshNode.GetMesh(Mesh))
1174   Объявляет — AlMatrix4x4 AlMatrix;
1175   Если (OutMeshParameters.bIsSymmetric)
1177     Вызывает MeshNode->globalTransformationMatrix(AlMatrix)
1179   Иначе
1181     Вызывает MeshNode->localTransformationMatrix(AlMatrix)
1184   Вызывает Mesh->transform(AlMatrix)
1186   Объявляет — const FString SlotMaterialName = DatasmithMeshHelper::DefaultSlotName(SlotIndex++).ToString();
1188   Вызывает OpenModelUtils::TransferAlMeshToMeshDescription(*Mesh, *SlotMaterialName, MeshDescription, OutMeshParameters, bMerge)
```

<a id="sym-193062"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::GetMeshDescriptionFromParametricNode

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 1199 · function

```
TOptional<FMeshDescription> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::GetMeshDescriptionFromParametricNode(const FAlDagNodePtr & DagNode,TSharedPtr<IDatasmithMeshElement> MeshElement,CADLibrary::FMeshParameters & OutMeshParameters)
```

AST · строки 1199–1244

```
1201 Записывает в OutMeshParameters значение OpenModelUtils::GetMeshParameters(DagNode.GetLayer())
1203 Объявляет — TSharedPtr<CADLibrary::ICADModelConverter> ModelConverter = GetModelConverter();
1205 Вызывает ModelConverter->InitializeProcess()
1207 Объявляет — EAliasObjectReference ObjectReference = EAliasObjectReference::LocalReference;
1212 Если (OutMeshParameters.bIsSymmetric)
1214   Записывает в ObjectReference значение EAliasObjectReference::WorldReference
1217 Вызывает ensureWire(MeshElement->GetMaterialSlotCount() == 1)
1219 Объявляет — const FDagNodeGeometry DagNodeGeometry( (int32)ECADModelGeometryType::DagNode, ObjectReference, DagNode );
1220 Если (!ModelConverter->AddGeometry(DagNodeGeometry))
1222   Возвращает TOptional<FMeshDescription>()
1225 Вызывает ModelConverter->RepairTopology()
1227 Вызывает ModelConverter->SaveModel(*OutputPath, MeshElement)
1229 Объявляет — FMeshDescription MeshDescription;
1230 Вызывает DatasmithMeshHelper::PrepareAttributeForStaticMesh(MeshDescription)
1232 Записывает в OutMeshParameters значение DagNode.GetMeshParameters()
1234 Если (ModelConverter->Tessellate(OutMeshParameters, MeshDescription))
1236   Возвращает TOptional<FMeshDescription>(MoveTemp(MeshDescription))
1239 Объявляет — const TCHAR* StaticMeshLabel = MeshElement->GetLabel();
1240 Объявляет — const TCHAR* StaticMeshName = MeshElement->GetName();
1241 Вызывает UE_LOGF(LogWireInterface, Warning, "Failed to generate the mesh of \"%ls\" (%ls) StaticMesh.", StaticMeshLabel, StaticMeshName)
1243 Возвращает TOptional<FMeshDescription>()
```

<a id="sym-193063"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::GetMeshDescriptionFromMeshNode

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 1246 · function

```
TOptional<FMeshDescription> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::GetMeshDescriptionFromMeshNode(const FAlDagNodePtr & MeshNode,TSharedPtr<IDatasmithMeshElement> MeshElement,CADLibrary::FMeshParameters & OutMeshParameters)
```

AST · строки 1246–1278

```
1248 Если (!MeshNode)
1250   Возвращает TOptional<FMeshDescription>()
1253 Объявляет — TAlObjectPtr<AlMesh> Mesh;
1254 Если (!MeshNode.GetMesh(Mesh))
1256   Возвращает TOptional<FMeshDescription>()
1259 Записывает в OutMeshParameters значение MeshNode.GetMeshParameters()
1261 Если (OutMeshParameters.bIsSymmetric)
1263   Объявляет — AlMatrix4x4 AlGlobalMatrix;
1264   Вызывает MeshNode->globalTransformationMatrix(AlGlobalMatrix)
1265   Вызывает Mesh->transform(AlGlobalMatrix)
1268 Объявляет — FMeshDescription MeshDescription;
1269 Вызывает DatasmithMeshHelper::PrepareAttributeForStaticMesh(MeshDescription)
1271 Объявляет — const bool bMerge = false;
1272 Вызывает OpenModelUtils::TransferAlMeshToMeshDescription(*Mesh, TEXT("0"), MeshDescription, OutMeshParameters, bMerge)
1275 Вызывает FStaticMeshOperations::DetermineEdgeHardnessesFromVertexInstanceNormals(MeshDescription)
1277 Возвращает MoveTemp(MeshDescription)
```

<a id="sym-193064"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::GetModelConverter

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 1280 · function

```
TSharedPtr<CADLibrary::ICADModelConverter> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::GetModelConverter() const
```

AST · строки 1280–1300

```
1282 Объявляет — TSharedPtr<CADLibrary::ICADModelConverter> ModelConverter;
1284 Объявляет — CADLibrary::FImportParameters ImportParameters;
1285 Если (CADLibrary::FImportParameters::bGDisableCADKernelTessellation)
1287   Записывает в ModelConverter значение MakeShared<FAliasModelToTechSoftConverter>(ImportParameters)
1289 Иначе
1291   Записывает в ModelConverter значение MakeShared<FAliasModelToCADKernelConverter>(WireSettings, ImportParameters)
1294 Если (ModelConverter)
1296   Вызывает ModelConverter->SetImportParameters(WireSettings.ChordTolerance, WireSettings.MaxEdgeLength, WireSettings.NormalTolerance, (CADLibrary::EStitchingTechnique)WireSettings.StitchingTechnique)
1299 Возвращает ModelConverter
```

<a id="sym-193065"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FindOrAddMaterial

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 1304 · function

```
TSharedPtr<IDatasmithBaseMaterialElement> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FindOrAddMaterial(const TAlObjectPtr<AlShader> & Shader)
```

AST · строки 1304–1339

```
1306 Объявляет — const FString ShaderName = Shader.GetName();
1308 Если (TSharedPtr<IDatasmithBaseMaterialElement>* MaterialElementPtr = ShaderNameToMaterial.Find(ShaderName))
1310   Возвращает *MaterialElementPtr
1313 Объявляет — const FString ShaderModelName = Shader->shadingModel();
1315 Объявляет — TSharedPtr<IDatasmithUEPbrMaterialElement> MaterialElement = FDatasmithSceneFactory::CreateUEPbrMaterial(*Shader.GetUniqueID(SHADER_TYPE));
1316 Вызывает MaterialElement->SetLabel(*ShaderName)
1318 Если (ShaderModelName.Equals(TEXT("BLINN")))
1320   Вызывает AddAlBlinnParameters(Shader, MaterialElement)
1322 Иначе
1322   Если (ShaderModelName.Equals(TEXT("LAMBERT")))
1324     Вызывает AddAlLambertParameters(Shader, MaterialElement)
1326   Иначе
1326     Если (ShaderModelName.Equals(TEXT("LIGHTSOURCE")))
1328       Вызывает AddAlLightSourceParameters(Shader, MaterialElement)
1330     Иначе
1330       Если (ShaderModelName.Equals(TEXT("PHONG")))
1332         Вызывает AddAlPhongParameters(Shader, MaterialElement)
1335 Вызывает DatasmithScene->AddMaterial(MaterialElement)
1336 Вызывает ShaderNameToMaterial.Add(*ShaderName, MaterialElement)
1338 Возвращает MaterialElement
```

<a id="sym-193066"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::GetCommonParameters

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 1341 · function

```
bool UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::GetCommonParameters(int32 Field,double Value,FColor & Color,FColor & TransparencyColor,FColor & IncandescenceColor,double GlowIntensity)
```

AST · строки 1341–1378

```
1343 Выбор ветви — switch (AlShadingFields(Field))
1345   Ветка AlShadingFields::kFLD_SHADING_COMMON_COLOR_R
1346     Записывает в Color.R значение (uint8)Value
1347     Возвращает true
1348   Ветка AlShadingFields::kFLD_SHADING_COMMON_COLOR_G
1349     Записывает в Color.G значение (uint8)Value
1350     Возвращает true
1351   Ветка AlShadingFields::kFLD_SHADING_COMMON_COLOR_B
1352     Записывает в Color.B значение (uint8)Value
1353     Возвращает true
1354   Ветка AlShadingFields::kFLD_SHADING_COMMON_INCANDESCENCE_R
1355     Записывает в IncandescenceColor.R значение (uint8)Value
1356     Возвращает true
1357   Ветка AlShadingFields::kFLD_SHADING_COMMON_INCANDESCENCE_G
1358     Записывает в IncandescenceColor.G значение (uint8)Value
1359     Возвращает true
1360   Ветка AlShadingFields::kFLD_SHADING_COMMON_INCANDESCENCE_B
1361     Записывает в IncandescenceColor.B значение (uint8)Value
1362     Возвращает true
1363   Ветка AlShadingFields::kFLD_SHADING_COMMON_TRANSPARENCY_R
1364     Записывает в TransparencyColor.R значение (uint8)Value
1365     Возвращает true
1366   Ветка AlShadingFields::kFLD_SHADING_COMMON_TRANSPARENCY_G
1367     Записывает в TransparencyColor.G значение (uint8)Value
1368     Возвращает true
1369   Ветка AlShadingFields::kFLD_SHADING_COMMON_TRANSPARENCY_B
1370     Записывает в TransparencyColor.B значение (uint8)Value
1371     Возвращает true
1372   Ветка AlShadingFields::kFLD_SHADING_COMMON_GLOW_INTENSITY
1373     Записывает в GlowIntensity значение Value
1374     Возвращает true
1375   Ветка default
1376     Возвращает false
```

<a id="sym-193067"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::AddAlBlinnParameters

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 1380 · function

```
void UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::AddAlBlinnParameters(const TAlObjectPtr<AlShader> & Shader,TSharedPtr<IDatasmithUEPbrMaterialElement> MaterialElement)
```

AST · строки 1380–1662

```
1383 Объявляет — FColor Color(145, 148, 153);
1384 Объявляет — FColor TransparencyColor(0, 0, 0);
1385 Объявляет — FColor IncandescenceColor(0, 0, 0);
1386 Объявляет — FColor SpecularColor(38, 38, 38);
1387 Объявляет — double Diffuse = 1.0;
1388 Объявляет — double GlowIntensity = 0.0;
1389 Объявляет — double Gloss = 0.8;
1390 Объявляет — double Eccentricity = 0.35;
1391 Объявляет — double Specularity = 1.0;
1392 Объявляет — double Reflectivity = 0.5;
1393 Объявляет — double SpecularRolloff = 0.5;
1395 Объявляет — AlList* List = Shader->fields();
1396 Цикл — for (AlShadingFieldItem* Item = static_cast<AlShadingFieldItem*>(List->first()); Item; Item = Item->nextField())
1398   Объявляет — double Value = 0.0f;
1399   Объявляет — statusCode ErrorCode = Shader->parameter(Item->field(), Value);
1400   Если (ErrorCode != 0)
1402     Переходит к следующей итерации — continue;
1405   Если (GetCommonParameters(Item->field(), Value, Color, TransparencyColor, IncandescenceColor, GlowIntensity))
1407     Переходит к следующей итерации — continue;
1410   Выбор ветви — switch (Item->field())
1412     Ветка AlShadingFields::kFLD_SHADING_BLINN_DIFFUSE
1413       Записывает в Diffuse значение Value
1414       Выходит из ближайшего цикла или switch — break;
1415     Ветка AlShadingFields::kFLD_SHADING_BLINN_GLOSS_
1416       Записывает в Gloss значение Value
1417       Выходит из ближайшего цикла или switch — break;
1418     Ветка AlShadingFields::kFLD_SHADING_BLINN_SPECULAR_R
1419       Записывает в SpecularColor.R значение (uint8)(255.f * Value)
1420       Выходит из ближайшего цикла или switch — break;
1421     Ветка AlShadingFields::kFLD_SHADING_BLINN_SPECULAR_G
1422       Записывает в SpecularColor.G значение (uint8)(255.f * Value)
1422       Операция — ;
1423       Выходит из ближайшего цикла или switch — break;
1424     Ветка AlShadingFields::kFLD_SHADING_BLINN_SPECULAR_B
1425       Записывает в SpecularColor.B значение (uint8)(255.f * Value)
1425       Операция — ;
1426       Выходит из ближайшего цикла или switch — break;
1427     Ветка AlShadingFields::kFLD_SHADING_BLINN_SPECULARITY_
1428       Записывает в Specularity значение Value
1429       Выходит из ближайшего цикла или switch — break;
1430     Ветка AlShadingFields::kFLD_SHADING_BLINN_SPECULAR_ROLLOFF
1431       Записывает в SpecularRolloff значение Value
1432       Выходит из ближайшего цикла или switch — break;
1433     Ветка AlShadingFields::kFLD_SHADING_BLINN_ECCENTRICITY
1434       Записывает в Eccentricity значение Value
1435       Выходит из ближайшего цикла или switch — break;
1436     Ветка AlShadingFields::kFLD_SHADING_BLINN_REFLECTIVITY
1437       Записывает в Reflectivity значение Value
1438       Выходит из ближайшего цикла или switch — break;
1442 Объявляет — bool bIsTransparent = IsTransparent(TransparencyColor);
1445 Объявляет — IDatasmithMaterialExpressionScalar* DiffuseExpression = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
1446 Записывает в DiffuseExpression->GetScalar() значение Diffuse
1447 Вызывает DiffuseExpression->SetName(TEXT("Diffuse"))
1449 Объявляет — IDatasmithMaterialExpressionScalar* GlossExpression = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
1450 Записывает в GlossExpression->GetScalar() значение Gloss
1451 Вызывает GlossExpression->SetName(TEXT("Gloss"))
1453 Объявляет — IDatasmithMaterialExpressionColor* SpecularColorExpression = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionColor>();
1454 Вызывает SpecularColorExpression->SetName(TEXT("SpecularColor"))
1455 Записывает в SpecularColorExpression->GetColor() значение FLinearColor::FromSRGBColor(SpecularColor)
1457 Объявляет — IDatasmithMaterialExpressionScalar* SpecularityExpression = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
1458 Записывает в SpecularityExpression->GetScalar() значение Specularity * 0.3
1459 Вызывает SpecularityExpression->SetName(TEXT("Specularity"))
1461 Объявляет — IDatasmithMaterialExpressionScalar* SpecularRolloffExpression = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
1462 Записывает в SpecularRolloffExpression->GetScalar() значение SpecularRolloff
1463 Вызывает SpecularRolloffExpression->SetName(TEXT("SpecularRolloff"))
1465 Объявляет — IDatasmithMaterialExpressionScalar* EccentricityExpression = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
1466 Записывает в EccentricityExpression->GetScalar() значение Eccentricity
1467 Вызывает EccentricityExpression->SetName(TEXT("Eccentricity"))
1469 Объявляет — IDatasmithMaterialExpressionScalar* ReflectivityExpression = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
1470 Записывает в ReflectivityExpression->GetScalar() значение Reflectivity
1471 Вызывает ReflectivityExpression->SetName(TEXT("Reflectivity"))
1473 Объявляет — IDatasmithMaterialExpressionColor* ColorExpression = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionColor>();
1474 Вызывает ColorExpression->SetName(TEXT("Color"))
1475 Записывает в ColorExpression->GetColor() значение FLinearColor::FromSRGBColor(Color)
1477 Объявляет — IDatasmithMaterialExpressionColor* IncandescenceColorExpression = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionColor>();
1478 Вызывает IncandescenceColorExpression->SetName(TEXT("IncandescenceColor"))
1479 Записывает в IncandescenceColorExpression->GetColor() значение FLinearColor::FromSRGBColor(IncandescenceColor)
1481 Объявляет — IDatasmithMaterialExpressionColor* TransparencyColorExpression = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionColor>();
1482 Вызывает TransparencyColorExpression->SetName(TEXT("TransparencyColor"))
1483 Записывает в TransparencyColorExpression->GetColor() значение FLinearColor::FromSRGBColor(TransparencyColor)
1485 Объявляет — IDatasmithMaterialExpressionScalar* GlowIntensityExpression = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
1486 Записывает в GlowIntensityExpression->GetScalar() значение GlowIntensity
1487 Вызывает GlowIntensityExpression->SetName(TEXT("GlowIntensity"))
1490 Объявляет — IDatasmithMaterialExpressionGeneric* ColorSpecLerp = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
1491 Вызывает ColorSpecLerp->SetExpressionName(TEXT("LinearInterpolate"))
1493 Объявляет — IDatasmithMaterialExpressionScalar* ColorSpecLerpValue = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
1494 Записывает в ColorSpecLerpValue->GetScalar() значение 0.96f
1496 Объявляет — IDatasmithMaterialExpressionGeneric* ColorMetallicLerp = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
1497 Вызывает ColorMetallicLerp->SetExpressionName(TEXT("LinearInterpolate"))
1499 Объявляет — IDatasmithMaterialExpressionGeneric* DiffuseLerp = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
1500 Вызывает DiffuseLerp->SetExpressionName(TEXT("LinearInterpolate"))
1502 Объявляет — IDatasmithMaterialExpressionScalar* DiffuseLerpA = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
1503 Записывает в DiffuseLerpA->GetScalar() значение 0.04f
1505 Объявляет — IDatasmithMaterialExpressionScalar* DiffuseLerpB = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
1506 Записывает в DiffuseLerpB->GetScalar() значение 1.0f
1508 Объявляет — IDatasmithMaterialExpressionGeneric* BaseColorMultiply = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
1509 Вызывает BaseColorMultiply->SetExpressionName(TEXT("Multiply"))
1511 Объявляет — IDatasmithMaterialExpressionGeneric* BaseColorAdd = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
1512 Вызывает BaseColorAdd->SetExpressionName(TEXT("Add"))
1514 Объявляет — IDatasmithMaterialExpressionGeneric* BaseColorTransparencyMultiply = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
1515 Вызывает BaseColorTransparencyMultiply->SetExpressionName(TEXT("Multiply"))
1517 Объявляет — IDatasmithMaterialExpressionGeneric* IncandescenceMultiply = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
1518 Вызывает IncandescenceMultiply->SetExpressionName(TEXT("Multiply"))
1520 Объявляет — IDatasmithMaterialExpressionGeneric* IncandescenceScaleMultiply = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
1521 Вызывает IncandescenceScaleMultiply->SetExpressionName(TEXT("Multiply"))
1523 Объявляет — IDatasmithMaterialExpressionScalar* IncandescenceScale = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
1524 Записывает в IncandescenceScale->GetScalar() значение 100.0f
1526 Объявляет — IDatasmithMaterialExpressionGeneric* EccentricityMultiply = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
1527 Вызывает EccentricityMultiply->SetExpressionName(TEXT("Multiply"))
1529 Объявляет — IDatasmithMaterialExpressionGeneric* EccentricityOneMinus = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
1530 Вызывает EccentricityOneMinus->SetExpressionName(TEXT("OneMinus"))
1532 Объявляет — IDatasmithMaterialExpressionGeneric* RoughnessOneMinus = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
1533 Вызывает RoughnessOneMinus->SetExpressionName(TEXT("OneMinus"))
1535 Объявляет — IDatasmithMaterialExpressionScalar* FresnelExponent = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
1536 Записывает в FresnelExponent->GetScalar() значение 4.0f
1538 Объявляет — IDatasmithMaterialExpressionFunctionCall* FresnelFunc = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionFunctionCall>();
1539 Вызывает FresnelFunc->SetFunctionPathName(TEXT("/Engine/Functions/Engine_MaterialFunctions02/Fresnel_Function.Fresnel_Function"))
1541 Объявляет — IDatasmithMaterialExpressionGeneric* FresnelLerp = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
1542 Вызывает FresnelLerp->SetExpressionName(TEXT("LinearInterpolate"))
1544 Объявляет — IDatasmithMaterialExpressionScalar* FresnelLerpA = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
1545 Записывает в FresnelLerpA->GetScalar() значение 1.0f
1547 Объявляет — IDatasmithMaterialExpressionScalar* SpecularPowerExp = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
1548 Записывает в SpecularPowerExp->GetScalar() значение 0.5f
1550 Объявляет — IDatasmithMaterialExpressionGeneric* Power = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
1551 Вызывает Power->SetExpressionName(TEXT("Power"))
1553 Объявляет — IDatasmithMaterialExpressionGeneric* FresnelMultiply = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
1554 Вызывает FresnelMultiply->SetExpressionName(TEXT("Multiply"))
1556 Объявляет — IDatasmithMaterialExpressionGeneric* TransparencyOneMinus = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
1557 Вызывает TransparencyOneMinus->SetExpressionName(TEXT("OneMinus"))
1559 Объявляет — IDatasmithMaterialExpressionFunctionCall* BreakFloat3 = nullptr;
1560 Объявляет — IDatasmithMaterialExpressionGeneric* AddRG = nullptr;
1561 Объявляет — IDatasmithMaterialExpressionGeneric* AddRGB = nullptr;
1562 Объявляет — IDatasmithMaterialExpressionGeneric* Divide = nullptr;
1563 Объявляет — IDatasmithMaterialExpressionScalar* DivideConstant = nullptr;
1564 Если (bIsTransparent)
1566   Записывает в BreakFloat3 значение MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionFunctionCall>()
1567   Вызывает BreakFloat3->SetFunctionPathName(TEXT("/Engine/Functions/Engine_MaterialFunctions02/Utility/BreakFloat3Components.BreakFloat3Components"))
1569   Записывает в AddRG значение MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>()
1570   Вызывает AddRG->SetExpressionName(TEXT("Add"))
1572   Записывает в AddRGB значение MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>()
1573   Вызывает AddRGB->SetExpressionName(TEXT("Add"))
1575   Записывает в Divide значение MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>()
1576   Вызывает Divide->SetExpressionName(TEXT("Divide"))
1578   Записывает в DivideConstant значение MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>()
1579   Записывает в DivideConstant->GetScalar() значение 3.0f
1583 Вызывает SpecularColorExpression->ConnectExpression(*ColorSpecLerp->GetInput(0))
1584 Вызывает ColorExpression->ConnectExpression(*ColorSpecLerp->GetInput(1))
1585 Вызывает ColorSpecLerpValue->ConnectExpression(*ColorSpecLerp->GetInput(2))
1587 Вызывает ColorExpression->ConnectExpression(*ColorMetallicLerp->GetInput(0))
1588 Вызывает ColorSpecLerp->ConnectExpression(*ColorMetallicLerp->GetInput(1))
1589 Вызывает GlossExpression->ConnectExpression(*ColorMetallicLerp->GetInput(2))
1591 Вызывает DiffuseLerpA->ConnectExpression(*DiffuseLerp->GetInput(0))
1592 Вызывает DiffuseLerpB->ConnectExpression(*DiffuseLerp->GetInput(1))
1593 Вызывает DiffuseExpression->ConnectExpression(*DiffuseLerp->GetInput(2))
1595 Вызывает ColorMetallicLerp->ConnectExpression(*BaseColorMultiply->GetInput(0))
1596 Вызывает DiffuseLerp->ConnectExpression(*BaseColorMultiply->GetInput(1))
1598 Вызывает BaseColorMultiply->ConnectExpression(*BaseColorAdd->GetInput(0))
1599 Вызывает IncandescenceColorExpression->ConnectExpression(*BaseColorAdd->GetInput(1))
1601 Вызывает BaseColorAdd->ConnectExpression(*BaseColorTransparencyMultiply->GetInput(0))
1602 Вызывает TransparencyOneMinus->ConnectExpression(*BaseColorTransparencyMultiply->GetInput(1))
1604 Вызывает GlowIntensityExpression->ConnectExpression(*IncandescenceScaleMultiply->GetInput(0))
1605 Вызывает IncandescenceScale->ConnectExpression(*IncandescenceScaleMultiply->GetInput(1))
1607 Вызывает BaseColorTransparencyMultiply->ConnectExpression(*IncandescenceMultiply->GetInput(0))
1608 Вызывает IncandescenceScaleMultiply->ConnectExpression(*IncandescenceMultiply->GetInput(1))
1610 Вызывает EccentricityExpression->ConnectExpression(*EccentricityOneMinus->GetInput(0))
1612 Вызывает EccentricityOneMinus->ConnectExpression(*EccentricityMultiply->GetInput(0))
1613 Вызывает SpecularityExpression->ConnectExpression(*EccentricityMultiply->GetInput(1))
1615 Вызывает EccentricityMultiply->ConnectExpression(*RoughnessOneMinus->GetInput(0))
1617 Вызывает FresnelExponent->ConnectExpression(*FresnelFunc->GetInput(3))
1619 Вызывает SpecularRolloffExpression->ConnectExpression(*Power->GetInput(0))
1620 Вызывает SpecularPowerExp->ConnectExpression(*Power->GetInput(1))
1622 Вызывает FresnelLerpA->ConnectExpression(*FresnelLerp->GetInput(0))
1623 Вызывает FresnelFunc->ConnectExpression(*FresnelLerp->GetInput(1))
1624 Вызывает Power->ConnectExpression(*FresnelLerp->GetInput(2))
1626 Вызывает FresnelLerp->ConnectExpression(*FresnelMultiply->GetInput(0))
1627 Вызывает ReflectivityExpression->ConnectExpression(*FresnelMultiply->GetInput(1))
1629 Вызывает TransparencyColorExpression->ConnectExpression(*TransparencyOneMinus->GetInput(0))
1631 Если (bIsTransparent)
1633   Вызывает TransparencyOneMinus->ConnectExpression(*BreakFloat3->GetInput(0))
1635   Вызывает BreakFloat3->ConnectExpression(*AddRG->GetInput(0), 0)
1636   Вызывает BreakFloat3->ConnectExpression(*AddRG->GetInput(1), 1)
1638   Вызывает AddRG->ConnectExpression(*AddRGB->GetInput(0))
1639   Вызывает BreakFloat3->ConnectExpression(*AddRGB->GetInput(1), 2)
1641   Вызывает AddRGB->ConnectExpression(*Divide->GetInput(0))
1642   Вызывает DivideConstant->ConnectExpression(*Divide->GetInput(1))
1646 Вызывает MaterialElement->GetBaseColor().SetExpression(BaseColorTransparencyMultiply)
1647 Вызывает MaterialElement->GetMetallic().SetExpression(GlossExpression)
1648 Вызывает MaterialElement->GetSpecular().SetExpression(FresnelMultiply)
1649 Вызывает MaterialElement->GetRoughness().SetExpression(RoughnessOneMinus)
1650 Вызывает MaterialElement->GetEmissiveColor().SetExpression(IncandescenceMultiply)
1652 Если (bIsTransparent)
1654   Вызывает MaterialElement->GetOpacity().SetExpression(Divide)
1655   Вызывает MaterialElement->SetParentLabel(TEXT("M_DatasmithAliasBlinnTransparent"))
1657 Иначе
1659   Вызывает MaterialElement->SetParentLabel(TEXT("M_DatasmithAliasBlinn"))
```

<a id="sym-193068"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::AddAlLambertParameters

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 1664 · function

```
void UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::AddAlLambertParameters(const TAlObjectPtr<AlShader> & Shader,TSharedPtr<IDatasmithUEPbrMaterialElement> MaterialElement)
```

AST · строки 1664–1821

```
1667 Объявляет — FColor Color(145, 148, 153);
1668 Объявляет — FColor TransparencyColor(0, 0, 0);
1669 Объявляет — FColor IncandescenceColor(0, 0, 0);
1670 Объявляет — double Diffuse = 1.0;
1671 Объявляет — double GlowIntensity = 0.0;
1673 Объявляет — AlList* List = Shader->fields();
1674 Цикл — for (AlShadingFieldItem* Item = static_cast<AlShadingFieldItem*>(List->first()); Item; Item = Item->nextField())
1676   Объявляет — double Value = 0.0f;
1677   Объявляет — statusCode ErrorCode = Shader->parameter(Item->field(), Value);
1678   Если (ErrorCode != 0)
1680     Переходит к следующей итерации — continue;
1683   Если (GetCommonParameters(Item->field(), Value, Color, TransparencyColor, IncandescenceColor, GlowIntensity))
1685     Переходит к следующей итерации — continue;
1688   Выбор ветви — switch (Item->field())
1690     Ветка AlShadingFields::kFLD_SHADING_LAMBERT_DIFFUSE
1691       Записывает в Diffuse значение Value
1692       Выходит из ближайшего цикла или switch — break;
1696 Объявляет — bool bIsTransparent = IsTransparent(TransparencyColor);
1699 Объявляет — IDatasmithMaterialExpressionScalar* DiffuseExpression = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
1700 Записывает в DiffuseExpression->GetScalar() значение Diffuse
1701 Вызывает DiffuseExpression->SetName(TEXT("Diffuse"))
1703 Объявляет — IDatasmithMaterialExpressionColor* ColorExpression = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionColor>();
1704 Вызывает ColorExpression->SetName(TEXT("Color"))
1705 Записывает в ColorExpression->GetColor() значение FLinearColor::FromSRGBColor(Color)
1707 Объявляет — IDatasmithMaterialExpressionColor* IncandescenceColorExpression = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionColor>();
1708 Вызывает IncandescenceColorExpression->SetName(TEXT("IncandescenceColor"))
1709 Записывает в IncandescenceColorExpression->GetColor() значение FLinearColor::FromSRGBColor(IncandescenceColor)
1711 Объявляет — IDatasmithMaterialExpressionColor* TransparencyColorExpression = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionColor>();
1712 Вызывает TransparencyColorExpression->SetName(TEXT("TransparencyColor"))
1713 Записывает в TransparencyColorExpression->GetColor() значение FLinearColor::FromSRGBColor(TransparencyColor)
1715 Объявляет — IDatasmithMaterialExpressionScalar* GlowIntensityExpression = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
1716 Записывает в GlowIntensityExpression->GetScalar() значение GlowIntensity
1717 Вызывает GlowIntensityExpression->SetName(TEXT("GlowIntensity"))
1720 Объявляет — IDatasmithMaterialExpressionGeneric* DiffuseLerp = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
1721 Вызывает DiffuseLerp->SetExpressionName(TEXT("LinearInterpolate"))
1723 Объявляет — IDatasmithMaterialExpressionScalar* DiffuseLerpA = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
1724 Записывает в DiffuseLerpA->GetScalar() значение 0.04f
1726 Объявляет — IDatasmithMaterialExpressionScalar* DiffuseLerpB = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
1727 Записывает в DiffuseLerpB->GetScalar() значение 1.0f
1729 Объявляет — IDatasmithMaterialExpressionGeneric* BaseColorMultiply = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
1730 Вызывает BaseColorMultiply->SetExpressionName(TEXT("Multiply"))
1732 Объявляет — IDatasmithMaterialExpressionGeneric* BaseColorAdd = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
1733 Вызывает BaseColorAdd->SetExpressionName(TEXT("Add"))
1735 Объявляет — IDatasmithMaterialExpressionGeneric* BaseColorTransparencyMultiply = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
1736 Вызывает BaseColorTransparencyMultiply->SetExpressionName(TEXT("Multiply"))
1738 Объявляет — IDatasmithMaterialExpressionGeneric* IncandescenceMultiply = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
1739 Вызывает IncandescenceMultiply->SetExpressionName(TEXT("Multiply"))
1741 Объявляет — IDatasmithMaterialExpressionGeneric* IncandescenceScaleMultiply = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
1742 Вызывает IncandescenceScaleMultiply->SetExpressionName(TEXT("Multiply"))
1744 Объявляет — IDatasmithMaterialExpressionScalar* IncandescenceScale = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
1745 Записывает в IncandescenceScale->GetScalar() значение 100.0f
1747 Объявляет — IDatasmithMaterialExpressionGeneric* TransparencyOneMinus = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
1748 Вызывает TransparencyOneMinus->SetExpressionName(TEXT("OneMinus"))
1750 Объявляет — IDatasmithMaterialExpressionFunctionCall* BreakFloat3 = nullptr;
1751 Объявляет — IDatasmithMaterialExpressionGeneric* AddRG = nullptr;
1752 Объявляет — IDatasmithMaterialExpressionGeneric* AddRGB = nullptr;
1753 Объявляет — IDatasmithMaterialExpressionGeneric* Divide = nullptr;
1754 Объявляет — IDatasmithMaterialExpressionScalar* DivideConstant = nullptr;
1755 Если (bIsTransparent)
1757   Записывает в BreakFloat3 значение MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionFunctionCall>()
1758   Вызывает BreakFloat3->SetFunctionPathName(TEXT("/Engine/Functions/Engine_MaterialFunctions02/Utility/BreakFloat3Components.BreakFloat3Components"))
1760   Записывает в AddRG значение MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>()
1761   Вызывает AddRG->SetExpressionName(TEXT("Add"))
1763   Записывает в AddRGB значение MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>()
1764   Вызывает AddRGB->SetExpressionName(TEXT("Add"))
1766   Записывает в Divide значение MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>()
1767   Вызывает Divide->SetExpressionName(TEXT("Divide"))
1769   Записывает в DivideConstant значение MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>()
1770   Записывает в DivideConstant->GetScalar() значение 3.0f
1774 Вызывает DiffuseLerpA->ConnectExpression(*DiffuseLerp->GetInput(0))
1775 Вызывает DiffuseLerpB->ConnectExpression(*DiffuseLerp->GetInput(1))
1776 Вызывает DiffuseExpression->ConnectExpression(*DiffuseLerp->GetInput(2))
1778 Вызывает ColorExpression->ConnectExpression(*BaseColorMultiply->GetInput(0))
1779 Вызывает DiffuseLerp->ConnectExpression(*BaseColorMultiply->GetInput(1))
1781 Вызывает BaseColorMultiply->ConnectExpression(*BaseColorAdd->GetInput(0))
1782 Вызывает IncandescenceColorExpression->ConnectExpression(*BaseColorAdd->GetInput(1))
1784 Вызывает BaseColorAdd->ConnectExpression(*BaseColorTransparencyMultiply->GetInput(0))
1785 Вызывает TransparencyOneMinus->ConnectExpression(*BaseColorTransparencyMultiply->GetInput(1))
1787 Вызывает GlowIntensityExpression->ConnectExpression(*IncandescenceScaleMultiply->GetInput(0))
1788 Вызывает IncandescenceScale->ConnectExpression(*IncandescenceScaleMultiply->GetInput(1))
1790 Вызывает BaseColorTransparencyMultiply->ConnectExpression(*IncandescenceMultiply->GetInput(0))
1791 Вызывает IncandescenceScaleMultiply->ConnectExpression(*IncandescenceMultiply->GetInput(1))
1793 Вызывает TransparencyColorExpression->ConnectExpression(*TransparencyOneMinus->GetInput(0))
1795 Если (bIsTransparent)
1797   Вызывает TransparencyOneMinus->ConnectExpression(*BreakFloat3->GetInput(0))
1799   Вызывает BreakFloat3->ConnectExpression(*AddRG->GetInput(0), 0)
1800   Вызывает BreakFloat3->ConnectExpression(*AddRG->GetInput(1), 1)
1802   Вызывает AddRG->ConnectExpression(*AddRGB->GetInput(0))
1803   Вызывает BreakFloat3->ConnectExpression(*AddRGB->GetInput(1), 2)
1805   Вызывает AddRGB->ConnectExpression(*Divide->GetInput(0))
1806   Вызывает DivideConstant->ConnectExpression(*Divide->GetInput(1))
1810 Вызывает MaterialElement->GetBaseColor().SetExpression(BaseColorTransparencyMultiply)
1811 Вызывает MaterialElement->GetEmissiveColor().SetExpression(IncandescenceMultiply)
1812 Если (bIsTransparent)
1814   Вызывает MaterialElement->GetOpacity().SetExpression(Divide)
1815   Вызывает MaterialElement->SetParentLabel(TEXT("M_DatasmithAliasLambertTransparent"))
1817 Иначе
1818   Вызывает MaterialElement->SetParentLabel(TEXT("M_DatasmithAliasLambert"))
```

<a id="sym-193069"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::AddAlLightSourceParameters

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 1823 · function

```
void UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::AddAlLightSourceParameters(const TAlObjectPtr<AlShader> & Shader,TSharedPtr<IDatasmithUEPbrMaterialElement> MaterialElement)
```

AST · строки 1823–1946

```
1826 Объявляет — FColor Color(145, 148, 153);
1827 Объявляет — FColor TransparencyColor(0, 0, 0);
1828 Объявляет — FColor IncandescenceColor(0, 0, 0);
1829 Объявляет — double GlowIntensity = 0.0;
1831 Объявляет — AlList* List = Shader->fields();
1832 Цикл — for (AlShadingFieldItem* Item = static_cast<AlShadingFieldItem*>(List->first()); Item; Item = Item->nextField())
1834   Объявляет — double Value = 0.0f;
1835   Объявляет — statusCode ErrorCode = Shader->parameter(Item->field(), Value);
1836   Если (ErrorCode != 0)
1838     Переходит к следующей итерации — continue;
1841   Вызывает GetCommonParameters(Item->field(), Value, Color, TransparencyColor, IncandescenceColor, GlowIntensity)
1844 Объявляет — bool bIsTransparent = IsTransparent(TransparencyColor);
1847 Объявляет — IDatasmithMaterialExpressionColor* ColorExpression = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionColor>();
1848 Вызывает ColorExpression->SetName(TEXT("Color"))
1849 Записывает в ColorExpression->GetColor() значение FLinearColor::FromSRGBColor(Color)
1851 Объявляет — IDatasmithMaterialExpressionColor* IncandescenceColorExpression = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionColor>();
1852 Вызывает IncandescenceColorExpression->SetName(TEXT("IncandescenceColor"))
1853 Записывает в IncandescenceColorExpression->GetColor() значение FLinearColor::FromSRGBColor(IncandescenceColor)
1855 Объявляет — IDatasmithMaterialExpressionColor* TransparencyColorExpression = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionColor>();
1856 Вызывает TransparencyColorExpression->SetName(TEXT("TransparencyColor"))
1857 Записывает в TransparencyColorExpression->GetColor() значение FLinearColor::FromSRGBColor(TransparencyColor)
1859 Объявляет — IDatasmithMaterialExpressionScalar* GlowIntensityExpression = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
1860 Записывает в GlowIntensityExpression->GetScalar() значение GlowIntensity
1861 Вызывает GlowIntensityExpression->SetName(TEXT("GlowIntensity"))
1864 Объявляет — IDatasmithMaterialExpressionGeneric* BaseColorAdd = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
1865 Вызывает BaseColorAdd->SetExpressionName(TEXT("Add"))
1867 Объявляет — IDatasmithMaterialExpressionGeneric* BaseColorTransparencyMultiply = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
1868 Вызывает BaseColorTransparencyMultiply->SetExpressionName(TEXT("Multiply"))
1870 Объявляет — IDatasmithMaterialExpressionGeneric* IncandescenceMultiply = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
1871 Вызывает IncandescenceMultiply->SetExpressionName(TEXT("Multiply"))
1873 Объявляет — IDatasmithMaterialExpressionGeneric* IncandescenceScaleMultiply = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
1874 Вызывает IncandescenceScaleMultiply->SetExpressionName(TEXT("Multiply"))
1876 Объявляет — IDatasmithMaterialExpressionScalar* IncandescenceScale = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
1877 Записывает в IncandescenceScale->GetScalar() значение 100.0f
1879 Объявляет — IDatasmithMaterialExpressionGeneric* TransparencyOneMinus = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
1880 Вызывает TransparencyOneMinus->SetExpressionName(TEXT("OneMinus"))
1882 Объявляет — IDatasmithMaterialExpressionFunctionCall* BreakFloat3 = nullptr;
1883 Объявляет — IDatasmithMaterialExpressionGeneric* AddRG = nullptr;
1884 Объявляет — IDatasmithMaterialExpressionGeneric* AddRGB = nullptr;
1885 Объявляет — IDatasmithMaterialExpressionGeneric* Divide = nullptr;
1886 Объявляет — IDatasmithMaterialExpressionScalar* DivideConstant = nullptr;
1887 Если (bIsTransparent)
1889   Записывает в BreakFloat3 значение MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionFunctionCall>()
1890   Вызывает BreakFloat3->SetFunctionPathName(TEXT("/Engine/Functions/Engine_MaterialFunctions02/Utility/BreakFloat3Components.BreakFloat3Components"))
1892   Записывает в AddRG значение MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>()
1893   Вызывает AddRG->SetExpressionName(TEXT("Add"))
1895   Записывает в AddRGB значение MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>()
1896   Вызывает AddRGB->SetExpressionName(TEXT("Add"))
1898   Записывает в Divide значение MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>()
1899   Вызывает Divide->SetExpressionName(TEXT("Divide"))
1901   Записывает в DivideConstant значение MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>()
1902   Записывает в DivideConstant->GetScalar() значение 3.0f
1906 Вызывает ColorExpression->ConnectExpression(*BaseColorAdd->GetInput(0))
1907 Вызывает IncandescenceColorExpression->ConnectExpression(*BaseColorAdd->GetInput(1))
1909 Вызывает BaseColorAdd->ConnectExpression(*BaseColorTransparencyMultiply->GetInput(0))
1910 Вызывает TransparencyOneMinus->ConnectExpression(*BaseColorTransparencyMultiply->GetInput(1))
1912 Вызывает GlowIntensityExpression->ConnectExpression(*IncandescenceScaleMultiply->GetInput(0))
1913 Вызывает IncandescenceScale->ConnectExpression(*IncandescenceScaleMultiply->GetInput(1))
1915 Вызывает BaseColorTransparencyMultiply->ConnectExpression(*IncandescenceMultiply->GetInput(0))
1916 Вызывает IncandescenceScaleMultiply->ConnectExpression(*IncandescenceMultiply->GetInput(1))
1918 Вызывает TransparencyColorExpression->ConnectExpression(*TransparencyOneMinus->GetInput(0))
1920 Если (bIsTransparent)
1922   Вызывает TransparencyOneMinus->ConnectExpression(*BreakFloat3->GetInput(0))
1924   Вызывает BreakFloat3->ConnectExpression(*AddRG->GetInput(0), 0)
1925   Вызывает BreakFloat3->ConnectExpression(*AddRG->GetInput(1), 1)
1927   Вызывает AddRG->ConnectExpression(*AddRGB->GetInput(0))
1928   Вызывает BreakFloat3->ConnectExpression(*AddRGB->GetInput(1), 2)
1930   Вызывает AddRGB->ConnectExpression(*Divide->GetInput(0))
1931   Вызывает DivideConstant->ConnectExpression(*Divide->GetInput(1))
1935 Вызывает MaterialElement->GetBaseColor().SetExpression(BaseColorTransparencyMultiply)
1936 Вызывает MaterialElement->GetEmissiveColor().SetExpression(IncandescenceMultiply)
1938 Если (bIsTransparent)
1940   Вызывает MaterialElement->GetOpacity().SetExpression(Divide)
1941   Вызывает MaterialElement->SetParentLabel(TEXT("M_DatasmithAliasLightSourceTransparent"))
1943 Иначе
1944   Вызывает MaterialElement->SetParentLabel(TEXT("M_DatasmithAliasLightSource"))
```

<a id="sym-193070"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::AddAlPhongParameters

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 1948 · function

```
void UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::AddAlPhongParameters(const TAlObjectPtr<AlShader> & Shader,TSharedPtr<IDatasmithUEPbrMaterialElement> MaterialElement)
```

AST · строки 1948–2199

```
1951 Объявляет — FColor Color(145, 148, 153);
1952 Объявляет — FColor TransparencyColor(0, 0, 0);
1953 Объявляет — FColor IncandescenceColor(0, 0, 0);
1954 Объявляет — FColor SpecularColor(38, 38, 38);
1955 Объявляет — double Diffuse = 1.0;
1956 Объявляет — double GlowIntensity = 0.0;
1957 Объявляет — double Gloss = 0.8;
1958 Объявляет — double Shinyness = 20.0;
1959 Объявляет — double Specularity = 1.0;
1960 Объявляет — double Reflectivity = 0.5;
1962 Объявляет — AlList* List = Shader->fields();
1963 Цикл — for (AlShadingFieldItem* Item = static_cast<AlShadingFieldItem*>(List->first()); Item; Item = Item->nextField())
1965   Объявляет — double Value = 0.0f;
1966   Объявляет — statusCode ErrorCode = Shader->parameter(Item->field(), Value);
1967   Если (ErrorCode != 0)
1969     Переходит к следующей итерации — continue;
1972   Если (GetCommonParameters(Item->field(), Value, Color, TransparencyColor, IncandescenceColor, GlowIntensity))
1974     Переходит к следующей итерации — continue;
1977   Выбор ветви — switch (Item->field())
1979     Ветка AlShadingFields::kFLD_SHADING_PHONG_DIFFUSE
1980       Записывает в Diffuse значение Value
1981       Выходит из ближайшего цикла или switch — break;
1982     Ветка AlShadingFields::kFLD_SHADING_PHONG_GLOSS_
1983       Записывает в Gloss значение Value
1984       Выходит из ближайшего цикла или switch — break;
1985     Ветка AlShadingFields::kFLD_SHADING_PHONG_SPECULAR_R
1986       Записывает в SpecularColor.R значение (uint8)(255.f * Value)
1986       Операция — ;
1987       Выходит из ближайшего цикла или switch — break;
1988     Ветка AlShadingFields::kFLD_SHADING_PHONG_SPECULAR_G
1989       Записывает в SpecularColor.G значение (uint8)(255.f * Value)
1989       Операция — ;
1990       Выходит из ближайшего цикла или switch — break;
1991     Ветка AlShadingFields::kFLD_SHADING_PHONG_SPECULAR_B
1992       Записывает в SpecularColor.B значение (uint8)(255.f * Value)
1992       Операция — ;
1993       Выходит из ближайшего цикла или switch — break;
1994     Ветка AlShadingFields::kFLD_SHADING_PHONG_SPECULARITY_
1995       Записывает в Specularity значение Value
1996       Выходит из ближайшего цикла или switch — break;
1997     Ветка AlShadingFields::kFLD_SHADING_PHONG_SHINYNESS
1998       Записывает в Shinyness значение Value
1999       Выходит из ближайшего цикла или switch — break;
2000     Ветка AlShadingFields::kFLD_SHADING_PHONG_REFLECTIVITY
2001       Записывает в Reflectivity значение Value
2002       Выходит из ближайшего цикла или switch — break;
2006 Объявляет — bool bIsTransparent = IsTransparent(TransparencyColor);
2009 Объявляет — IDatasmithMaterialExpressionScalar* DiffuseExpression = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
2010 Записывает в DiffuseExpression->GetScalar() значение Diffuse
2011 Вызывает DiffuseExpression->SetName(TEXT("Diffuse"))
2013 Объявляет — IDatasmithMaterialExpressionScalar* GlossExpression = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
2014 Записывает в GlossExpression->GetScalar() значение Gloss
2015 Вызывает GlossExpression->SetName(TEXT("Gloss"))
2017 Объявляет — IDatasmithMaterialExpressionColor* SpecularColorExpression = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionColor>();
2018 Вызывает SpecularColorExpression->SetName(TEXT("SpecularColor"))
2019 Записывает в SpecularColorExpression->GetColor() значение FLinearColor::FromSRGBColor(SpecularColor)
2021 Объявляет — IDatasmithMaterialExpressionScalar* SpecularityExpression = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
2022 Записывает в SpecularityExpression->GetScalar() значение Specularity * 0.3
2023 Вызывает SpecularityExpression->SetName(TEXT("Specularity"))
2025 Объявляет — IDatasmithMaterialExpressionScalar* ShinynessExpression = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
2026 Записывает в ShinynessExpression->GetScalar() значение Shinyness
2027 Вызывает ShinynessExpression->SetName(TEXT("Shinyness"))
2029 Объявляет — IDatasmithMaterialExpressionScalar* ReflectivityExpression = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
2030 Записывает в ReflectivityExpression->GetScalar() значение Reflectivity
2031 Вызывает ReflectivityExpression->SetName(TEXT("Reflectivity"))
2033 Объявляет — IDatasmithMaterialExpressionColor* ColorExpression = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionColor>();
2034 Вызывает ColorExpression->SetName(TEXT("Color"))
2035 Записывает в ColorExpression->GetColor() значение FLinearColor::FromSRGBColor(Color)
2037 Объявляет — IDatasmithMaterialExpressionColor* IncandescenceColorExpression = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionColor>();
2038 Вызывает IncandescenceColorExpression->SetName(TEXT("IncandescenceColor"))
2039 Записывает в IncandescenceColorExpression->GetColor() значение FLinearColor::FromSRGBColor(IncandescenceColor)
2041 Объявляет — IDatasmithMaterialExpressionColor* TransparencyColorExpression = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionColor>();
2042 Вызывает TransparencyColorExpression->SetName(TEXT("TransparencyColor"))
2043 Записывает в TransparencyColorExpression->GetColor() значение FLinearColor::FromSRGBColor(TransparencyColor)
2045 Объявляет — IDatasmithMaterialExpressionScalar* GlowIntensityExpression = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
2046 Записывает в GlowIntensityExpression->GetScalar() значение GlowIntensity
2047 Вызывает GlowIntensityExpression->SetName(TEXT("GlowIntensity"))
2050 Объявляет — IDatasmithMaterialExpressionGeneric* ColorSpecLerp = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
2051 Вызывает ColorSpecLerp->SetExpressionName(TEXT("LinearInterpolate"))
2053 Объявляет — IDatasmithMaterialExpressionScalar* ColorSpecLerpValue = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
2054 Записывает в ColorSpecLerpValue->GetScalar() значение 0.96f
2056 Объявляет — IDatasmithMaterialExpressionGeneric* ColorMetallicLerp = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
2057 Вызывает ColorMetallicLerp->SetExpressionName(TEXT("LinearInterpolate"))
2059 Объявляет — IDatasmithMaterialExpressionGeneric* DiffuseLerp = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
2060 Вызывает DiffuseLerp->SetExpressionName(TEXT("LinearInterpolate"))
2062 Объявляет — IDatasmithMaterialExpressionScalar* DiffuseLerpA = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
2063 Записывает в DiffuseLerpA->GetScalar() значение 0.04f
2065 Объявляет — IDatasmithMaterialExpressionScalar* DiffuseLerpB = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
2066 Записывает в DiffuseLerpB->GetScalar() значение 1.0f
2068 Объявляет — IDatasmithMaterialExpressionGeneric* BaseColorMultiply = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
2069 Вызывает BaseColorMultiply->SetExpressionName(TEXT("Multiply"))
2071 Объявляет — IDatasmithMaterialExpressionGeneric* BaseColorAdd = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
2072 Вызывает BaseColorAdd->SetExpressionName(TEXT("Add"))
2074 Объявляет — IDatasmithMaterialExpressionGeneric* BaseColorTransparencyMultiply = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
2075 Вызывает BaseColorTransparencyMultiply->SetExpressionName(TEXT("Multiply"))
2077 Объявляет — IDatasmithMaterialExpressionGeneric* IncandescenceMultiply = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
2078 Вызывает IncandescenceMultiply->SetExpressionName(TEXT("Multiply"))
2080 Объявляет — IDatasmithMaterialExpressionGeneric* IncandescenceScaleMultiply = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
2081 Вызывает IncandescenceScaleMultiply->SetExpressionName(TEXT("Multiply"))
2083 Объявляет — IDatasmithMaterialExpressionScalar* IncandescenceScale = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
2084 Записывает в IncandescenceScale->GetScalar() значение 100.0f
2086 Объявляет — IDatasmithMaterialExpressionGeneric* ShinynessSubtract = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
2087 Вызывает ShinynessSubtract->SetExpressionName(TEXT("Subtract"))
2089 Объявляет — IDatasmithMaterialExpressionScalar* ShinynessSubtract2 = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
2090 Записывает в ShinynessSubtract2->GetScalar() значение 2.0f
2092 Объявляет — IDatasmithMaterialExpressionGeneric* ShinynessDivide = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
2093 Вызывает ShinynessDivide->SetExpressionName(TEXT("Divide"))
2095 Объявляет — IDatasmithMaterialExpressionScalar* ShinynessDivide98 = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>();
2096 Записывает в ShinynessDivide98->GetScalar() значение 98.0f
2098 Объявляет — IDatasmithMaterialExpressionGeneric* SpecularityMultiply = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
2099 Вызывает SpecularityMultiply->SetExpressionName(TEXT("Multiply"))
2101 Объявляет — IDatasmithMaterialExpressionGeneric* RoughnessOneMinus = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
2102 Вызывает RoughnessOneMinus->SetExpressionName(TEXT("OneMinus"))
2104 Объявляет — IDatasmithMaterialExpressionGeneric* TransparencyOneMinus = MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>();
2105 Вызывает TransparencyOneMinus->SetExpressionName(TEXT("OneMinus"))
2107 Объявляет — IDatasmithMaterialExpressionFunctionCall* BreakFloat3 = nullptr;
2108 Объявляет — IDatasmithMaterialExpressionGeneric* AddRG = nullptr;
2109 Объявляет — IDatasmithMaterialExpressionGeneric* AddRGB = nullptr;
2110 Объявляет — IDatasmithMaterialExpressionGeneric* Divide = nullptr;
2111 Объявляет — IDatasmithMaterialExpressionScalar* DivideConstant = nullptr;
2112 Если (bIsTransparent)
2114   Записывает в BreakFloat3 значение MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionFunctionCall>()
2115   Вызывает BreakFloat3->SetFunctionPathName(TEXT("/Engine/Functions/Engine_MaterialFunctions02/Utility/BreakFloat3Components.BreakFloat3Components"))
2117   Записывает в AddRG значение MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>()
2118   Вызывает AddRG->SetExpressionName(TEXT("Add"))
2120   Записывает в AddRGB значение MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>()
2121   Вызывает AddRGB->SetExpressionName(TEXT("Add"))
2123   Записывает в Divide значение MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionGeneric>()
2124   Вызывает Divide->SetExpressionName(TEXT("Divide"))
2126   Записывает в DivideConstant значение MaterialElement->AddMaterialExpression<IDatasmithMaterialExpressionScalar>()
2127   Записывает в DivideConstant->GetScalar() значение 3.0f
2131 Вызывает SpecularColorExpression->ConnectExpression(*ColorSpecLerp->GetInput(0))
2132 Вызывает ColorExpression->ConnectExpression(*ColorSpecLerp->GetInput(1))
2133 Вызывает ColorSpecLerpValue->ConnectExpression(*ColorSpecLerp->GetInput(2))
2135 Вызывает ColorExpression->ConnectExpression(*ColorMetallicLerp->GetInput(0))
2136 Вызывает ColorSpecLerp->ConnectExpression(*ColorMetallicLerp->GetInput(1))
2137 Вызывает GlossExpression->ConnectExpression(*ColorMetallicLerp->GetInput(2))
2139 Вызывает DiffuseLerpA->ConnectExpression(*DiffuseLerp->GetInput(0))
2140 Вызывает DiffuseLerpB->ConnectExpression(*DiffuseLerp->GetInput(1))
2141 Вызывает DiffuseExpression->ConnectExpression(*DiffuseLerp->GetInput(2))
2143 Вызывает ColorMetallicLerp->ConnectExpression(*BaseColorMultiply->GetInput(0))
2144 Вызывает DiffuseLerp->ConnectExpression(*BaseColorMultiply->GetInput(1))
2146 Вызывает BaseColorMultiply->ConnectExpression(*BaseColorAdd->GetInput(0))
2147 Вызывает IncandescenceColorExpression->ConnectExpression(*BaseColorAdd->GetInput(1))
2149 Вызывает BaseColorAdd->ConnectExpression(*BaseColorTransparencyMultiply->GetInput(0))
2150 Вызывает TransparencyOneMinus->ConnectExpression(*BaseColorTransparencyMultiply->GetInput(1))
2152 Вызывает GlowIntensityExpression->ConnectExpression(*IncandescenceScaleMultiply->GetInput(0))
2153 Вызывает IncandescenceScale->ConnectExpression(*IncandescenceScaleMultiply->GetInput(1))
2155 Вызывает BaseColorTransparencyMultiply->ConnectExpression(*IncandescenceMultiply->GetInput(0))
2156 Вызывает IncandescenceScaleMultiply->ConnectExpression(*IncandescenceMultiply->GetInput(1))
2158 Вызывает ShinynessExpression->ConnectExpression(*ShinynessSubtract->GetInput(0))
2159 Вызывает ShinynessSubtract2->ConnectExpression(*ShinynessSubtract->GetInput(1))
2161 Вызывает ShinynessSubtract->ConnectExpression(*ShinynessDivide->GetInput(0))
2162 Вызывает ShinynessDivide98->ConnectExpression(*ShinynessDivide->GetInput(1))
2164 Вызывает ShinynessDivide->ConnectExpression(*SpecularityMultiply->GetInput(0))
2165 Вызывает SpecularityExpression->ConnectExpression(*SpecularityMultiply->GetInput(1))
2167 Вызывает SpecularityMultiply->ConnectExpression(*RoughnessOneMinus->GetInput(0))
2169 Вызывает TransparencyColorExpression->ConnectExpression(*TransparencyOneMinus->GetInput(0))
2171 Если (bIsTransparent)
2173   Вызывает TransparencyOneMinus->ConnectExpression(*BreakFloat3->GetInput(0))
2175   Вызывает BreakFloat3->ConnectExpression(*AddRG->GetInput(0), 0)
2176   Вызывает BreakFloat3->ConnectExpression(*AddRG->GetInput(1), 1)
2178   Вызывает AddRG->ConnectExpression(*AddRGB->GetInput(0))
2179   Вызывает BreakFloat3->ConnectExpression(*AddRGB->GetInput(1), 2)
2181   Вызывает AddRGB->ConnectExpression(*Divide->GetInput(0))
2182   Вызывает DivideConstant->ConnectExpression(*Divide->GetInput(1))
2186 Вызывает MaterialElement->GetBaseColor().SetExpression(BaseColorTransparencyMultiply)
2187 Вызывает MaterialElement->GetMetallic().SetExpression(GlossExpression)
2188 Вызывает MaterialElement->GetSpecular().SetExpression(ReflectivityExpression)
2189 Вызывает MaterialElement->GetRoughness().SetExpression(RoughnessOneMinus)
2190 Вызывает MaterialElement->GetEmissiveColor().SetExpression(IncandescenceMultiply)
2191 Если (bIsTransparent)
2193   Вызывает MaterialElement->GetOpacity().SetExpression(Divide)
2194   Вызывает MaterialElement->SetParentLabel(TEXT("M_DatasmithAliasPhongTransparent"))
2196 Иначе
2197   Вызывает MaterialElement->SetParentLabel(TEXT("M_DatasmithAliasPhong"))
```

<a id="sym-193071"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireInterfaceModule::StartupModule

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 2204 · function

```
void UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireInterfaceModule::StartupModule()
```

AST · строки 2204–2230

```
2207 Объявляет — uint64 AliasVersion = IWireInterface::GetRequiredAliasVersion(LibAlias2027_0_0_Version);
2209 Ветка препроцессора — #ifdef OPEN_MODEL_2020
2211   Если (LibAlias2020_Version < AliasVersion && AliasVersion < LibAlias2021_Version)
2213     Объявляет — static const bool bIsDisplay = []() -> bool { UE_LOG(LogWireInterface, Warning, TEXT(WRONG_VERSION_TEXT)); return true; }();
2218     Завершает вызов без значения
2222 Если (LibAliasVersionMin <= AliasVersion && AliasVersion < LibAliasVersionMax)
2224   Объявляет — auto MakeInterfaceFunc = []() -> TSharedPtr<IWireInterface> { return MakeShared<FWireTranslatorImpl>(); };
2228   Вызывает IWireInterface::RegisterInterface(UE_OPENMODEL_MAJOR_VERSION, UE_OPENMODEL_MAJOR_VERSION, MoveTemp(MakeInterfaceFunc))
```

<a id="sym-193072"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireInterfaceModule::StartupModule::__anonc345415a0602

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 2214 · function

```
bool UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireInterfaceModule::StartupModule::__anonc345415a0602()
```

Лямбда AST · строки 2214–2217

```
2213 Захват лямбды — []
2215 Вызывает UE_LOG(LogWireInterface, Warning, TEXT(WRONG_VERSION_TEXT))
2216 Возвращает true
```

<a id="sym-193073"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireInterfaceModule::StartupModule::__anonc345415a0702

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 2225 · function

```
TSharedPtr<IWireInterface> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireInterfaceModule::StartupModule::__anonc345415a0702()
```

Лямбда AST · строки 2225–2227

```
2224 Захват лямбды — []
2226 Возвращает MakeShared<FWireTranslatorImpl>()
```

<a id="sym-193074"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireInterfaceModule::ShutdownModule

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 2232 · function

```
void UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireInterfaceModule::ShutdownModule()
```

AST · строки 2232–2241

```
2234 Ветка препроцессора — #if WIRE_MEMORY_CHECK
2236   Если (bool(AlUniverse::isInitialized()))
2238     Вызывает AlUniverse::deleteAll()
```

<a id="sym-193075"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::MakeMeshVisible

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 2246 · function

```
void UE_DATASMITHWIRETRANSLATOR_NAMESPACE::MakeMeshVisible(FMeshDescription & MeshDescription)
```

AST · строки 2246–2276

```
2248 Ветка препроцессора — #if MAKE_VISIBLE
2249   Объявляет — using namespace UE::Geometry;
2251   Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = MeshDescription.GetVertexPositions();
2253   Объявляет — TArrayView<FVector3f> Positions = VertexPositions.GetRawArray();
2254   Объявляет — TOrientedBox3<float> OBox = FitOrientedBox3Points<float>(Positions);
2256   Объявляет — FVertexArray& Vertices = MeshDescription.Vertices();
2257   Объявляет — const TMatrix3<float> Matrix = OBox.Frame.Rotation.ToRotationMatrix();
2259   Объявляет — constexpr float MinSize = 1.f;
2260   Объявляет — constexpr float MaxSize = 20.f;
2262   Объявляет — const float ScaleX = OBox.Extents.X < MinSize ? 20.f / OBox.Extents.X : OBox.Extents.X > MaxSize ? MaxSize / OBox.Extents.X : 10.f;
2263   Объявляет — const float ScaleY = OBox.Extents.Y < MinSize ? 20.f / OBox.Extents.Y : OBox.Extents.Y > MaxSize ? MaxSize / OBox.Extents.Y : 10.f;
2264   Объявляет — const float ScaleZ = OBox.Extents.Z < MinSize ? 20.f / OBox.Extents.Z : OBox.Extents.Z > MaxSize ? MaxSize / OBox.Extents.Z : 10.f;
2265   Вызывает UE_LOGF(LogWireInterface, Warning, "Scaling factor: %.3f %.3f %.3f", ScaleX, ScaleY, ScaleZ)
2266   Объявляет — const FVector3f AxisX = OBox.AxisX();
2267   Объявляет — const FVector3f AxisY = OBox.AxisY();
2268   Объявляет — const FVector3f AxisZ = OBox.AxisZ();
2270   Перебор — for (const FVertexID& VertexID : MeshDescription.Vertices().GetElementIDs())
2272     Объявляет — FVector3f P = VertexPositions[VertexID] - OBox.Frame.Origin;
2273     Записывает в VertexPositions[VertexID] значение ((P | AxisX) * ScaleX) * AxisX + ((P | AxisY) * ScaleY) * AxisY + ((P | AxisZ) * ScaleZ) * AxisZ
```

<a id="sym-193076"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireInterfaceModule::StartupModule

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 2289 · function

```
void UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireInterfaceModule::StartupModule()
```

AST · строки 2289–2291

```
2290 Пустое тело функции.
```

<a id="sym-193077"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireInterfaceModule::ShutdownModule

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.cpp, строка 2293 · function

```
void UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireInterfaceModule::ShutdownModule()
```

AST · строки 2293–2295

```
2294 Пустое тело функции.
```

<a id="sym-193078"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FWireTranslatorImpl

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 41 · function

```
UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FWireTranslatorImpl()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-193079"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::~FWireTranslatorImpl

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 43 · prototype

```
UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::~FWireTranslatorImpl()
```

[Разбор связанной реализации](symbols-0194.md#sym-193039)

<a id="sym-193080"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::Initialize

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 46 · prototype

```
bool UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::Initialize(const TCHAR * InSceneFullName)
```

[Разбор связанной реализации](symbols-0194.md#sym-193038)

Комментарий исходника

```
Begin IWrieInterface
```

<a id="sym-193081"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::Load

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 47 · prototype

```
bool UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::Load(TSharedPtr<IDatasmithScene> InScene)
```

[Разбор связанной реализации](symbols-0194.md#sym-193041)

<a id="sym-193082"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::SetImportSettings

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 48 · prototype

```
void UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::SetImportSettings(const FWireSettings & Options)
```

[Разбор связанной реализации](symbols-0194.md#sym-193040)

<a id="sym-193083"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::SetOutputPath

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 49 · function

```
void UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::SetOutputPath(const FString & Path)
```

Выполняет присваивание OutputPath из Path. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–49

```
49 Записывает в OutputPath значение Path
```

<a id="sym-193084"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::LoadStaticMesh

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 51 · prototype

```
bool UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::LoadStaticMesh(const TSharedPtr<IDatasmithMeshElement> MeshElement,FDatasmithMeshElementPayload & OutMeshPayload,const FDatasmithTessellationOptions & InTessellationOptions)
```

[Разбор связанной реализации](symbols-0194.md#sym-193057)

<a id="sym-193085"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::TraverseModel

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 56 · prototype

```
bool UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::TraverseModel()
```

[Разбор связанной реализации](symbols-0194.md#sym-193042)

Комментарий исходника

```
Model traversal
```

<a id="sym-193086"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::TraverseDag

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 57 · prototype

```
TSharedPtr<IDatasmithActorElement> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::TraverseDag(const FAlDagNodePtr & DagNode)
```

[Разбор связанной реализации](symbols-0194.md#sym-193043)

<a id="sym-193087"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::ProcessGeometryNode

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 59 · prototype

```
TSharedPtr<IDatasmithActorElement> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::ProcessGeometryNode(const FAlDagNodePtr & GeomNode,const TAlObjectPtr<AlLayer> & ParentLayer=TAlObjectPtr<AlLayer> ())
```

[Разбор связанной реализации](symbols-0194.md#sym-193046)

<a id="sym-193088"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::TraverseGroupNode

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 60 · prototype

```
TSharedPtr<IDatasmithActorElement> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::TraverseGroupNode(const FAlDagNodePtr & GroupNode,const TAlObjectPtr<AlLayer> & ParentLayer=TAlObjectPtr<AlLayer> ())
```

[Разбор связанной реализации](symbols-0194.md#sym-193044)

<a id="sym-193089"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::ProcessGroupNode

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 61 · prototype

```
TSharedPtr<IDatasmithActorElement> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::ProcessGroupNode(const FAlDagNodePtr & GroupNode,const TAlObjectPtr<AlLayer> & ParentLayer=TAlObjectPtr<AlLayer> ())
```

[Разбор связанной реализации](symbols-0194.md#sym-193045)

<a id="sym-193090"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::ProcessBodyNode

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 62 · prototype

```
TSharedPtr<IDatasmithActorElement> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::ProcessBodyNode(TSharedPtr<FBodyNode> & BodyNode,const FAlDagNodePtr & GroupNode,const TAlObjectPtr<AlLayer> & ParentLayer=TAlObjectPtr<AlLayer> ())
```

[Разбор связанной реализации](symbols-0194.md#sym-193047)

<a id="sym-193091"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::ProcessPatchMesh

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 63 · prototype

```
TSharedPtr<IDatasmithActorElement> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::ProcessPatchMesh(TSharedPtr<FPatchMesh> & PatchMesh,const FAlDagNodePtr & GroupNode,const TAlObjectPtr<AlLayer> & ParentLayer=TAlObjectPtr<AlLayer> ())
```

[Разбор связанной реализации](symbols-0194.md#sym-193048)

<a id="sym-193092"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FindOrAddLayerActor

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 65 · prototype

```
TSharedPtr<IDatasmithActorElement> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FindOrAddLayerActor(const TAlObjectPtr<AlLayer> & Layer)
```

[Разбор связанной реализации](symbols-0194.md#sym-193056)

<a id="sym-193093"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FindOrAddMeshElement

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 66 · prototype

```
TSharedPtr<IDatasmithMeshElement> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FindOrAddMeshElement(const FAlDagNodePtr & GeomNode)
```

[Разбор связанной реализации](symbols-0194.md#sym-193049)

<a id="sym-193094"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FindOrAddMeshElement

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 67 · prototype

```
TSharedPtr<IDatasmithMeshElement> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FindOrAddMeshElement(TSharedPtr<FBodyNode> & BodyNode)
```

[Разбор связанной реализации](symbols-0194.md#sym-193051)

<a id="sym-193095"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FindOrAddMeshElement

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 68 · prototype

```
TSharedPtr<IDatasmithMeshElement> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FindOrAddMeshElement(TSharedPtr<FPatchMesh> & PatchMesh)
```

[Разбор связанной реализации](symbols-0194.md#sym-193053)

<a id="sym-193096"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::IsTransparent

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 71 · function

```
bool UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::IsTransparent(FColor & TransparencyColor)
```

AST · строки 71–75

```
73 Объявляет — float Opacity = 1.0f - ((float)(TransparencyColor.R + TransparencyColor.G + TransparencyColor.B)) / 765.0f;
74 Возвращает !FMath::IsNearlyEqual(Opacity, 1.0f)
```

<a id="sym-193097"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::GetCommonParameters

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 77 · prototype

```
bool UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::GetCommonParameters(int32 Field,double Value,FColor & Color,FColor & TransparencyColor,FColor & IncandescenceColor,double GlowIntensity)
```

[Разбор связанной реализации](symbols-0194.md#sym-193066)

<a id="sym-193098"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::AddAlBlinnParameters

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 79 · prototype

```
void UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::AddAlBlinnParameters(const TAlObjectPtr<AlShader> & Shader,TSharedPtr<IDatasmithUEPbrMaterialElement> MaterialElement)
```

[Разбор связанной реализации](symbols-0194.md#sym-193067)

<a id="sym-193099"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::AddAlLambertParameters

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 80 · prototype

```
void UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::AddAlLambertParameters(const TAlObjectPtr<AlShader> & Shader,TSharedPtr<IDatasmithUEPbrMaterialElement> MaterialElement)
```

[Разбор связанной реализации](symbols-0194.md#sym-193068)

<a id="sym-193100"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::AddAlLightSourceParameters

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 81 · prototype

```
void UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::AddAlLightSourceParameters(const TAlObjectPtr<AlShader> & Shader,TSharedPtr<IDatasmithUEPbrMaterialElement> MaterialElement)
```

[Разбор связанной реализации](symbols-0194.md#sym-193069)

<a id="sym-193101"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::AddAlPhongParameters

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 82 · prototype

```
void UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::AddAlPhongParameters(const TAlObjectPtr<AlShader> & Shader,TSharedPtr<IDatasmithUEPbrMaterialElement> MaterialElement)
```

[Разбор связанной реализации](symbols-0194.md#sym-193070)

<a id="sym-193102"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FindOrAddMaterial

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 84 · prototype

```
TSharedPtr<IDatasmithBaseMaterialElement> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FindOrAddMaterial(const TAlObjectPtr<AlShader> & Shader)
```

[Разбор связанной реализации](symbols-0194.md#sym-193065)

<a id="sym-193103"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::GetMeshDescription

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 87 · prototype

```
TOptional<FMeshDescription> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::GetMeshDescription(TSharedPtr<IDatasmithMeshElement> MeshElement,CADLibrary::FMeshParameters & OutMeshParameters)
```

[Разбор связанной реализации](symbols-0194.md#sym-193058)

Комментарий исходника

```
Geometry retrieval
```

<a id="sym-193104"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::GetModelConverter

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 88 · prototype

```
TSharedPtr<CADLibrary::ICADModelConverter> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::GetModelConverter() const
```

[Разбор связанной реализации](symbols-0194.md#sym-193064)

<a id="sym-193105"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::GetMeshDescriptionFromBodyNode

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 89 · prototype

```
TOptional<FMeshDescription> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::GetMeshDescriptionFromBodyNode(TSharedPtr<FBodyNode> & BodyNode,TSharedPtr<IDatasmithMeshElement> MeshElement,CADLibrary::FMeshParameters & MeshParameters)
```

[Разбор связанной реализации](symbols-0194.md#sym-193059)

<a id="sym-193106"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::GetMeshDescriptionFromPatchMesh

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 90 · prototype

```
TOptional<FMeshDescription> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::GetMeshDescriptionFromPatchMesh(TSharedPtr<FPatchMesh> & PatchMesh,TSharedPtr<IDatasmithMeshElement> MeshElement,CADLibrary::FMeshParameters & MeshParameters)
```

[Разбор связанной реализации](symbols-0194.md#sym-193060)

<a id="sym-193107"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::GetMeshDescriptionFromParametricNode

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 91 · prototype

```
TOptional<FMeshDescription> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::GetMeshDescriptionFromParametricNode(const FAlDagNodePtr & DagNode,TSharedPtr<IDatasmithMeshElement> MeshElement,CADLibrary::FMeshParameters & MeshParameters)
```

[Разбор связанной реализации](symbols-0194.md#sym-193062)

<a id="sym-193108"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::GetMeshDescriptionFromMeshNode

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 92 · prototype

```
TOptional<FMeshDescription> UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::GetMeshDescriptionFromMeshNode(const FAlDagNodePtr & MeshNode,TSharedPtr<IDatasmithMeshElement> MeshElement,CADLibrary::FMeshParameters & MeshParameters)
```

[Разбор связанной реализации](symbols-0194.md#sym-193063)

<a id="sym-193109"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FindOrAddDagNode

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Private/WireInterfaceImpl.h, строка 94 · function

```
FAlDagNodePtr UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FWireTranslatorImpl::FindOrAddDagNode(AlDagNode * InDagNode)
```

AST · строки 94–113

```
96 Если (!InDagNode)
98   Возвращает FAlDagNodePtr()
101 Если (FAlDagNodePtr* DagNodePtr = EncounteredNodes.Find(InDagNode))
103   Ветка препроцессора — #if WIRE_MEMORY_CHECK
104     Вызывает ensure(false)
106   Возвращает *DagNodePtr
109 Объявляет — FAlDagNodePtr& NewDagNode = EncounteredNodes.Add(InDagNode);
110 Записывает в NewDagNode значение InDagNode
112 Возвращает NewDagNode
```

<a id="sym-193110"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FDatasmithWireTranslatorModule::Get

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Public/WireInterfaceModule.h, строка 19 · function

```
FDatasmithWireTranslatorModule & UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FDatasmithWireTranslatorModule::Get()
```

Границы Ctags · строки 19–22

```
21 Возвращает FModuleManager::LoadModuleChecked< FDatasmithWireTranslatorModule >(UE_STRINGIZE(UE_DATASMITHWIRETRANSLATOR_MODULE_NAME))
```

<a id="sym-193111"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FDatasmithWireTranslatorModule::IsAvailable

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Public/WireInterfaceModule.h, строка 24 · function

```
bool UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FDatasmithWireTranslatorModule::IsAvailable()
```

AST · строки 24–27

```
26 Возвращает FModuleManager::Get().IsModuleLoaded(UE_STRINGIZE(UE_DATASMITHWIRETRANSLATOR_MODULE_NAME))
```

<a id="sym-193112"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FDatasmithWireTranslatorModule::StartupModule

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Public/WireInterfaceModule.h, строка 29 · prototype

```
void UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FDatasmithWireTranslatorModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-193113"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FDatasmithWireTranslatorModule::ShutdownModule

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Public/WireInterfaceModule.h, строка 31 · prototype

```
void UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FDatasmithWireTranslatorModule::ShutdownModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-193114"></a>

## UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FDatasmithWireTranslatorModule::GetTempDir

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/Public/WireInterfaceModule.h, строка 33 · prototype

```
FString UE_DATASMITHWIRETRANSLATOR_NAMESPACE::FDatasmithWireTranslatorModule::GetTempDir() const
```

Реализация для этой записи пока не установлена.

<a id="sym-193115"></a>

## UDatasmithAdditionalData::UDatasmithAdditionalData

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithAdditionalData.cpp, строка 8 · function

```
UDatasmithAdditionalData::UDatasmithAdditionalData()
```

AST · строки 8–11

```
9 Пустое тело функции.
```

<a id="sym-193116"></a>

## ADatasmithAreaLightActor::ADatasmithAreaLightActor

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithAreaLightActor.cpp, строка 7 · function

```
ADatasmithAreaLightActor::ADatasmithAreaLightActor()
```

AST · строки 7–24

```
8 Инициализирует — : Mobility( EComponentMobility::Static ) , LightType( EDatasmithAreaLightActorType::Point ) , LightShape( EDatasmithAreaLightActorShape::Rectangle ) , Dimensions( 100.f, 100.f ) , Intensity( 10.f ) , IntensityUnits( ELightUnits::Candelas ) , Color( FLinearColor::White ) , Temperature( 6500.f ) , IESTexture( nullptr ) , Rotation( ForceInit ) , SourceRadius( 0.f ) , SourceLength( 0.f ) , AttenuationRadius( 1000.f ) , SpotlightInnerAngle(1.f) , SpotlightOuterAngle(44.f)
23 Пустое тело функции.
```

<a id="sym-193117"></a>

## FDatasmithImportInfo::GetAssetRegistryTags

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithAssetImportData.cpp, строка 21 · function

```
void FDatasmithImportInfo::GetAssetRegistryTags(TArray<UObject::FAssetRegistryTag> & OutTags) const
```

AST · строки 21–29

```
23 Объявляет — FAssetRegistryTagsContextData TagsContext(nullptr, EAssetRegistryTagsCaller::Uncategorized);
24 Вызывает GetAssetRegistryTags(TagsContext)
25 Перебор — for (TPair<FName, UObject::FAssetRegistryTag>& Pair : TagsContext.Tags)
27   Вызывает OutTags.Add(MoveTemp(Pair.Value))
```

<a id="sym-193118"></a>

## FDatasmithImportInfo::GetAssetRegistryTags

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithAssetImportData.cpp, строка 31 · function

```
void FDatasmithImportInfo::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 31–37

```
33 Операция — using FAssetRegistryTag = UObject::FAssetRegistryTag;
35 Вызывает Context.AddTag(FAssetRegistryTag(TEXT("SourceUri"), SourceUri, FAssetRegistryTag::TT_Hidden))
36 Вызывает Context.AddTag(FAssetRegistryTag(TEXT("SourceHash"), SourceHash, FAssetRegistryTag::TT_Hidden))
```

<a id="sym-193119"></a>

## UDatasmithSceneImportData::CanEditChange

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithAssetImportData.cpp, строка 40 · function

```
bool UDatasmithSceneImportData::CanEditChange(const FProperty * InProperty) const
```

AST · строки 40–53

```
42 Если (!Super::CanEditChange(InProperty))
44   Возвращает false
47 Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(FDatasmithImportBaseOptions, bIncludeAnimation))
49   Возвращает BaseOptions.CanIncludeAnimation()
52 Возвращает true
```

<a id="sym-193120"></a>

## UDatasmithStaticMeshImportData::GetImportDataForStaticMesh

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithAssetImportData.cpp, строка 56 · function

```
UDatasmithStaticMeshImportData * UDatasmithStaticMeshImportData::GetImportDataForStaticMesh(UStaticMesh * StaticMesh,TOptional<DefaultOptionsPair> DefaultImportOptions)
```

AST · строки 56–86

```
58 Если ( !StaticMesh )
60   Возвращает nullptr
63 Объявляет — UDatasmithStaticMeshImportData* ImportData = nullptr;
65 Записывает в ImportData значение Cast< UDatasmithStaticMeshImportData >( StaticMesh->GetAssetImportData())
66 Если ( !ImportData )
68   Записывает в ImportData значение NewObject< UDatasmithStaticMeshImportData >( StaticMesh )
70   Если ( DefaultImportOptions.IsSet() )
72     Записывает в ImportData->ImportOptions значение DefaultImportOptions.GetValue().Key
73     Записывает в ImportData->AssetImportOptions значение DefaultImportOptions.GetValue().Value
77   Если ( StaticMesh->GetAssetImportData() != nullptr )
79     Записывает в ImportData->SourceData значение StaticMesh->GetAssetImportData()->SourceData
82   Вызывает StaticMesh->SetAssetImportData(ImportData)
85 Возвращает ImportData
```

<a id="sym-193121"></a>

## UDatasmithStaticMeshCADImportData::GetCADImportDataForStaticMesh

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithAssetImportData.cpp, строка 91 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UDatasmithStaticMeshCADImportData * UDatasmithStaticMeshCADImportData::GetCADImportDataForStaticMesh(UStaticMesh * StaticMesh,TOptional<DefaultOptionsTuple> DefaultImportOptions)
```

AST · строки 91–121

```
93 Вызывает check( StaticMesh )
95 Объявляет — UDatasmithStaticMeshCADImportData* ImportData = Cast< UDatasmithStaticMeshCADImportData >( StaticMesh->GetAssetImportData());
97 Если ( !ImportData )
99   Записывает в ImportData значение NewObject< UDatasmithStaticMeshCADImportData >( StaticMesh )
103   Если ( StaticMesh->GetAssetImportData() != nullptr )
105     Записывает в ImportData->SourceData значение StaticMesh->GetAssetImportData()->SourceData
108   Вызывает StaticMesh->SetAssetImportData(ImportData)
111 Если ( DefaultImportOptions.IsSet() )
113   Объявляет — DefaultOptionsTuple& Value = DefaultImportOptions.GetValue();
115   Записывает в ImportData->TessellationOptions значение Value.Get<0>()
116   Записывает в ImportData->ImportOptions значение Value.Get<1>()
117   Записывает в ImportData->AssetImportOptions значение Value.Get<2>()
120 Возвращает ImportData
```

<a id="sym-193122"></a>

## UDatasmithStaticMeshCADImportData::SetResourcePath

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithAssetImportData.cpp, строка 123 · function

```
void UDatasmithStaticMeshCADImportData::SetResourcePath(const FString & FilePath)
```

AST · строки 123–145

```
125 Вызывает check(FPaths::FileExists(FilePath))
127 Записывает в ResourceFilename значение FPaths::GetCleanFilename(FilePath)
129 Объявляет — static TArray<FString> AuxiliaryExtentions = { TEXT(".ext"), };
133 Вызывает AuxiliaryFilenames.Empty(AuxiliaryExtentions.Num())
134 Перебор — for (const FString& Ext : AuxiliaryExtentions)
136   Объявляет — FString AuxililaryFilePath = FilePath + Ext;
137   Если (FPaths::FileExists(AuxililaryFilePath))
139     Вызывает AuxiliaryFilenames.Add(FPaths::GetCleanFilename(AuxililaryFilePath))
144 Записывает в ResourcePath значение FPaths::ConvertRelativePathToFull(FilePath)
```

<a id="sym-193123"></a>

## UDatasmithStaticMeshCADImportData::GetResourcePath

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithAssetImportData.cpp, строка 147 · function

```
const FString & UDatasmithStaticMeshCADImportData::GetResourcePath()
```

Границы Ctags · строки 147–152

```
149 Вызывает check(!ResourcePath.IsEmpty())
151 Возвращает ResourcePath
```

<a id="sym-193124"></a>

## UDatasmithStaticMeshCADImportData::Serialize

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithAssetImportData.cpp, строка 155 · function

```
void UDatasmithStaticMeshCADImportData::Serialize(FArchive & Ar)
```

AST · строки 155–180

```
157 Вызывает UE_LOGF(LogDatasmithContent, Log, "Do not use the UDatasmithStaticMeshCADImportData to store CAD data as the class is now deprecated.")
158 Вызывает Super::Serialize(Ar)
160 Вызывает Ar.UsingCustomVersion(FEnterpriseObjectVersion::GUID)
163 Объявляет — bool bIsEditorDataIncluded = true;
164 Если (Ar.CustomVer(FEnterpriseObjectVersion::GUID) >= FEnterpriseObjectVersion::FixSerializationOfBulkAndExtraData)
166   Объявляет — FStripDataFlags StripFlags( Ar );
167   Записывает в bIsEditorDataIncluded значение !StripFlags.IsEditorDataStripped()
170 Ветка препроцессора — #if WITH_EDITORONLY_DATA
172   Если (!bIsEditorDataIncluded || SourceData.SourceFiles.Num() == 0)
174     Завершает вызов без значения
177   Объявляет — TArray<uint8> ByteArray;
178   Операция — Ar << ByteArray
```

<a id="sym-193125"></a>

## Datasmith::GetAssetImportData

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithAssetImportData.cpp, строка 184 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UAssetImportData * Datasmith::GetAssetImportData(UObject * Asset)
```

AST · строки 184–202

```
186 Ветка препроцессора — #if WITH_EDITOR
187   Если (UStaticMesh* Mesh = Cast<UStaticMesh>(Asset))
189     Возвращает Mesh->GetAssetImportData()
191   Иначе
191     Если (UTexture* Texture = Cast<UTexture>(Asset))
193       Возвращает Texture->AssetImportData
195     Иначе
195       Если (UMaterialInterface* Material = Cast<UMaterialInterface>(Asset))
197         Возвращает Material->AssetImportData
201 Возвращает nullptr
```

<a id="sym-193126"></a>

## UDatasmithAssetUserData::IsPostLoadThreadSafe

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithAssetUserData.cpp, строка 14 · function

```
bool UDatasmithAssetUserData::IsPostLoadThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 14–17

```
16 Возвращает true
```

<a id="sym-193127"></a>

## UDatasmithAssetUserData::PostLoad

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithAssetUserData.cpp, строка 19 · function

```
void UDatasmithAssetUserData::PostLoad()
```

AST с фрагментами · строки 19–36

```
21 Вызывает Super::PostLoad()
24 Вызывает ClearFlags(RF_Transactional)
28 Цикл — for (auto It = ObjectTemplates.CreateIterator(); It; ++It)
30   Если (!It->Value)
32     Вызывает It.RemoveCurrent()
33     Вызывает UE_LOGF(LogDatasmithContent, Warning, "Serialization issue: null value found in templates")
```

<a id="sym-193128"></a>

## UDatasmithAssetUserData::GetDatasmithUserData

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithAssetUserData.cpp, строка 42 · function

```
UDatasmithAssetUserData * UDatasmithAssetUserData::GetDatasmithUserData(UObject * Object)
```

AST · строки 42–55

```
44 Если (AActor* Actor = Cast<AActor>(Object))
46   Записывает в Object значение Actor->GetRootComponent()
49 Если (IInterface_AssetUserData* AssetUserData = Cast<IInterface_AssetUserData>(Object))
51   Возвращает Cast<UDatasmithAssetUserData>(AssetUserData->GetAssetUserDataOfClass(UDatasmithAssetUserData::StaticClass()))
54 Возвращает nullptr
```

<a id="sym-193129"></a>

## UDatasmithAssetUserData::GetDatasmithUserDataValueForKey

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithAssetUserData.cpp, строка 57 · function

```
FString UDatasmithAssetUserData::GetDatasmithUserDataValueForKey(UObject * Object,FName Key,bool bPartialMatchKey)
```

AST · строки 57–90

```
59 Если (Object)
61   Если (UDatasmithAssetUserData* AssetUserData = GetDatasmithUserData(Object))
63     Объявляет — FString Value;
65     Если (bPartialMatchKey)
67       Объявляет — const FString KeyString = Key.ToString();
69       Перебор — for (TPair<FName, FString> KeyValuePair : AssetUserData->MetaData)
71         Если (KeyValuePair.Key.ToString().Contains(KeyString))
73           Записывает в Value значение KeyValuePair.Value
74           Выходит из ближайшего цикла или switch — break;
78     Иначе
80       Если (FString* ValuePtr = AssetUserData->MetaData.Find(Key))
82         Записывает в Value значение *ValuePtr
86     Возвращает Value
89 Возвращает FString()
```

<a id="sym-193130"></a>

## UDatasmithAssetUserData::GetDatasmithUserDataValuesForKey

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithAssetUserData.cpp, строка 92 · function

```
TArray<FString> UDatasmithAssetUserData::GetDatasmithUserDataValuesForKey(UObject * Object,FName Key,bool bPartialMatchKey)
```

AST · строки 92–124

```
94 Если (Object)
96   Если (UDatasmithAssetUserData* AssetUserData = GetDatasmithUserData(Object))
98     Объявляет — TArray<FString> Values;
100     Если (bPartialMatchKey)
102       Объявляет — const FString KeyString = Key.ToString();
104       Перебор — for (TPair<FName, FString> KeyValuePair : AssetUserData->MetaData)
106         Если (KeyValuePair.Key.ToString().Contains(KeyString))
108           Вызывает Values.Add(KeyValuePair.Value)
112     Иначе
114       Если (FString* ValuePtr = AssetUserData->MetaData.Find(Key))
116         Вызывает Values.Add(*ValuePtr)
120     Возвращает Values
123 Возвращает {}
```

<a id="sym-193131"></a>

## UDatasmithAssetUserData::SetDatasmithUserDataValueForKey

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithAssetUserData.cpp, строка 126 · function

```
bool UDatasmithAssetUserData::SetDatasmithUserDataValueForKey(UObject * Object,FName Key,const FString & Value)
```

AST · строки 126–152

```
129 Если (AActor* Actor = Cast<AActor>(Object))
131   Записывает в Object значение Actor->GetRootComponent()
134 Если (IInterface_AssetUserData* AssetUserData = Cast<IInterface_AssetUserData>(Object))
136   Объявляет — UDatasmithAssetUserData* DatasmithUserData = AssetUserData->GetAssetUserData< UDatasmithAssetUserData >();
138   Если (!DatasmithUserData)
140     Записывает в DatasmithUserData значение NewObject<UDatasmithAssetUserData>(Object, NAME_None, RF_Public | RF_Transactional)
141     Вызывает AssetUserData->AddAssetUserData(DatasmithUserData)
145   Вызывает DatasmithUserData->MetaData.Add(Key, Value)
146   Вызывает DatasmithUserData->MetaData.KeySort(FNameLexicalLess())
148   Возвращает true
151 Возвращает false
```

<a id="sym-193132"></a>

## UDatasmithContentBlueprintLibrary::GetDatasmithUserData

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithContentBlueprintLibrary.cpp, строка 13 · function

```
UDatasmithAssetUserData * UDatasmithContentBlueprintLibrary::GetDatasmithUserData(UObject * Object)
```

Возвращает результат UDatasmithAssetUserData::GetDatasmithUserData с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает UDatasmithAssetUserData::GetDatasmithUserData(Object)
```

<a id="sym-193133"></a>

## UDatasmithContentBlueprintLibrary::GetDatasmithUserDataValueForKey

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithContentBlueprintLibrary.cpp, строка 18 · function

```
FString UDatasmithContentBlueprintLibrary::GetDatasmithUserDataValueForKey(UObject * Object,FName Key,bool bPartialMatchKey)
```

Возвращает результат UDatasmithAssetUserData::GetDatasmithUserDataValueForKey с аргументами Object, Key, bPartialMatchKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает UDatasmithAssetUserData::GetDatasmithUserDataValueForKey(Object, Key, bPartialMatchKey)
```

<a id="sym-193134"></a>

## UDatasmithContentBlueprintLibrary::GetDatasmithUserDataValuesForKey

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithContentBlueprintLibrary.cpp, строка 23 · function

```
TArray<FString> UDatasmithContentBlueprintLibrary::GetDatasmithUserDataValuesForKey(UObject * Object,FName Key,bool bPartialMatchKey)
```

Возвращает результат UDatasmithAssetUserData::GetDatasmithUserDataValuesForKey с аргументами Object, Key, bPartialMatchKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает UDatasmithAssetUserData::GetDatasmithUserDataValuesForKey(Object, Key, bPartialMatchKey)
```

<a id="sym-193135"></a>

## UDatasmithContentBlueprintLibrary::GetDatasmithUserDataKeysAndValuesForValue

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithContentBlueprintLibrary.cpp, строка 28 · function

```
void UDatasmithContentBlueprintLibrary::GetDatasmithUserDataKeysAndValuesForValue(UObject * Object,const FString & StringToMatch,TArray<FName> & OutKeys,TArray<FString> & OutValues)
```

AST · строки 28–47

```
30 Вызывает OutKeys.Reset()
31 Вызывает OutValues.Reset()
33 Если (Object)
35   Если (UDatasmithAssetUserData* AssetUserData = GetDatasmithUserData(Object))
37     Перебор — for (const TPair<FName, FString>& Kvp : AssetUserData->MetaData)
39       Если (Kvp.Value.Contains(StringToMatch))
41         Вызывает OutKeys.Add(Kvp.Key)
42         Вызывает OutValues.Add(Kvp.Value)
```

<a id="sym-193136"></a>

## UDatasmithContentBlueprintLibrary::GetAllDatasmithUserData

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithContentBlueprintLibrary.cpp, строка 51 · function

```
void UDatasmithContentBlueprintLibrary::GetAllDatasmithUserData(TSubclassOf<UObject> ObjectClass,TArray<UDatasmithAssetUserData * > & OutUserData)
```

AST · строки 51–69

```
53 Вызывает OutUserData.Reset()
55 Если (ObjectClass && ObjectClass->IsChildOf<AActor>())
57   Записывает в ObjectClass значение UActorComponent::StaticClass()
60 Цикл — for (TObjectIterator<UDatasmithAssetUserData> It; It; ++It)
62   Объявляет — UDatasmithAssetUserData* UserData = *It;
63   Объявляет — UObject* Object = UserData->GetOuter();
64   Если (ObjectClass == nullptr || Object->IsA(ObjectClass.Get()))
66     Вызывает OutUserData.Add(UserData)
```

<a id="sym-193137"></a>

## UDatasmithContentBlueprintLibrary::GetAllObjectsAndValuesForKey

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithContentBlueprintLibrary.cpp, строка 71 · function

```
void UDatasmithContentBlueprintLibrary::GetAllObjectsAndValuesForKey(FName Key,TSubclassOf<UObject> ObjectClass,TArray<UObject * > & OutObjects,TArray<FString> & OutValues)
```

AST · строки 71–100

```
73 Вызывает OutObjects.Reset()
74 Вызывает OutValues.Reset()
76 Если (Key.IsNone())
78   Завершает вызов без значения
81 Объявляет — TArray<UDatasmithAssetUserData*> AssetUserDatas;
82 Вызывает GetAllDatasmithUserData(ObjectClass, AssetUserDatas)
84 Перебор — for (UDatasmithAssetUserData* AssetUserData : AssetUserDatas)
86   Если (FString* Value = AssetUserData->MetaData.Find(Key))
88     Объявляет — UObject* Object = AssetUserData->GetOuter();
89     Если (ObjectClass->IsChildOf<AActor>())
91       Если (UActorComponent* ActorComponent = Cast<UActorComponent>(Object))
93         Записывает в Object значение ActorComponent->GetOwner()
96     Вызывает OutObjects.Add(Object)
97     Вызывает OutValues.Add(*Value)
```

<a id="sym-193138"></a>

## FDatasmithContentModule::StartupModule

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithContentModule.cpp, строка 21 · function

```
void FDatasmithContentModule::StartupModule()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-193139"></a>

## FDatasmithContentModule::ShutdownModule

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithContentModule.cpp, строка 25 · function

```
void FDatasmithContentModule::ShutdownModule()
```

AST · строки 25–32

```
27 Если (!TempDir.IsEmpty() && FPaths::DirectoryExists(TempDir))
30   Вызывает IFileManager::Get().DeleteDirectory(*TempDir, false, true)
```

<a id="sym-193140"></a>

## FDatasmithContentModule::GetTempDir

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithContentModule.cpp, строка 34 · function

```
const FString & FDatasmithContentModule::GetTempDir() const
```

Границы Ctags · строки 34–45

```
38 Если (TempDir.IsEmpty())
41   Записывает в const_cast<FDatasmithContentModule*>(this)->TempDir значение FPaths::Combine(FPaths::ProjectIntermediateDir(), TEXT("DatasmithContentTemp"))
42   Вызывает IFileManager::Get().MakeDirectory(*TempDir)
44 Возвращает TempDir
```

<a id="sym-193141"></a>

## IMPLEMENT_MODULE

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithContentModule.cpp, строка 51 · prototype

```
IMPLEMENT_MODULE(FDatasmithContentModule,DatasmithContent)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-193142"></a>

## FDatasmithCustomActionManager::FDatasmithCustomActionManager

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithCustomAction.cpp, строка 19 · function

```
FDatasmithCustomActionManager::FDatasmithCustomActionManager()
```

AST · строки 19–29

```
21 Цикл — for (TObjectIterator<UClass> It; It; ++It)
23   Если (!It->HasAnyClassFlags(CLASS_Abstract) && It->IsChildOf(UDatasmithCustomActionBase::StaticClass()))
25     Объявляет — UDatasmithCustomActionBase* ActionCDO = It->GetDefaultObject<UDatasmithCustomActionBase>();
26     Вызывает RegisteredActions.Emplace(ActionCDO)
```

<a id="sym-193143"></a>

## FDatasmithCustomActionManager::GetApplicableActions

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithCustomAction.cpp, строка 31 · function

```
TArray<UDatasmithCustomActionBase * > FDatasmithCustomActionManager::GetApplicableActions(const TArray<FAssetData> & SelectedAssets)
```

AST · строки 31–44

```
33 Объявляет — TArray<UDatasmithCustomActionBase*> ApplicableActions;
35 Перебор — for (const TStrongObjectPtr<UDatasmithCustomActionBase>& Action : RegisteredActions)
37   Если (Action.IsValid() && Action->CanApplyOnAssets(SelectedAssets))
39     Вызывает ApplicableActions.Add(Action.Get())
43 Возвращает ApplicableActions
```

<a id="sym-193144"></a>

## FDatasmithCustomActionManager::GetApplicableActions

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithCustomAction.cpp, строка 46 · function

```
TArray<UDatasmithCustomActionBase * > FDatasmithCustomActionManager::GetApplicableActions(const TArray<AActor * > & SelectedActors)
```

AST · строки 46–59

```
48 Объявляет — TArray<UDatasmithCustomActionBase*> ApplicableActions;
50 Перебор — for (const TStrongObjectPtr<UDatasmithCustomActionBase>& Action : RegisteredActions)
52   Если (Action.IsValid() && Action->CanApplyOnActors(SelectedActors))
54     Вызывает ApplicableActions.Add(Action.Get())
58 Возвращает ApplicableActions
```

<a id="sym-193145"></a>

## FDatasmithReimportOptions::FDatasmithReimportOptions

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithImportOptions.cpp, строка 14 · function

```
FDatasmithReimportOptions::FDatasmithReimportOptions()
```

AST · строки 14–18

```
15 Инициализирует — : bUpdateActors(true) , bRespawnDeletedActors(false)
17 Пустое тело функции.
```

<a id="sym-193146"></a>

## FDatasmithImportBaseOptions::FDatasmithImportBaseOptions

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithImportOptions.cpp, строка 20 · function

```
FDatasmithImportBaseOptions::FDatasmithImportBaseOptions()
```

AST · строки 20–28

```
21 Инициализирует — : SceneHandling(EDatasmithImportScene::CurrentLevel) , bIncludeGeometry(true) , bIncludeMaterial(true) , bIncludeLight(true) , bIncludeCamera(true) , bIncludeAnimation(true)
27 Пустое тело функции.
```

<a id="sym-193147"></a>

## UDatasmithImportOptions::UDatasmithImportOptions

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithImportOptions.cpp, строка 30 · function

```
UDatasmithImportOptions::UDatasmithImportOptions(const FObjectInitializer & ObjectInitializer)
```

AST · строки 30–42

```
31 Инициализирует — : Super(ObjectInitializer) , SearchPackagePolicy(EDatasmithImportSearchPackagePolicy::Current) , MaterialConflictPolicy(EDatasmithImportAssetConflictPolicy::Replace) , TextureConflictPolicy(EDatasmithImportAssetConflictPolicy::Replace) , StaticMeshActorImportPolicy(EDatasmithImportActorPolicy::Update) , LightImportPolicy(EDatasmithImportActorPolicy::Update) , CameraImportPolicy(EDatasmithImportActorPolicy::Update) , OtherActorImportPolicy(EDatasmithImportActorPolicy::Update) , MaterialQuality(EDatasmithImportMaterialQuality::UseNoFresnelCurves) , bUseSameOptions(false)
41 Пустое тело функции.
```

<a id="sym-193148"></a>

## UDatasmithImportOptions::UpdateNotDisplayedConfig

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithImportOptions.cpp, строка 44 · function

```
void UDatasmithImportOptions::UpdateNotDisplayedConfig(bool bIsAReimport)
```

AST · строки 44–110

```
46 Объявляет — EDatasmithImportActorPolicy DefaultImportActorPolicy = EDatasmithImportActorPolicy::Update;
48 Если ( bIsAReimport )
50   Если ( !ReimportOptions.bUpdateActors )
52     Записывает в BaseOptions.SceneHandling значение EDatasmithImportScene::AssetsOnly
54   Иначе
56     Записывает в BaseOptions.SceneHandling значение EDatasmithImportScene::CurrentLevel
58     Если ( ReimportOptions.bRespawnDeletedActors )
60       Записывает в DefaultImportActorPolicy значение EDatasmithImportActorPolicy::Full
66 Если (BaseOptions.bIncludeGeometry == true)
68   Записывает в StaticMeshActorImportPolicy значение DefaultImportActorPolicy
70 Иначе
72   Записывает в StaticMeshActorImportPolicy значение EDatasmithImportActorPolicy::Ignore
75 Если (BaseOptions.bIncludeMaterial == true)
77   Записывает в MaterialConflictPolicy значение EDatasmithImportAssetConflictPolicy::Replace
78   Записывает в TextureConflictPolicy значение EDatasmithImportAssetConflictPolicy::Replace
80 Иначе
82   Записывает в MaterialConflictPolicy значение EDatasmithImportAssetConflictPolicy::Ignore
83   Записывает в TextureConflictPolicy значение EDatasmithImportAssetConflictPolicy::Ignore
86 Если (BaseOptions.bIncludeLight == true)
88   Записывает в LightImportPolicy значение DefaultImportActorPolicy
90 Иначе
92   Записывает в LightImportPolicy значение EDatasmithImportActorPolicy::Ignore
95 Если (BaseOptions.bIncludeCamera == true)
97   Записывает в CameraImportPolicy значение DefaultImportActorPolicy
99 Иначе
101   Записывает в CameraImportPolicy значение EDatasmithImportActorPolicy::Ignore
104 Записывает в OtherActorImportPolicy значение DefaultImportActorPolicy
106 Записывает в MaterialQuality значение EDatasmithImportMaterialQuality::UseRealFresnelCurves
109 Записывает в SearchPackagePolicy значение EDatasmithImportSearchPackagePolicy::Current
```

<a id="sym-193149"></a>

## UDatasmithImportOptions::CanEditChange

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithImportOptions.cpp, строка 113 · function

```
bool UDatasmithImportOptions::CanEditChange(const FProperty * InProperty) const
```

AST · строки 113–126

```
115 Если (!Super::CanEditChange(InProperty))
117   Возвращает false
120 Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(FDatasmithImportBaseOptions, bIncludeAnimation))
122   Возвращает BaseOptions.CanIncludeAnimation()
125 Возвращает true
```

<a id="sym-193150"></a>

## FDatasmithStaticMeshImportOptions::FDatasmithStaticMeshImportOptions

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithImportOptions.cpp, строка 129 · function

```
FDatasmithStaticMeshImportOptions::FDatasmithStaticMeshImportOptions()
```

AST · строки 129–135

```
130 Инициализирует — : MinLightmapResolution( EDatasmithImportLightmapMin::LIGHTMAP_64 ) , MaxLightmapResolution( EDatasmithImportLightmapMax::LIGHTMAP_512 ) , bGenerateLightmapUVs( true ) , bRemoveDegenerates( true )
134 Пустое тело функции.
```

<a id="sym-193151"></a>

## FDatasmithStaticMeshImportOptions::ConvertLightmapEnumToValue

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithImportOptions.cpp, строка 137 · function

```
int32 FDatasmithStaticMeshImportOptions::ConvertLightmapEnumToValue(EDatasmithImportLightmapMin EnumValue)
```

AST · строки 137–167

```
139 Объявляет — int32 MinLightmapSize = 0;
141 Выбор ветви — switch ( EnumValue )
143   Ветка EDatasmithImportLightmapMin::LIGHTMAP_16
144     Записывает в MinLightmapSize значение 16
145     Выходит из ближайшего цикла или switch — break;
146   Ветка EDatasmithImportLightmapMin::LIGHTMAP_32
147     Записывает в MinLightmapSize значение 32
148     Выходит из ближайшего цикла или switch — break;
149   Ветка EDatasmithImportLightmapMin::LIGHTMAP_64
150     Записывает в MinLightmapSize значение 64
151     Выходит из ближайшего цикла или switch — break;
152   Ветка EDatasmithImportLightmapMin::LIGHTMAP_128
153     Записывает в MinLightmapSize значение 128
154     Выходит из ближайшего цикла или switch — break;
155   Ветка EDatasmithImportLightmapMin::LIGHTMAP_256
156     Записывает в MinLightmapSize значение 256
157     Выходит из ближайшего цикла или switch — break;
158   Ветка EDatasmithImportLightmapMin::LIGHTMAP_512
159     Записывает в MinLightmapSize значение 512
160     Выходит из ближайшего цикла или switch — break;
161   Ветка default
162     Записывает в MinLightmapSize значение 32
163     Выходит из ближайшего цикла или switch — break;
166 Возвращает MinLightmapSize
```

<a id="sym-193152"></a>

## FDatasmithStaticMeshImportOptions::ConvertLightmapEnumToValue

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithImportOptions.cpp, строка 169 · function

```
int32 FDatasmithStaticMeshImportOptions::ConvertLightmapEnumToValue(EDatasmithImportLightmapMax EnumValue)
```

AST · строки 169–202

```
171 Объявляет — int32 MaxLightmapSize = 0;
173 Выбор ветви — switch ( EnumValue )
175   Ветка EDatasmithImportLightmapMax::LIGHTMAP_64
176     Записывает в MaxLightmapSize значение 64
177     Выходит из ближайшего цикла или switch — break;
178   Ветка EDatasmithImportLightmapMax::LIGHTMAP_128
179     Записывает в MaxLightmapSize значение 128
180     Выходит из ближайшего цикла или switch — break;
181   Ветка EDatasmithImportLightmapMax::LIGHTMAP_256
182     Записывает в MaxLightmapSize значение 256
183     Выходит из ближайшего цикла или switch — break;
184   Ветка EDatasmithImportLightmapMax::LIGHTMAP_512
185     Записывает в MaxLightmapSize значение 512
186     Выходит из ближайшего цикла или switch — break;
187   Ветка EDatasmithImportLightmapMax::LIGHTMAP_1024
188     Записывает в MaxLightmapSize значение 1024
189     Выходит из ближайшего цикла или switch — break;
190   Ветка EDatasmithImportLightmapMax::LIGHTMAP_2048
191     Записывает в MaxLightmapSize значение 2048
192     Выходит из ближайшего цикла или switch — break;
193   Ветка EDatasmithImportLightmapMax::LIGHTMAP_4096
194     Записывает в MaxLightmapSize значение 4096
195     Выходит из ближайшего цикла или switch — break;
196   Ветка default
197     Записывает в MaxLightmapSize значение 512
198     Выходит из ближайшего цикла или switch — break;
201 Возвращает MaxLightmapSize
```

<a id="sym-193153"></a>

## UDatasmithOptionsBase::Serialize

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithImportOptions.cpp, строка 204 · function

```
void UDatasmithOptionsBase::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 204–208

```
206 Вызывает FGuardValue_Bitfield(Record.GetUnderlyingArchive().ArNoDelta, true)
207 Вызывает Super::Serialize(Record)
```

<a id="sym-193154"></a>

## ADatasmithImportedSequencesActor::ADatasmithImportedSequencesActor

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithImportedSequencesActor.cpp, строка 9 · function

```
ADatasmithImportedSequencesActor::ADatasmithImportedSequencesActor(const FObjectInitializer & Init)
```

AST · строки 9–14

```
10 Инициализирует — : Super(Init)
12 Объявляет — USceneComponent* SceneComponent = CreateDefaultSubobject<USceneComponent>(TEXT("SceneComp"));
13 Записывает в RootComponent значение SceneComponent
```

<a id="sym-193155"></a>

## ADatasmithImportedSequencesActor::PlayLevelSequence

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithImportedSequencesActor.cpp, строка 16 · function

```
void ADatasmithImportedSequencesActor::PlayLevelSequence(ULevelSequence * SequenceToPlay)
```

AST · строки 16–22

```
18 Если (SequenceToPlay)
20   Вызывает UE_LOGF(LogTemp, Log, "Play %ls", *SequenceToPlay->GetName())
```

<a id="sym-193156"></a>

## UDatasmithScene::UDatasmithScene

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithScene.cpp, строка 27 · function

```
UDatasmithScene::UDatasmithScene()
```

AST · строки 27–32

```
29 Ветка препроцессора — #if WITH_EDITOR
30   Записывает в bPreWorldRenameCallbackRegistered значение false
```

<a id="sym-193157"></a>

## UDatasmithScene::~UDatasmithScene

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithScene.cpp, строка 35 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UDatasmithScene::~UDatasmithScene()
```

AST · строки 35–43

```
37 Ветка препроцессора — #if WITH_EDITOR
38   Если (bPreWorldRenameCallbackRegistered)
40     Вызывает FWorldDelegates::OnPreWorldRename.RemoveAll(this)
```

<a id="sym-193158"></a>

## UDatasmithScene::GetAssetRegistryTags

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithScene.cpp, строка 46 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UDatasmithScene::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

AST · строки 46–51

```
48 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
49 Вызывает Super::GetAssetRegistryTags(OutTags)
50 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-193159"></a>

## UDatasmithScene::GetAssetRegistryTags

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithScene.cpp, строка 53 · function

```
void UDatasmithScene::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 53–64

```
55 Вызывает Super::GetAssetRegistryTags(Context)
56 Ветка препроцессора — #if WITH_EDITORONLY_DATA
57   Если (AssetImportData)
59     Вызывает Context.AddTag(FAssetRegistryTag(SourceFileTagName(), AssetImportData->GetSourceData().ToJson(), FAssetRegistryTag::TT_Hidden))
61     Вызывает AssetImportData->DatasmithImportInfo.GetAssetRegistryTags(Context)
```

<a id="sym-193160"></a>

## UDatasmithScene::RegisterPreWorldRenameCallback

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithScene.cpp, строка 66 · function

```
void UDatasmithScene::RegisterPreWorldRenameCallback()
```

AST · строки 66–75

```
68 Ветка препроцессора — #if WITH_EDITOR
69   Если (!bPreWorldRenameCallbackRegistered)
71     Записывает в bPreWorldRenameCallbackRegistered значение true
72     Вызывает FWorldDelegates::OnPreWorldRename.AddUObject(this, &UDatasmithScene::OnPreWorldRename)
```

<a id="sym-193161"></a>

## UDatasmithScene::OnPreWorldRename

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithScene.cpp, строка 78 · function

```
void UDatasmithScene::OnPreWorldRename(UWorld * World,const TCHAR * InName,UObject * NewOuter,ERenameFlags Flags,bool & bShouldFailRename)
```

AST · строки 78–95

```
80 Объявляет — FString WorldPath = World->GetOutermost()->GetPathName();
84 Если (WorldPath.StartsWith(TEXT("/Temp/Untitled")))
86   Перебор — for (const TPair< FName, TSoftObjectPtr< ULevelSequence > >& NameLevelSequencePair : LevelSequences)
88     Объявляет — const TSoftObjectPtr< ULevelSequence >& LevelSequence = NameLevelSequencePair.Value;
89     Если (LevelSequence.IsValid())
91       Вызывает LevelSequence->MarkPackageDirty()
```

<a id="sym-193162"></a>

## UDatasmithScene::Serialize

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithScene.cpp, строка 98 · function

```
void UDatasmithScene::Serialize(FArchive & Archive)
```

AST · строки 98–133

```
100 Ветка препроцессора — #if WITH_EDITORONLY_DATA
101   Если ( Archive.IsSaving() && !IsTemplate() )
103     Записывает в BulkDataVersion значение DATASMITHSCENEBULKDATA_VER_CURRENT
107 Вызывает Super::Serialize( Archive )
109 Вызывает Archive.UsingCustomVersion(FEnterpriseObjectVersion::GUID)
112 Объявляет — bool bIsEditorDataIncluded = true;
113 Если (Archive.CustomVer(FEnterpriseObjectVersion::GUID) >= FEnterpriseObjectVersion::FixSerializationOfBulkAndExtraData)
115   Объявляет — FStripDataFlags StripFlags( Archive );
116   Записывает в bIsEditorDataIncluded значение !StripFlags.IsEditorDataStripped()
119 Ветка препроцессора — #if WITH_EDITORONLY_DATA
120   Если ( bIsEditorDataIncluded && BulkDataVersion >= DATASMITHSCENEBULKDATA_VER_INITIAL )
122     Вызывает DatasmithSceneBulkData.Serialize( Archive, this )
125   Если (Archive.IsLoading() && Archive.CustomVer(FEnterpriseObjectVersion::GUID) < FEnterpriseObjectVersion::HasUDataprepRecipe)
127     Вызывает check(AssetImportData)
128     Вызывает check(AssetImportData->StaticClass()->IsChildOf(UDatasmithSceneImportData::StaticClass()))
130     Объявляет — UDatasmithSceneImportData* SceneImportData = Cast<UDatasmithSceneImportData>(AssetImportData);
```

<a id="sym-193163"></a>

## UDatasmithScene::AddAssetUserData

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithScene.cpp, строка 135 · function

```
void UDatasmithScene::AddAssetUserData(UAssetUserData * InUserData)
```

AST · строки 135–148

```
137 Ветка препроцессора — #if WITH_EDITORONLY_DATA
138   Если ( InUserData != NULL )
140     Объявляет — UAssetUserData* ExistingData = GetAssetUserDataOfClass( InUserData->GetClass() );
141     Если ( ExistingData != NULL )
143       Вызывает AssetUserData.Remove( ExistingData )
145     Вызывает AssetUserData.Add( InUserData )
```

<a id="sym-193164"></a>

## UDatasmithScene::GetAssetUserDataOfClass

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithScene.cpp, строка 150 · function

```
UAssetUserData * UDatasmithScene::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 150–164

```
152 Ветка препроцессора — #if WITH_EDITORONLY_DATA
153   Цикл — for ( int32 DataIdx = 0; DataIdx < AssetUserData.Num(); DataIdx++ )
155     Объявляет — UAssetUserData* Datum = AssetUserData[DataIdx];
156     Если ( Datum != NULL && Datum->IsA( InUserDataClass ) )
158       Возвращает Datum
162 Возвращает NULL
```

<a id="sym-193165"></a>

## UDatasmithScene::RemoveUserDataOfClass

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithScene.cpp, строка 166 · function

```
void UDatasmithScene::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 166–179

```
168 Ветка препроцессора — #if WITH_EDITORONLY_DATA
169   Цикл — for ( int32 DataIdx = 0; DataIdx < AssetUserData.Num(); DataIdx++ )
171     Объявляет — UAssetUserData* Datum = AssetUserData[DataIdx];
172     Если ( Datum != NULL && Datum->IsA(InUserDataClass ) )
174       Вызывает AssetUserData.RemoveAt( DataIdx )
175       Завершает вызов без значения
```

<a id="sym-193166"></a>

## UDatasmithScene::GetAssetUserDataArray

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithScene.cpp, строка 181 · function

```
const TArray<UAssetUserData * > * UDatasmithScene::GetAssetUserDataArray() const
```

AST · строки 181–188

```
183 Ветка препроцессора — #if WITH_EDITORONLY_DATA
184   Возвращает &ToRawPtrTArrayUnsafe(AssetUserData)
185   Ветка препроцессора — #else
186     Возвращает NULL
```

<a id="sym-193167"></a>

## ADatasmithSceneActor::ADatasmithSceneActor

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithSceneActor.cpp, строка 16 · function

```
ADatasmithSceneActor::ADatasmithSceneActor()
```

AST · строки 16–31

```
18 Ветка препроцессора — #if WITH_EDITOR
19   Если (!IsTemplate())
21     Если (HasAnyFlags(RF_NeedPostLoad) || GetOuter()->HasAnyFlags(RF_NeedPostLoad))
25     Иначе
27       Вызывает RegisterDelegates()
```

<a id="sym-193168"></a>

## ADatasmithSceneActor::BeginDestroy

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithSceneActor.cpp, строка 33 · function

```
void ADatasmithSceneActor::BeginDestroy()
```

AST · строки 33–43

```
35 Вызывает Super::BeginDestroy()
37 Ветка препроцессора — #if WITH_EDITOR
38   Если (!IsTemplate())
40     Вызывает UnregisterDelegates()
```

<a id="sym-193169"></a>

## ADatasmithSceneActor::RegisterDelegates

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithSceneActor.cpp, строка 47 · function

```
void ADatasmithSceneActor::RegisterDelegates()
```

AST · строки 47–62

```
49 Вызывает ensureMsgf(IsInGameThread(), TEXT("Potential race condition in ADatasmithSceneActor registering to delegates from non game-thread"))
51 Вызывает FEditorDelegates::MapChange.AddUObject(this, &ADatasmithSceneActor::OnMapChange)
53 Если (GEngine)
55   Записывает в OnActorDeletedDelegateHandle значение GEngine->OnLevelActorDeleted().AddUObject(this, &ADatasmithSceneActor::OnActorDeleted)
58 Если (GEditor)
60   Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetPostImport.AddUObject(this, &ADatasmithSceneActor::OnAssetPostImport)
```

<a id="sym-193170"></a>

## ADatasmithSceneActor::UnregisterDelegates

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithSceneActor.cpp, строка 64 · function

```
void ADatasmithSceneActor::UnregisterDelegates()
```

AST · строки 64–79

```
66 Вызывает ensureMsgf(IsInGameThread(), TEXT("Potential race condition in ADatasmithSceneActor unregistering to delegates from non game-thread"))
68 Вызывает FEditorDelegates::MapChange.RemoveAll(this)
70 Если (GEngine)
72   Вызывает GEngine->OnLevelActorDeleted().Remove(OnActorDeletedDelegateHandle)
75 Если (UImportSubsystem* ImportSubsystem = (GEditor ? GEditor->GetEditorSubsystem<UImportSubsystem>() : nullptr))
77   Вызывает ImportSubsystem->OnAssetPostImport.RemoveAll(this)
```

<a id="sym-193171"></a>

## ADatasmithSceneActor::PostLoad

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithSceneActor.cpp, строка 85 · function

```
void ADatasmithSceneActor::PostLoad()
```

AST · строки 85–95

```
87 Если (!IsTemplate())
89   Вызывает RegisterDelegates()
92 Вызывает EnsureDatasmithIdsForRelatedActors()
94 Вызывает Super::PostLoad()
```

<a id="sym-193172"></a>

## ADatasmithSceneActor::EnsureDatasmithIdsForRelatedActors

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithSceneActor.cpp, строка 98 · function

```
void ADatasmithSceneActor::EnsureDatasmithIdsForRelatedActors()
```

AST · строки 98–114

```
100 Перебор — for (TPair< FName, TSoftObjectPtr< AActor > >& ActorPair : RelatedActors)
102   Если (AActor* Actor = ActorPair.Value.Get())
104     Объявляет — FString DatasmithUniqueId = UDatasmithAssetUserData::GetDatasmithUserDataValueForKey(Actor, UDatasmithAssetUserData::UniqueIdMetaDataKey);
105     Если (DatasmithUniqueId.IsEmpty())
107       Если (!UDatasmithAssetUserData::SetDatasmithUserDataValueForKey(Actor, UDatasmithAssetUserData::UniqueIdMetaDataKey, ActorPair.Key.ToString()))
109         Вызывает UE_LOGF(LogDatasmithContent, Warning, "Actor %ls is referenced by datasmith scene but doesn't have a datasmith uniqueId.", *Actor->GetName())
```

<a id="sym-193173"></a>

## ADatasmithSceneActor::OnMapChange

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithSceneActor.cpp, строка 116 · function

```
void ADatasmithSceneActor::OnMapChange(uint32 MapEventFlags)
```

AST · строки 116–123

```
119 Если (MapEventFlags == MapChangeEventFlags::NewMap)
121   Вызывает EnsureDatasmithIdsForRelatedActors()
```

<a id="sym-193174"></a>

## ADatasmithSceneActor::OnActorDeleted

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithSceneActor.cpp, строка 126 · function

```
void ADatasmithSceneActor::OnActorDeleted(AActor * ActorDeleted)
```

AST · строки 126–144

```
128 Объявляет — FString DatasmithUniqueId = UDatasmithAssetUserData::GetDatasmithUserDataValueForKey(ActorDeleted, UDatasmithAssetUserData::UniqueIdMetaDataKey);
129 Если (!DatasmithUniqueId.IsEmpty())
131   Объявляет — TSoftObjectPtr< AActor >* RelatedActorPtr = RelatedActors.Find(FName(*DatasmithUniqueId));
132   Если (RelatedActorPtr)
134     Объявляет — AActor* RelatedActor = RelatedActorPtr->Get();
135     Если (RelatedActor == ActorDeleted)
138       Вызывает Modify()
140       Вызывает RelatedActorPtr->Reset()
```

<a id="sym-193175"></a>

## ADatasmithSceneActor::OnAssetPostImport

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/DatasmithSceneActor.cpp, строка 147 · function

```
void ADatasmithSceneActor::OnAssetPostImport(UFactory * InFactory,UObject * ActorAdded)
```

AST · строки 147–170

```
149 Цикл — for (TObjectIterator<AActor> It; It; ++It)
151   Объявляет — AActor* Actor = *It;
153   Объявляет — FString DatasmithUniqueId = UDatasmithAssetUserData::GetDatasmithUserDataValueForKey(Actor, UDatasmithAssetUserData::UniqueIdMetaDataKey);
154   Если (!DatasmithUniqueId.IsEmpty())
156     Объявляет — TSoftObjectPtr< AActor >* RelatedActorPtr = RelatedActors.Find(FName(*DatasmithUniqueId));
157     Если (RelatedActorPtr)
159       Объявляет — AActor* RelatedActor = RelatedActorPtr->Get();
160       Если (RelatedActor == nullptr)
163         Вызывает Modify()
165         Записывает в *RelatedActorPtr значение Actor
```

<a id="sym-193176"></a>

## UDatasmithActorTemplate::UpdateObject

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithActorTemplate.cpp, строка 11 · function

```
UObject * UDatasmithActorTemplate::UpdateObject(UObject * Destination,bool bForce)
```

AST · строки 11–36

```
13 Объявляет — const USceneComponent* SceneComponent = Cast<USceneComponent>(Destination);
14 Объявляет — AActor* ImportedActor = SceneComponent ? SceneComponent->GetOwner() : Cast<AActor>(Destination);
15 Если (!ImportedActor)
17   Возвращает nullptr
20 Ветка препроцессора — #if WITH_EDITORONLY_DATA
21   Объявляет — UDatasmithActorTemplate* PreviousTemplate = !bForce ? FDatasmithObjectTemplateUtils::GetObjectTemplate<UDatasmithActorTemplate>(ImportedActor) : nullptr;
23   Если (!PreviousTemplate)
25     Записывает в ImportedActor->Layers значение Layers.Array()
26     Записывает в ImportedActor->Tags значение Tags.Array()
28   Иначе
30     Записывает в ImportedActor->Layers значение FDatasmithObjectTemplateUtils::ThreeWaySetMerge(PreviousTemplate->Layers, TSet<FName>(ImportedActor->Layers), Layers).Array()
31     Записывает в ImportedActor->Tags значение FDatasmithObjectTemplateUtils::ThreeWaySetMerge(PreviousTemplate->Tags, TSet<FName>(ImportedActor->Tags), Tags).Array()
35 Возвращает ImportedActor
```

<a id="sym-193177"></a>

## UDatasmithActorTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithActorTemplate.cpp, строка 38 · function

```
void UDatasmithActorTemplate::Load(const UObject * Source)
```

AST · строки 38–51

```
40 Ветка препроцессора — #if WITH_EDITORONLY_DATA
41   Объявляет — const USceneComponent* SceneComponent = Cast<USceneComponent>(Source);
42   Объявляет — const AActor* SourceActor = SceneComponent ? SceneComponent->GetOwner() : Cast<AActor>(Source);
43   Если (!SourceActor)
45     Завершает вызов без значения
48   Записывает в Layers значение TSet<FName>(SourceActor->Layers)
49   Записывает в Tags значение TSet<FName>(SourceActor->Tags)
```

<a id="sym-193178"></a>

## UDatasmithActorTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithActorTemplate.cpp, строка 53 · function

```
bool UDatasmithActorTemplate::Equals(const UDatasmithObjectTemplate * Other) const
```

AST · строки 53–60

```
55 Объявляет — const UDatasmithActorTemplate* TypedOther = Cast< UDatasmithActorTemplate >( Other );
57 Возвращает TypedOther != nullptr && FDatasmithObjectTemplateUtils::SetsEquals(TypedOther->Layers, Layers) && FDatasmithObjectTemplateUtils::SetsEquals(TypedOther->Tags, Tags)
```

<a id="sym-193179"></a>

## UDatasmithAreaLightActorTemplate::UDatasmithAreaLightActorTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithAreaLightActorTemplate.cpp, строка 9 · function

```
UDatasmithAreaLightActorTemplate::UDatasmithAreaLightActorTemplate()
```

AST · строки 9–13

```
10 Инициализирует — : UDatasmithObjectTemplate(true)
12 Вызывает UDatasmithAreaLightActorTemplate::Load( ADatasmithAreaLightActor::StaticClass()->GetDefaultObject() )
```

<a id="sym-193180"></a>

## UDatasmithAreaLightActorTemplate::UpdateObject

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithAreaLightActorTemplate.cpp, строка 15 · function

```
UObject * UDatasmithAreaLightActorTemplate::UpdateObject(UObject * Destination,bool bForce)
```

AST · строки 15–45

```
17 Объявляет — const USceneComponent* SceneComponent = Cast< USceneComponent >( Destination );
18 Объявляет — ADatasmithAreaLightActor* AreaLightActor = Cast< ADatasmithAreaLightActor >( SceneComponent ? SceneComponent->GetOwner() : Destination );
20 Если ( !AreaLightActor )
22   Возвращает nullptr
25 Ветка препроцессора — #if WITH_EDITORONLY_DATA
26   Объявляет — UDatasmithAreaLightActorTemplate* PreviousTemplate = !bForce ? FDatasmithObjectTemplateUtils::GetObjectTemplate< UDatasmithAreaLightActorTemplate >( Destination ) : nullptr;
28   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( LightType, AreaLightActor, PreviousTemplate )
29   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( LightShape, AreaLightActor, PreviousTemplate )
30   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( Dimensions, AreaLightActor, PreviousTemplate )
31   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( Color, AreaLightActor, PreviousTemplate )
32   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( Intensity, AreaLightActor, PreviousTemplate )
33   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( IntensityUnits, AreaLightActor, PreviousTemplate )
34   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( Temperature, AreaLightActor, PreviousTemplate )
35   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSETSOFTOBJECTPTR( IESTexture, AreaLightActor, PreviousTemplate )
36   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( bUseIESBrightness, AreaLightActor, PreviousTemplate )
37   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( IESBrightnessScale, AreaLightActor, PreviousTemplate )
38   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( Rotation, AreaLightActor, PreviousTemplate )
39   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( SourceRadius, AreaLightActor, PreviousTemplate )
40   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( SourceLength, AreaLightActor, PreviousTemplate )
41   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( AttenuationRadius, AreaLightActor, PreviousTemplate )
44 Возвращает AreaLightActor->GetRootComponent()
```

<a id="sym-193181"></a>

## UDatasmithAreaLightActorTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithAreaLightActorTemplate.cpp, строка 47 · function

```
void UDatasmithAreaLightActorTemplate::Load(const UObject * Source)
```

AST · строки 47–86

```
49 Ветка препроцессора — #if WITH_EDITORONLY_DATA
50   Объявляет — const ADatasmithAreaLightActor* AreaLightActor = Cast< ADatasmithAreaLightActor >( Source );
52   Если ( !AreaLightActor )
54     Объявляет — const UActorComponent* ActorComponent = Cast< UActorComponent >( Source );
56     Если ( !ActorComponent )
58       Завершает вызов без значения
60     Иначе
62       Записывает в AreaLightActor значение Cast< ADatasmithAreaLightActor >( ActorComponent->GetOwner() )
64       Если ( !AreaLightActor )
66         Завершает вызов без значения
71   Записывает в LightType значение AreaLightActor->LightType
72   Записывает в LightShape значение AreaLightActor->LightShape
73   Записывает в Dimensions значение AreaLightActor->Dimensions
74   Записывает в Color значение AreaLightActor->Color
75   Записывает в Intensity значение AreaLightActor->Intensity
76   Записывает в IntensityUnits значение AreaLightActor->IntensityUnits
77   Записывает в Temperature значение AreaLightActor->Temperature
78   Записывает в IESTexture значение AreaLightActor->IESTexture
79   Записывает в bUseIESBrightness значение AreaLightActor->bUseIESBrightness
80   Записывает в IESBrightnessScale значение AreaLightActor->IESBrightnessScale
81   Записывает в Rotation значение AreaLightActor->Rotation
82   Записывает в SourceRadius значение AreaLightActor->SourceRadius
83   Записывает в SourceLength значение AreaLightActor->SourceLength
84   Записывает в AttenuationRadius значение AreaLightActor->AttenuationRadius
```

<a id="sym-193182"></a>

## UDatasmithAreaLightActorTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithAreaLightActorTemplate.cpp, строка 88 · function

```
bool UDatasmithAreaLightActorTemplate::Equals(const UDatasmithObjectTemplate * Other) const
```

AST · строки 88–113

```
90 Объявляет — const UDatasmithAreaLightActorTemplate* TypedOther = Cast< UDatasmithAreaLightActorTemplate >( Other );
92 Если ( !TypedOther )
94   Возвращает false
97 Объявляет — bool bEquals = ( LightType == TypedOther->LightType );
98 Записывает в bEquals значение bEquals && ( LightShape == TypedOther->LightShape )
99 Записывает в bEquals значение bEquals && Dimensions.Equals( TypedOther->Dimensions )
100 Записывает в bEquals значение bEquals && Color.Equals( TypedOther->Color )
101 Записывает в bEquals значение bEquals && FMath::IsNearlyEqual( Intensity, TypedOther->Intensity )
102 Записывает в bEquals значение bEquals && ( IntensityUnits == TypedOther->IntensityUnits )
103 Записывает в bEquals значение bEquals && FMath::IsNearlyEqual( Temperature, TypedOther->Temperature )
104 Записывает в bEquals значение bEquals && ( IESTexture == TypedOther->IESTexture )
105 Записывает в bEquals значение bEquals && ( bUseIESBrightness == TypedOther->bUseIESBrightness )
106 Записывает в bEquals значение bEquals && FMath::IsNearlyEqual( IESBrightnessScale, TypedOther->IESBrightnessScale )
107 Записывает в bEquals значение bEquals && Rotation.Equals( TypedOther->Rotation )
108 Записывает в bEquals значение bEquals && FMath::IsNearlyEqual( SourceRadius, TypedOther->SourceRadius )
109 Записывает в bEquals значение bEquals && FMath::IsNearlyEqual( SourceLength, TypedOther->SourceLength )
110 Записывает в bEquals значение bEquals && FMath::IsNearlyEqual( AttenuationRadius, TypedOther->AttenuationRadius )
112 Возвращает bEquals
```

<a id="sym-193183"></a>

## FDatasmithCameraLookatTrackingSettingsTemplate::FDatasmithCameraLookatTrackingSettingsTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithCineCameraActorTemplate.cpp, строка 9 · function

```
FDatasmithCameraLookatTrackingSettingsTemplate::FDatasmithCameraLookatTrackingSettingsTemplate()
```

AST · строки 9–13

```
10 Инициализирует — : bEnableLookAtTracking( 0 ) , bAllowRoll( 0 )
12 Пустое тело функции.
```

<a id="sym-193184"></a>

## FDatasmithCameraLookatTrackingSettingsTemplate::Apply

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithCineCameraActorTemplate.cpp, строка 15 · function

```
void FDatasmithCameraLookatTrackingSettingsTemplate::Apply(FCameraLookatTrackingSettings * Destination,FDatasmithCameraLookatTrackingSettingsTemplate * PreviousTemplate)
```

AST · строки 15–20

```
17 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( bEnableLookAtTracking, Destination, PreviousTemplate )
18 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( bAllowRoll, Destination, PreviousTemplate )
19 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSETSOFTOBJECTPTR( ActorToTrack, Destination, PreviousTemplate )
```

<a id="sym-193185"></a>

## FDatasmithCameraLookatTrackingSettingsTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithCineCameraActorTemplate.cpp, строка 22 · function

```
void FDatasmithCameraLookatTrackingSettingsTemplate::Load(const FCameraLookatTrackingSettings & Source)
```

AST · строки 22–27

```
24 Записывает в bEnableLookAtTracking значение Source.bEnableLookAtTracking
25 Записывает в bAllowRoll значение Source.bAllowRoll
26 Записывает в ActorToTrack значение Source.ActorToTrack
```

<a id="sym-193186"></a>

## FDatasmithCameraLookatTrackingSettingsTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithCineCameraActorTemplate.cpp, строка 29 · function

```
bool FDatasmithCameraLookatTrackingSettingsTemplate::Equals(const FDatasmithCameraLookatTrackingSettingsTemplate & Other) const
```

AST · строки 29–36

```
31 Объявляет — bool bEquals = ( bEnableLookAtTracking == Other.bEnableLookAtTracking );
32 Записывает в bEquals значение bEquals && ( bAllowRoll == Other.bAllowRoll )
33 Записывает в bEquals значение bEquals && ( ActorToTrack == Other.ActorToTrack )
35 Возвращает bEquals
```

<a id="sym-193187"></a>

## UDatasmithCineCameraActorTemplate::UpdateObject

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithCineCameraActorTemplate.cpp, строка 38 · function

```
UObject * UDatasmithCineCameraActorTemplate::UpdateObject(UObject * Destination,bool bForce)
```

AST · строки 38–54

```
40 Объявляет — ACineCameraActor* CineCameraActor = UDatasmithActorTemplate::GetActor< ACineCameraActor >( Destination );
42 Если ( !CineCameraActor )
44   Возвращает nullptr
47 Ветка препроцессора — #if WITH_EDITORONLY_DATA
48   Объявляет — UDatasmithCineCameraActorTemplate* PreviousTemplate = !bForce ? FDatasmithObjectTemplateUtils::GetObjectTemplate< UDatasmithCineCameraActorTemplate >( Destination ) : nullptr;
50   Вызывает LookatTrackingSettings.Apply( &CineCameraActor->LookatTrackingSettings, PreviousTemplate ? &PreviousTemplate->LookatTrackingSettings : nullptr )
53 Возвращает CineCameraActor->GetRootComponent()
```

<a id="sym-193188"></a>

## UDatasmithCineCameraActorTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithCineCameraActorTemplate.cpp, строка 56 · function

```
void UDatasmithCineCameraActorTemplate::Load(const UObject * Source)
```

AST · строки 56–68

```
58 Ветка препроцессора — #if WITH_EDITORONLY_DATA
59   Объявляет — const ACineCameraActor* CineCameraActor = Cast< ACineCameraActor >( Source );
61   Если ( !CineCameraActor )
63     Завершает вызов без значения
66   Вызывает LookatTrackingSettings.Load( CineCameraActor->LookatTrackingSettings )
```

<a id="sym-193189"></a>

## UDatasmithCineCameraActorTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithCineCameraActorTemplate.cpp, строка 70 · function

```
bool UDatasmithCineCameraActorTemplate::Equals(const UDatasmithObjectTemplate * Other) const
```

AST · строки 70–82

```
72 Объявляет — const UDatasmithCineCameraActorTemplate* TypedOther = Cast< UDatasmithCineCameraActorTemplate >( Other );
74 Если ( !TypedOther )
76   Возвращает false
79 Объявляет — bool bEquals = LookatTrackingSettings.Equals( TypedOther->LookatTrackingSettings );
81 Возвращает bEquals
```

<a id="sym-193190"></a>

## FDatasmithCameraFilmbackSettingsTemplate::Apply

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithCineCameraComponentTemplate.cpp, строка 7 · function

```
void FDatasmithCameraFilmbackSettingsTemplate::Apply(FCameraFilmbackSettings * Destination,const FDatasmithCameraFilmbackSettingsTemplate * PreviousTemplate)
```

AST · строки 7–11

```
9 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( SensorWidth, Destination, PreviousTemplate )
10 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( SensorHeight, Destination, PreviousTemplate )
```

<a id="sym-193191"></a>

## FDatasmithCameraFilmbackSettingsTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithCineCameraComponentTemplate.cpp, строка 13 · function

```
void FDatasmithCameraFilmbackSettingsTemplate::Load(const FCameraFilmbackSettings & Source)
```

AST · строки 13–17

```
15 Записывает в SensorWidth значение Source.SensorWidth
16 Записывает в SensorHeight значение Source.SensorHeight
```

<a id="sym-193192"></a>

## FDatasmithCameraFilmbackSettingsTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithCineCameraComponentTemplate.cpp, строка 19 · function

```
bool FDatasmithCameraFilmbackSettingsTemplate::Equals(const FDatasmithCameraFilmbackSettingsTemplate & Other) const
```

AST · строки 19–25

```
21 Объявляет — bool bEquals = FMath::IsNearlyEqual( SensorWidth, Other.SensorWidth);
22 Записывает в bEquals значение bEquals && FMath::IsNearlyEqual( SensorHeight, Other.SensorHeight)
24 Возвращает bEquals
```

<a id="sym-193193"></a>

## FDatasmithPostProcessSettingsTemplate::FDatasmithPostProcessSettingsTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithCineCameraComponentTemplate.cpp, строка 27 · function

```
FDatasmithPostProcessSettingsTemplate::FDatasmithPostProcessSettingsTemplate()
```

AST · строки 27–30

```
29 Вызывает Load( FPostProcessSettings() )
```

<a id="sym-193194"></a>

## FDatasmithPostProcessSettingsTemplate::Apply

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithCineCameraComponentTemplate.cpp, строка 32 · function

```
void FDatasmithPostProcessSettingsTemplate::Apply(FPostProcessSettings * Destination,const FDatasmithPostProcessSettingsTemplate * PreviousTemplate)
```

AST · строки 32–54

```
34 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( bOverride_WhiteTemp, Destination, PreviousTemplate )
35 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( WhiteTemp, Destination, PreviousTemplate )
37 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( bOverride_VignetteIntensity, Destination, PreviousTemplate )
38 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( VignetteIntensity, Destination, PreviousTemplate )
40 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( bOverride_ColorSaturation, Destination, PreviousTemplate )
41 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( ColorSaturation, Destination, PreviousTemplate )
43 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( bOverride_AutoExposureMethod, Destination, PreviousTemplate )
44 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( AutoExposureMethod, Destination, PreviousTemplate )
46 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( bOverride_CameraISO, Destination, PreviousTemplate )
47 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( CameraISO, Destination, PreviousTemplate )
49 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( bOverride_CameraShutterSpeed, Destination, PreviousTemplate )
50 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( CameraShutterSpeed, Destination, PreviousTemplate )
52 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( bOverride_DepthOfFieldFstop, Destination, PreviousTemplate )
53 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( DepthOfFieldFstop, Destination, PreviousTemplate )
```

<a id="sym-193195"></a>

## FDatasmithPostProcessSettingsTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithCineCameraComponentTemplate.cpp, строка 56 · function

```
void FDatasmithPostProcessSettingsTemplate::Load(const FPostProcessSettings & Source)
```

AST · строки 56–78

```
58 Записывает в bOverride_WhiteTemp значение Source.bOverride_WhiteTemp
59 Записывает в WhiteTemp значение Source.WhiteTemp
61 Записывает в bOverride_VignetteIntensity значение Source.bOverride_VignetteIntensity
62 Записывает в VignetteIntensity значение Source.VignetteIntensity
64 Записывает в bOverride_ColorSaturation значение Source.bOverride_ColorSaturation
65 Записывает в ColorSaturation значение Source.ColorSaturation
67 Записывает в bOverride_AutoExposureMethod значение Source.bOverride_AutoExposureMethod
68 Записывает в AutoExposureMethod значение Source.AutoExposureMethod
70 Записывает в bOverride_CameraISO значение Source.bOverride_CameraISO
71 Записывает в CameraISO значение Source.CameraISO
73 Записывает в bOverride_CameraShutterSpeed значение Source.bOverride_CameraShutterSpeed
74 Записывает в CameraShutterSpeed значение Source.CameraShutterSpeed
76 Записывает в bOverride_DepthOfFieldFstop значение Source.bOverride_DepthOfFieldFstop
77 Записывает в DepthOfFieldFstop значение Source.DepthOfFieldFstop
```

<a id="sym-193196"></a>

## FDatasmithPostProcessSettingsTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithCineCameraComponentTemplate.cpp, строка 80 · function

```
bool FDatasmithPostProcessSettingsTemplate::Equals(const FDatasmithPostProcessSettingsTemplate & Other) const
```

AST · строки 80–104

```
82 Объявляет — bool bEquals = bOverride_WhiteTemp == Other.bOverride_WhiteTemp;
83 Записывает в bEquals значение bEquals && FMath::IsNearlyEqual( WhiteTemp, Other.WhiteTemp )
85 Записывает в bEquals значение bEquals && bOverride_VignetteIntensity == Other.bOverride_VignetteIntensity
86 Записывает в bEquals значение bEquals && FMath::IsNearlyEqual( VignetteIntensity, Other.VignetteIntensity )
88 Записывает в bEquals значение bEquals && bOverride_ColorSaturation == Other.bOverride_ColorSaturation
89 Записывает в bEquals значение bEquals && ColorSaturation.Equals( Other.ColorSaturation )
91 Записывает в bEquals значение bEquals && bOverride_AutoExposureMethod == Other.bOverride_AutoExposureMethod
92 Записывает в bEquals значение bEquals && AutoExposureMethod == Other.AutoExposureMethod
94 Записывает в bEquals значение bEquals && bOverride_CameraISO == Other.bOverride_CameraISO
95 Записывает в bEquals значение bEquals && FMath::IsNearlyEqual( CameraISO, Other.CameraISO )
97 Записывает в bEquals значение bEquals && bOverride_CameraShutterSpeed == Other.bOverride_CameraShutterSpeed
98 Записывает в bEquals значение bEquals && FMath::IsNearlyEqual( CameraShutterSpeed, Other.CameraShutterSpeed )
100 Записывает в bEquals значение bEquals && bOverride_DepthOfFieldFstop == Other.bOverride_DepthOfFieldFstop
101 Записывает в bEquals значение bEquals && FMath::IsNearlyEqual( DepthOfFieldFstop, Other.DepthOfFieldFstop )
103 Возвращает bEquals
```

<a id="sym-193197"></a>

## FDatasmithCameraLensSettingsTemplate::Apply

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithCineCameraComponentTemplate.cpp, строка 106 · function

```
void FDatasmithCameraLensSettingsTemplate::Apply(FCameraLensSettings * Destination,const FDatasmithCameraLensSettingsTemplate * PreviousTemplate)
```

Передаёт управление DATASMITHOBJECTTEMPLATE_CONDITIONALSET с аргументами  MaxFStop, Destination, PreviousTemplate . Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( MaxFStop, Destination, PreviousTemplate )
```

<a id="sym-193198"></a>

## FDatasmithCameraLensSettingsTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithCineCameraComponentTemplate.cpp, строка 111 · function

```
void FDatasmithCameraLensSettingsTemplate::Load(const FCameraLensSettings & Source)
```

Выполняет присваивание MaxFStop из Source.MaxFStop. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–114

```
113 Записывает в MaxFStop значение Source.MaxFStop
```

<a id="sym-193199"></a>

## FDatasmithCameraLensSettingsTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithCineCameraComponentTemplate.cpp, строка 116 · function

```
bool FDatasmithCameraLensSettingsTemplate::Equals(const FDatasmithCameraLensSettingsTemplate & Other) const
```

AST · строки 116–121

```
118 Объявляет — bool bEquals = FMath::IsNearlyEqual( MaxFStop, Other.MaxFStop);
120 Возвращает bEquals
```

<a id="sym-193200"></a>

## FDatasmithCameraFocusSettingsTemplate::Apply

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithCineCameraComponentTemplate.cpp, строка 123 · function

```
void FDatasmithCameraFocusSettingsTemplate::Apply(FCameraFocusSettings * Destination,const FDatasmithCameraFocusSettingsTemplate * PreviousTemplate)
```

AST · строки 123–127

```
125 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( FocusMethod, Destination, PreviousTemplate )
126 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( ManualFocusDistance, Destination, PreviousTemplate )
```

<a id="sym-193201"></a>

## FDatasmithCameraFocusSettingsTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithCineCameraComponentTemplate.cpp, строка 129 · function

```
void FDatasmithCameraFocusSettingsTemplate::Load(const FCameraFocusSettings & Source)
```

AST · строки 129–133

```
131 Записывает в FocusMethod значение Source.FocusMethod
132 Записывает в ManualFocusDistance значение Source.ManualFocusDistance
```

<a id="sym-193202"></a>

## FDatasmithCameraFocusSettingsTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithCineCameraComponentTemplate.cpp, строка 135 · function

```
bool FDatasmithCameraFocusSettingsTemplate::Equals(const FDatasmithCameraFocusSettingsTemplate & Other) const
```

AST · строки 135–141

```
137 Объявляет — bool bEquals = ( FocusMethod == Other.FocusMethod );
138 Записывает в bEquals значение bEquals && FMath::IsNearlyEqual( ManualFocusDistance, Other.ManualFocusDistance)
140 Возвращает bEquals
```

<a id="sym-193203"></a>

## UDatasmithCineCameraComponentTemplate::UpdateObject

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithCineCameraComponentTemplate.cpp, строка 143 · function

```
UObject * UDatasmithCineCameraComponentTemplate::UpdateObject(UObject * Destination,bool bForce)
```

AST · строки 143–166

```
145 Объявляет — UCineCameraComponent* CineCameraComponent = Cast< UCineCameraComponent >( Destination );
147 Если ( !CineCameraComponent )
149   Возвращает nullptr
152 Ветка препроцессора — #if WITH_EDITORONLY_DATA
153   Объявляет — UDatasmithCineCameraComponentTemplate* PreviousTemplate = !bForce ? FDatasmithObjectTemplateUtils::GetObjectTemplate< UDatasmithCineCameraComponentTemplate >( Destination ) : nullptr;
155   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( CurrentFocalLength, CineCameraComponent, PreviousTemplate )
156   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( CurrentAperture, CineCameraComponent, PreviousTemplate )
158   Вызывает FilmbackSettings.Apply( &CineCameraComponent->Filmback, PreviousTemplate ? &PreviousTemplate->FilmbackSettings : nullptr )
159   Вызывает LensSettings.Apply( &CineCameraComponent->LensSettings, PreviousTemplate ? &PreviousTemplate->LensSettings : nullptr )
160   Вызывает FocusSettings.Apply( &CineCameraComponent->FocusSettings, PreviousTemplate ? &PreviousTemplate->FocusSettings : nullptr )
162   Вызывает PostProcessSettings.Apply( &CineCameraComponent->PostProcessSettings, PreviousTemplate ? &PreviousTemplate->PostProcessSettings : nullptr )
165 Возвращает Destination
```

<a id="sym-193204"></a>

## UDatasmithCineCameraComponentTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithCineCameraComponentTemplate.cpp, строка 168 · function

```
void UDatasmithCineCameraComponentTemplate::Load(const UObject * Source)
```

AST · строки 168–187

```
170 Ветка препроцессора — #if WITH_EDITORONLY_DATA
171   Объявляет — const UCineCameraComponent* CineCameraComponent = Cast< UCineCameraComponent >( Source );
173   Если ( !CineCameraComponent )
175     Завершает вызов без значения
178   Записывает в CurrentFocalLength значение CineCameraComponent->CurrentFocalLength
179   Записывает в CurrentAperture значение CineCameraComponent->CurrentAperture
181   Вызывает FilmbackSettings.Load( CineCameraComponent->Filmback )
182   Вызывает LensSettings.Load( CineCameraComponent->LensSettings )
183   Вызывает FocusSettings.Load( CineCameraComponent->FocusSettings )
185   Вызывает PostProcessSettings.Load( CineCameraComponent->PostProcessSettings )
```

<a id="sym-193205"></a>

## UDatasmithCineCameraComponentTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithCineCameraComponentTemplate.cpp, строка 189 · function

```
bool UDatasmithCineCameraComponentTemplate::Equals(const UDatasmithObjectTemplate * Other) const
```

AST · строки 189–206

```
191 Объявляет — const UDatasmithCineCameraComponentTemplate* TypedOther = Cast< UDatasmithCineCameraComponentTemplate >( Other );
193 Если ( !TypedOther )
195   Возвращает false
198 Объявляет — bool bEquals = FMath::IsNearlyEqual( CurrentFocalLength, TypedOther->CurrentFocalLength );
199 Записывает в bEquals значение bEquals && FMath::IsNearlyEqual( CurrentAperture, TypedOther->CurrentAperture )
200 Записывает в bEquals значение bEquals && FilmbackSettings.Equals( TypedOther->FilmbackSettings )
201 Записывает в bEquals значение bEquals && LensSettings.Equals( TypedOther->LensSettings )
202 Записывает в bEquals значение bEquals && FocusSettings.Equals( TypedOther->FocusSettings )
203 Записывает в bEquals значение bEquals && PostProcessSettings.Equals( TypedOther->PostProcessSettings )
205 Возвращает bEquals
```

<a id="sym-193206"></a>

## UDatasmithDecalComponentTemplate::UDatasmithDecalComponentTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithDecalComponentTemplate.cpp, строка 9 · function

```
UDatasmithDecalComponentTemplate::UDatasmithDecalComponentTemplate()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-193207"></a>

## UDatasmithDecalComponentTemplate::UpdateObject

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithDecalComponentTemplate.cpp, строка 13 · function

```
UObject * UDatasmithDecalComponentTemplate::UpdateObject(UObject * Destination,bool bForce)
```

AST · строки 13–35

```
15 Объявляет — UDecalComponent* DecalComponent = Cast< UDecalComponent >( Destination );
17 Если ( !DecalComponent )
19   Возвращает nullptr
22 Ветка препроцессора — #if WITH_EDITORONLY_DATA
23   Объявляет — UDatasmithDecalComponentTemplate* PreviousTemplate = !bForce ? FDatasmithObjectTemplateUtils::GetObjectTemplate< UDatasmithDecalComponentTemplate >( Destination ) : nullptr;
25   Если ( !PreviousTemplate || DecalComponent->GetDecalMaterial() == PreviousTemplate->Material )
27     Вызывает DecalComponent->SetDecalMaterial( Material )
30   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( SortOrder, DecalComponent, PreviousTemplate )
31   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( DecalSize, DecalComponent, PreviousTemplate )
34 Возвращает Destination
```

<a id="sym-193208"></a>

## UDatasmithDecalComponentTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithDecalComponentTemplate.cpp, строка 37 · function

```
void UDatasmithDecalComponentTemplate::Load(const UObject * Source)
```

AST · строки 37–51

```
39 Ветка препроцессора — #if WITH_EDITORONLY_DATA
40   Объявляет — const UDecalComponent* DecalComponent = Cast< UDecalComponent >( Source );
42   Если ( !DecalComponent )
44     Завершает вызов без значения
47   Записывает в SortOrder значение DecalComponent->SortOrder
48   Записывает в DecalSize значение DecalComponent->DecalSize
49   Записывает в Material значение DecalComponent->GetDecalMaterial()
```

<a id="sym-193209"></a>

## UDatasmithDecalComponentTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithDecalComponentTemplate.cpp, строка 53 · function

```
bool UDatasmithDecalComponentTemplate::Equals(const UDatasmithObjectTemplate * Other) const
```

AST · строки 53–67

```
55 Объявляет — const UDatasmithDecalComponentTemplate* TypedOther = Cast< UDatasmithDecalComponentTemplate >( Other );
57 Если ( !TypedOther )
59   Возвращает false
62 Объявляет — bool bEquals = SortOrder == TypedOther->SortOrder;
63 Записывает в bEquals значение bEquals && ( DecalSize == TypedOther->DecalSize )
64 Записывает в bEquals значение bEquals && ( Material == TypedOther->Material )
66 Возвращает bEquals
```

<a id="sym-193210"></a>

## UDatasmithLandscapeTemplate::UpdateObject

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithLandscapeTemplate.cpp, строка 10 · function

```
UObject * UDatasmithLandscapeTemplate::UpdateObject(UObject * Destination,bool bForce)
```

AST · строки 10–27

```
12 Объявляет — ALandscape* Landscape = UDatasmithActorTemplate::GetActor< ALandscape >( Destination );
14 Если ( !Landscape )
16   Возвращает nullptr
19 Ветка препроцессора — #if WITH_EDITORONLY_DATA
20   Объявляет — UDatasmithLandscapeTemplate* PreviousTemplate = !bForce ? FDatasmithObjectTemplateUtils::GetObjectTemplate< UDatasmithLandscapeTemplate >( Destination ) : nullptr;
22   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET(LandscapeMaterial, Landscape, PreviousTemplate)
23   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET(StaticLightingLOD, Landscape, PreviousTemplate)
26 Возвращает Landscape->GetRootComponent()
```

<a id="sym-193211"></a>

## UDatasmithLandscapeTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithLandscapeTemplate.cpp, строка 29 · function

```
void UDatasmithLandscapeTemplate::Load(const UObject * Source)
```

AST · строки 29–42

```
31 Ветка препроцессора — #if WITH_EDITORONLY_DATA
32   Объявляет — const ALandscape* Landscape = UDatasmithActorTemplate::GetActor< ALandscape >( Source );
34   Если ( !Landscape )
36     Завершает вызов без значения
39   Записывает в LandscapeMaterial значение Landscape->LandscapeMaterial
40   Записывает в StaticLightingLOD значение Landscape->StaticLightingLOD
```

<a id="sym-193212"></a>

## UDatasmithLandscapeTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithLandscapeTemplate.cpp, строка 44 · function

```
bool UDatasmithLandscapeTemplate::Equals(const UDatasmithObjectTemplate * Other) const
```

AST · строки 44–57

```
46 Объявляет — const UDatasmithLandscapeTemplate* TypedOther = Cast< UDatasmithLandscapeTemplate >( Other );
48 Если ( !TypedOther )
50   Возвращает false
53 Объявляет — bool bEquals = ( LandscapeMaterial == TypedOther->LandscapeMaterial );
54 Записывает в bEquals значение bEquals && ( StaticLightingLOD == TypedOther->StaticLightingLOD )
56 Возвращает bEquals
```

<a id="sym-193213"></a>

## UDatasmithLightComponentTemplate::UDatasmithLightComponentTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithLightComponentTemplate.cpp, строка 9 · function

```
UDatasmithLightComponentTemplate::UDatasmithLightComponentTemplate()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-193214"></a>

## UDatasmithLightComponentTemplate::UpdateObject

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithLightComponentTemplate.cpp, строка 13 · function

```
UObject * UDatasmithLightComponentTemplate::UpdateObject(UObject * Destination,bool bForce)
```

AST · строки 13–59

```
15 Объявляет — ULightComponent* LightComponent = Cast< ULightComponent >( Destination );
17 Если ( !LightComponent )
19   Возвращает nullptr
22 Ветка препроцессора — #if WITH_EDITORONLY_DATA
23   Объявляет — UDatasmithLightComponentTemplate* PreviousTemplate = !bForce ? FDatasmithObjectTemplateUtils::GetObjectTemplate< UDatasmithLightComponentTemplate >( Destination ) : nullptr;
25   Если ( !PreviousTemplate || LightComponent->IsVisible() == PreviousTemplate->bVisible )
27     Вызывает LightComponent->SetVisibility( bVisible )
30   Если ( !PreviousTemplate || LightComponent->Intensity == PreviousTemplate->Intensity )
32     Вызывает LightComponent->SetIntensity( Intensity )
35   Если ( !PreviousTemplate || LightComponent->CastShadows == PreviousTemplate->CastShadows )
37     Вызывает LightComponent->SetCastShadows( CastShadows )
40   Если ( !PreviousTemplate || LightComponent->LightColor == PreviousTemplate->LightColor.ToFColor( true ) )
42     Вызывает LightComponent->SetLightColor( LightColor )
45   Если ( !PreviousTemplate || LightComponent->LightFunctionMaterial == PreviousTemplate->LightFunctionMaterial )
47     Вызывает LightComponent->SetLightFunctionMaterial( LightFunctionMaterial )
50   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( bUseTemperature, LightComponent, PreviousTemplate )
51   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( Temperature, LightComponent, PreviousTemplate )
53   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( IESTexture, LightComponent, PreviousTemplate )
54   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( bUseIESBrightness, LightComponent, PreviousTemplate )
55   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( IESBrightnessScale, LightComponent, PreviousTemplate )
58 Возвращает Destination
```

<a id="sym-193215"></a>

## UDatasmithLightComponentTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithLightComponentTemplate.cpp, строка 61 · function

```
void UDatasmithLightComponentTemplate::Load(const UObject * Source)
```

AST · строки 61–84

```
63 Ветка препроцессора — #if WITH_EDITORONLY_DATA
64   Объявляет — const ULightComponent* LightComponent = Cast< ULightComponent >( Source );
66   Если ( !LightComponent )
68     Завершает вызов без значения
71   Записывает в bVisible значение LightComponent->IsVisible()
72   Записывает в Intensity значение LightComponent->Intensity
73   Записывает в CastShadows значение LightComponent->CastShadows
74   Записывает в LightColor значение LightComponent->LightColor
75   Записывает в LightFunctionMaterial значение LightComponent->LightFunctionMaterial
77   Записывает в bUseTemperature значение LightComponent->bUseTemperature
78   Записывает в Temperature значение LightComponent->Temperature
80   Записывает в IESTexture значение LightComponent->IESTexture
81   Записывает в bUseIESBrightness значение LightComponent->bUseIESBrightness
82   Записывает в IESBrightnessScale значение LightComponent->IESBrightnessScale
```

<a id="sym-193216"></a>

## UDatasmithLightComponentTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithLightComponentTemplate.cpp, строка 86 · function

```
bool UDatasmithLightComponentTemplate::Equals(const UDatasmithObjectTemplate * Other) const
```

AST · строки 86–108

```
88 Объявляет — const UDatasmithLightComponentTemplate* TypedOther = Cast< UDatasmithLightComponentTemplate >( Other );
90 Если ( !TypedOther )
92   Возвращает false
95 Объявляет — bool bEquals = bVisible == TypedOther->bVisible;
96 Записывает в bEquals значение bEquals && FMath::IsNearlyEqual( Intensity, TypedOther->Intensity )
97 Записывает в bEquals значение bEquals && ( CastShadows == TypedOther->CastShadows )
98 Записывает в bEquals значение bEquals && LightColor.Equals( TypedOther->LightColor )
99 Записывает в bEquals значение bEquals && ( LightFunctionMaterial == TypedOther->LightFunctionMaterial )
101 Записывает в bEquals значение bEquals && ( bUseTemperature == TypedOther->bUseTemperature )
102 Записывает в bEquals значение bEquals && FMath::IsNearlyEqual( Temperature, TypedOther->Temperature )
104 Записывает в bEquals значение bEquals && ( bUseIESBrightness == TypedOther->bUseIESBrightness )
105 Записывает в bEquals значение bEquals && FMath::IsNearlyEqual( IESBrightnessScale, TypedOther->IESBrightnessScale )
107 Возвращает bEquals
```

<a id="sym-193217"></a>

## DatasmithMaterialInstanceTemplateImpl::Apply

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithMaterialInstanceTemplate.cpp, строка 15 · function

```
void DatasmithMaterialInstanceTemplateImpl::Apply(UMaterialInstanceConstant * MaterialInstance,FName ParameterName,float Value,TOptional<float> PreviousValue)
```

AST · строки 15–29

```
17 Объявляет — float InstanceValue = 0.f;
18 Вызывает MaterialInstance->GetScalarParameterValue( ParameterName, InstanceValue )
20 Если ( PreviousValue && !FMath::IsNearlyEqual( InstanceValue, PreviousValue.GetValue() ) )
22   Завершает вызов без значения
25 Если ( !FMath::IsNearlyEqual( Value, InstanceValue ) )
27   Вызывает MaterialInstance->SetScalarParameterValueEditorOnly( ParameterName, Value )
```

<a id="sym-193218"></a>

## DatasmithMaterialInstanceTemplateImpl::Apply

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithMaterialInstanceTemplate.cpp, строка 31 · function

```
void DatasmithMaterialInstanceTemplateImpl::Apply(UMaterialInstanceConstant * MaterialInstance,FName ParameterName,FLinearColor Value,TOptional<FLinearColor> PreviousValue)
```

AST · строки 31–45

```
33 Объявляет — FLinearColor InstanceValue = FLinearColor::White;
34 Вызывает MaterialInstance->GetVectorParameterValue( ParameterName, InstanceValue )
36 Если ( PreviousValue && !InstanceValue.Equals( PreviousValue.GetValue() ) )
38   Завершает вызов без значения
41 Если ( !Value.Equals( InstanceValue ) )
43   Вызывает MaterialInstance->SetVectorParameterValueEditorOnly( ParameterName, Value )
```

<a id="sym-193219"></a>

## DatasmithMaterialInstanceTemplateImpl::Apply

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithMaterialInstanceTemplate.cpp, строка 47 · function

```
void DatasmithMaterialInstanceTemplateImpl::Apply(UMaterialInstanceConstant * MaterialInstance,FName ParameterName,TSoftObjectPtr<UTexture> Value,TOptional<TSoftObjectPtr<UTexture>> PreviousValue)
```

AST · строки 47–61

```
49 Объявляет — UTexture* InstanceValue = nullptr;
50 Вызывает MaterialInstance->GetTextureParameterValue( ParameterName, InstanceValue )
52 Если ( PreviousValue && InstanceValue != PreviousValue.GetValue() )
54   Завершает вызов без значения
57 Если ( Value != InstanceValue )
59   Вызывает MaterialInstance->SetTextureParameterValueEditorOnly( ParameterName, Value.Get() )
```

<a id="sym-193220"></a>

## DatasmithMaterialInstanceTemplateImpl::MapEquals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithMaterialInstanceTemplate.cpp, строка 65 · function

```
bool DatasmithMaterialInstanceTemplateImpl::MapEquals(MapType A,MapType B)
```

AST · строки 65–84

```
67 Объявляет — bool bEquals = ( A.Num() == B.Num() );
69 Цикл — for ( typename MapType::TConstIterator It = A.CreateConstIterator(); It && bEquals; ++It )
71   Объявляет — const auto* BValue = B.Find( It->Key );
73   Если ( BValue )
75     Записывает в bEquals значение ( It->Value == *BValue )
77   Иначе
79     Записывает в bEquals значение false
83 Возвращает bEquals
```

<a id="sym-193221"></a>

## FDatasmithStaticParameterSetTemplate::Apply

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithMaterialInstanceTemplate.cpp, строка 87 · function

```
void FDatasmithStaticParameterSetTemplate::Apply(UMaterialInstanceConstant * Destination,FDatasmithStaticParameterSetTemplate * PreviousTemplate)
```

AST · строки 87–130

```
89 Ветка препроцессора — #if WITH_EDITORONLY_DATA
90   Объявляет — bool bNeedsUpdatePermutations = false;
92   Объявляет — FStaticParameterSet DestinationStaticParameters;
93   Вызывает Destination->GetStaticParameterValues( DestinationStaticParameters )
95   Цикл — for ( TMap< FName, bool >::TConstIterator It = StaticSwitchParameters.CreateConstIterator(); It; ++It )
97     Объявляет — TOptional< bool > PreviousValue;
99     Если ( PreviousTemplate )
101       Объявляет — bool* PreviousValuePtr = PreviousTemplate->StaticSwitchParameters.Find( It->Key );
103       Если ( PreviousValuePtr )
105         Записывает в PreviousValue значение *PreviousValuePtr
109     Перебор — for ( FStaticSwitchParameter& DestinationSwitchParameter : DestinationStaticParameters.StaticSwitchParameters )
111       Если ( DestinationSwitchParameter.ParameterInfo.Name == It->Key )
113         Если ( ( !PreviousValue || PreviousValue.GetValue() == DestinationSwitchParameter.Value ) && DestinationSwitchParameter.Value != It->Value )
115           Записывает в DestinationSwitchParameter.Value значение It->Value
116           Записывает в DestinationSwitchParameter.bOverride значение true
117           Записывает в bNeedsUpdatePermutations значение true
120         Выходит из ближайшего цикла или switch — break;
125   Если ( bNeedsUpdatePermutations )
127     Вызывает Destination->UpdateStaticPermutation( DestinationStaticParameters )
```

<a id="sym-193222"></a>

## FDatasmithStaticParameterSetTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithMaterialInstanceTemplate.cpp, строка 132 · function

```
void FDatasmithStaticParameterSetTemplate::Load(const UMaterialInstanceConstant & Source,bool bOverridesOnly)
```

AST · строки 132–148

```
134 Ветка препроцессора — #if WITH_EDITORONLY_DATA
135   Объявляет — FStaticParameterSet SourceStaticParameters;
136   Вызывает const_cast< UMaterialInstanceConstant& >( Source ).GetStaticParameterValues( SourceStaticParameters )
138   Вызывает StaticSwitchParameters.Empty( SourceStaticParameters.StaticSwitchParameters.Num() )
140   Перебор — for ( const FStaticSwitchParameter& SourceSwitch : SourceStaticParameters.StaticSwitchParameters )
142     Если ( !bOverridesOnly || SourceSwitch.bOverride )
144       Вызывает StaticSwitchParameters.Add( SourceSwitch.ParameterInfo.Name, SourceSwitch.Value )
```

<a id="sym-193223"></a>

## FDatasmithStaticParameterSetTemplate::LoadRebase

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithMaterialInstanceTemplate.cpp, строка 150 · function

```
void FDatasmithStaticParameterSetTemplate::LoadRebase(const UMaterialInstanceConstant & Source,const FDatasmithStaticParameterSetTemplate & ComparedTemplate,const FDatasmithStaticParameterSetTemplate * MergedTemplate)
```

AST · строки 150–180

```
152 Ветка препроцессора — #if WITH_EDITORONLY_DATA
153   Вызывает StaticSwitchParameters.Empty(ComparedTemplate.StaticSwitchParameters.Num())
155   Цикл — for (TMap< FName, bool >::TConstIterator It = ComparedTemplate.StaticSwitchParameters.CreateConstIterator(); It; ++It)
157     Объявляет — bool DefaultValue;
158     Объявляет — FGuid ExpressionGuid;
159     Если (Source.GetStaticSwitchParameterDefaultValue(It->Key, DefaultValue, ExpressionGuid))
161       Объявляет — bool OldValue = It->Value;
162       Объявляет — bool NewValue = DefaultValue;
164       Если (MergedTemplate)
166         Если (const bool* BaseTemplateValue = MergedTemplate->StaticSwitchParameters.Find(It->Key))
168           Записывает в NewValue значение *BaseTemplateValue
173       Если (NewValue != OldValue || DefaultValue != OldValue)
175         Записывает в StaticSwitchParameters.Add(It->Key) значение NewValue
```

<a id="sym-193224"></a>

## FDatasmithStaticParameterSetTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithMaterialInstanceTemplate.cpp, строка 183 · function

```
bool FDatasmithStaticParameterSetTemplate::Equals(const FDatasmithStaticParameterSetTemplate & Other) const
```

Возвращает результат DatasmithMaterialInstanceTemplateImpl::MapEquals с аргументами  StaticSwitchParameters, Other.StaticSwitchParameters . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает DatasmithMaterialInstanceTemplateImpl::MapEquals( StaticSwitchParameters, Other.StaticSwitchParameters )
```

<a id="sym-193225"></a>

## UDatasmithMaterialInstanceTemplate::UpdateObject

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithMaterialInstanceTemplate.cpp, строка 188 · function

```
UObject * UDatasmithMaterialInstanceTemplate::UpdateObject(UObject * Destination,bool bForce)
```

AST · строки 188–265

```
190 Объявляет — UMaterialInstanceConstant* MaterialInstance = Cast< UMaterialInstanceConstant >( Destination );
192 Если ( !MaterialInstance )
194   Возвращает nullptr
197 Ветка препроцессора — #if WITH_EDITORONLY_DATA
198   Объявляет — UDatasmithMaterialInstanceTemplate* PreviousTemplate = !bForce ? FDatasmithObjectTemplateUtils::GetObjectTemplate< UDatasmithMaterialInstanceTemplate >( MaterialInstance ) : nullptr;
200   Если (ParentMaterial.IsValid() && MaterialInstance->Parent != ParentMaterial.Get())
202     Вызывает MaterialInstance->SetParentEditorOnly(ParentMaterial.Get(), false)
205   Если ( !PreviousTemplate )
207     Вызывает MaterialInstance->ClearParameterValuesEditorOnly()
210   Цикл — for ( TMap< FName, float >::TConstIterator It = ScalarParameterValues.CreateConstIterator(); It; ++It )
212     Объявляет — TOptional< float > PreviousValue;
214     Если ( PreviousTemplate )
216       Объявляет — float* PreviousValuePtr = PreviousTemplate->ScalarParameterValues.Find( It->Key );
218       Если ( PreviousValuePtr )
220         Записывает в PreviousValue значение *PreviousValuePtr
224     Вызывает DatasmithMaterialInstanceTemplateImpl::Apply( MaterialInstance, It->Key, It->Value, PreviousValue )
227   Цикл — for ( TMap< FName, FLinearColor >::TConstIterator It = VectorParameterValues.CreateConstIterator(); It; ++It )
229     Объявляет — TOptional< FLinearColor > PreviousValue;
231     Если ( PreviousTemplate )
233       Объявляет — FLinearColor* PreviousValuePtr = PreviousTemplate->VectorParameterValues.Find( It->Key );
235       Если ( PreviousValuePtr )
237         Записывает в PreviousValue значение *PreviousValuePtr
241     Вызывает DatasmithMaterialInstanceTemplateImpl::Apply( MaterialInstance, It->Key, It->Value, PreviousValue )
244   Цикл — for ( TMap< FName, TSoftObjectPtr< UTexture > >::TConstIterator It = TextureParameterValues.CreateConstIterator(); It; ++It )
246     Объявляет — TOptional< TSoftObjectPtr< UTexture > > PreviousValue;
248     Если ( PreviousTemplate )
250       Объявляет — TSoftObjectPtr< UTexture >* PreviousValuePtr = PreviousTemplate->TextureParameterValues.Find( It->Key );
252       Если ( PreviousValuePtr )
254         Записывает в PreviousValue значение *PreviousValuePtr
258     Вызывает DatasmithMaterialInstanceTemplateImpl::Apply( MaterialInstance, It->Key, It->Value, PreviousValue )
261   Вызывает StaticParameters.Apply( MaterialInstance, PreviousTemplate ? &PreviousTemplate->StaticParameters : nullptr )
264 Возвращает MaterialInstance
```

<a id="sym-193226"></a>

## UDatasmithMaterialInstanceTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithMaterialInstanceTemplate.cpp, строка 267 · function

```
void UDatasmithMaterialInstanceTemplate::Load(const UObject * Source)
```

AST · строки 267–317

```
269 Ветка препроцессора — #if WITH_EDITORONLY_DATA
270   Объявляет — const UMaterialInstanceConstant* MaterialInstance = Cast< UMaterialInstanceConstant >( Source );
272   Если ( !MaterialInstance )
274     Завершает вызов без значения
277   Записывает в ParentMaterial значение MaterialInstance->Parent
280   Вызывает ScalarParameterValues.Empty( MaterialInstance->ScalarParameterValues.Num() )
282   Перебор — for ( const FScalarParameterValue& ScalarParameterValue : MaterialInstance->ScalarParameterValues )
284     Объявляет — float Value;
285     Если ( MaterialInstance->GetScalarParameterValue( ScalarParameterValue.ParameterInfo.Name, Value, true ) )
287       Вызывает ScalarParameterValues.Add( ScalarParameterValue.ParameterInfo.Name, Value )
292   Вызывает VectorParameterValues.Empty( MaterialInstance->VectorParameterValues.Num() )
294   Перебор — for ( const FVectorParameterValue& VectorParameterValue : MaterialInstance->VectorParameterValues )
296     Объявляет — FLinearColor Value;
297     Если ( MaterialInstance->GetVectorParameterValue( VectorParameterValue.ParameterInfo.Name, Value, true ) )
299       Вызывает VectorParameterValues.Add( VectorParameterValue.ParameterInfo.Name, Value )
304   Вызывает TextureParameterValues.Empty( MaterialInstance->TextureParameterValues.Num() )
306   Перебор — for ( const FTextureParameterValue& TextureParameterValue : MaterialInstance->TextureParameterValues )
308     Объявляет — UTexture* Value;
309     Если ( MaterialInstance->GetTextureParameterValue( TextureParameterValue.ParameterInfo.Name, Value, true ) )
311       Вызывает TextureParameterValues.Add( TextureParameterValue.ParameterInfo.Name, Value )
315   Вызывает StaticParameters.Load( *MaterialInstance )
```

<a id="sym-193227"></a>

## UDatasmithMaterialInstanceTemplate::LoadRebase

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithMaterialInstanceTemplate.cpp, строка 319 · function

```
void UDatasmithMaterialInstanceTemplate::LoadRebase(const UObject * Source,const UDatasmithObjectTemplate * BaseTemplate,bool bMergeTemplate)
```

AST · строки 319–413

```
321 Ветка препроцессора — #if WITH_EDITORONLY_DATA
322   Объявляет — const UMaterialInstanceConstant* MaterialInstance = Cast< UMaterialInstanceConstant >(Source);
323   Объявляет — const UDatasmithMaterialInstanceTemplate* TypedBaseTemplate = Cast< UDatasmithMaterialInstanceTemplate >(BaseTemplate);
325   Если (!MaterialInstance || !TypedBaseTemplate)
327     Завершает вызов без значения
331   Объявляет — TStrongObjectPtr< UDatasmithMaterialInstanceTemplate > DestinationTemplate{ NewObject< UDatasmithMaterialInstanceTemplate >(GetTransientPackage()) };
332   Вызывает DestinationTemplate->LoadAll(Source)
334   Записывает в ParentMaterial значение TypedBaseTemplate->ParentMaterial
336   Вызывает ScalarParameterValues.Empty(DestinationTemplate->ScalarParameterValues.Num())
337   Цикл — for (TMap< FName, float >::TConstIterator It = DestinationTemplate->ScalarParameterValues.CreateConstIterator(); It; ++It)
339     Объявляет — float DefaultValue;
340     Если (ParentMaterial->GetScalarParameterDefaultValue(It->Key, DefaultValue))
342       Объявляет — float OldValue = It->Value;
343       Объявляет — float NewValue = DefaultValue;
345       Если (bMergeTemplate)
347         Если (const float* BaseTemplateValue = TypedBaseTemplate->ScalarParameterValues.Find(It->Key))
349           Записывает в NewValue значение *BaseTemplateValue
354       Если (NewValue != OldValue || DefaultValue != OldValue)
356         Записывает в ScalarParameterValues.Add(It->Key) значение NewValue
361   Вызывает VectorParameterValues.Empty(DestinationTemplate->VectorParameterValues.Num())
362   Цикл — for (TMap< FName, FLinearColor >::TConstIterator It = DestinationTemplate->VectorParameterValues.CreateConstIterator(); It; ++It)
364     Объявляет — FLinearColor DefaultValue;
365     Если (ParentMaterial->GetVectorParameterDefaultValue(It->Key, DefaultValue))
367       Объявляет — FLinearColor OldValue = It->Value;
368       Объявляет — FLinearColor NewValue = DefaultValue;
370       Если (bMergeTemplate)
372         Если (const FLinearColor* BaseTemplateValue = TypedBaseTemplate->VectorParameterValues.Find(It->Key))
374           Записывает в NewValue значение *BaseTemplateValue
379       Если (NewValue != OldValue || DefaultValue != OldValue)
381         Записывает в VectorParameterValues.Add(It->Key) значение NewValue
386   Вызывает TextureParameterValues.Empty(DestinationTemplate->TextureParameterValues.Num())
387   Цикл — for (TMap< FName, TSoftObjectPtr< UTexture > >::TConstIterator It = DestinationTemplate->TextureParameterValues.CreateConstIterator(); It; ++It)
389     Объявляет — UTexture* DefaultValue;
390     Если (ParentMaterial->GetTextureParameterDefaultValue(It->Key, DefaultValue))
392       Объявляет — UTexture* OldValue = It->Value.Get();
393       Объявляет — UTexture* NewValue = DefaultValue;
395       Если (bMergeTemplate)
397         Если (const TSoftObjectPtr<UTexture>* BaseTemplateValue = TypedBaseTemplate->TextureParameterValues.Find(It->Key))
399           Записывает в NewValue значение BaseTemplateValue->Get()
404       Если (NewValue != OldValue || DefaultValue != OldValue)
406         Записывает в TextureParameterValues.Add(It->Key) значение NewValue
411   Вызывает StaticParameters.LoadRebase(*MaterialInstance, DestinationTemplate->StaticParameters, bMergeTemplate ? &TypedBaseTemplate->StaticParameters : nullptr)
```

<a id="sym-193228"></a>

## UDatasmithMaterialInstanceTemplate::LoadAll

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithMaterialInstanceTemplate.cpp, строка 415 · function

```
void UDatasmithMaterialInstanceTemplate::LoadAll(const UObject * Source)
```

AST · строки 415–470

```
417 Ветка препроцессора — #if WITH_EDITORONLY_DATA
418   Объявляет — const UMaterialInstanceConstant* MaterialInstance = Cast< UMaterialInstanceConstant >(Source);
420   Если ( !MaterialInstance )
422     Завершает вызов без значения
424   Записывает в ParentMaterial значение MaterialInstance->Parent
426   Объявляет — TArray<FMaterialParameterInfo> MaterialParameterInfos;
427   Объявляет — TArray<FGuid> MaterialParameterGuids;
430   Вызывает ScalarParameterValues.Empty(MaterialInstance->ScalarParameterValues.Num())
431   Вызывает MaterialInstance->GetAllScalarParameterInfo(MaterialParameterInfos, MaterialParameterGuids)
433   Перебор — for ( const FMaterialParameterInfo& ScalarParameterInfo : MaterialParameterInfos )
435     Объявляет — float Value;
436     Если ( MaterialInstance->GetScalarParameterValue( ScalarParameterInfo.Name, Value ) )
438       Вызывает ScalarParameterValues.Add( ScalarParameterInfo.Name, Value )
443   Вызывает VectorParameterValues.Empty( MaterialInstance->VectorParameterValues.Num() )
444   Вызывает MaterialInstance->GetAllVectorParameterInfo( MaterialParameterInfos, MaterialParameterGuids )
446   Перебор — for ( const FMaterialParameterInfo& VectorParameterInfo : MaterialParameterInfos )
448     Объявляет — FLinearColor Value;
449     Если ( MaterialInstance->GetVectorParameterValue( VectorParameterInfo.Name, Value ) )
451       Вызывает VectorParameterValues.Add( VectorParameterInfo.Name, Value )
456   Вызывает TextureParameterValues.Empty( MaterialInstance->TextureParameterValues.Num() )
457   Вызывает MaterialInstance->GetAllTextureParameterInfo( MaterialParameterInfos, MaterialParameterGuids )
459   Перебор — for ( const FMaterialParameterInfo& TextureParameterInfo : MaterialParameterInfos )
461     Объявляет — UTexture* Value;
462     Если ( MaterialInstance->GetTextureParameterValue( TextureParameterInfo.Name, Value ) )
464       Вызывает TextureParameterValues.Add( TextureParameterInfo.Name, Value )
468   Вызывает StaticParameters.Load( *MaterialInstance, false )
```

<a id="sym-193229"></a>

## UDatasmithMaterialInstanceTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithMaterialInstanceTemplate.cpp, строка 473 · function

```
bool UDatasmithMaterialInstanceTemplate::Equals(const UDatasmithObjectTemplate * Other) const
```

AST · строки 473–490

```
475 Объявляет — const UDatasmithMaterialInstanceTemplate* TypedOther = Cast< UDatasmithMaterialInstanceTemplate >( Other );
477 Если ( !TypedOther )
479   Возвращает false
482 Объявляет — bool bEquals = TypedOther->ParentMaterial.Get() == ParentMaterial.Get();
483 Записывает в bEquals значение bEquals && DatasmithMaterialInstanceTemplateImpl::MapEquals( ScalarParameterValues, TypedOther->ScalarParameterValues )
484 Записывает в bEquals значение bEquals && DatasmithMaterialInstanceTemplateImpl::MapEquals( VectorParameterValues, TypedOther->VectorParameterValues )
485 Записывает в bEquals значение bEquals && DatasmithMaterialInstanceTemplateImpl::MapEquals( TextureParameterValues, TypedOther->TextureParameterValues )
487 Записывает в bEquals значение bEquals && StaticParameters.Equals( TypedOther->StaticParameters )
489 Возвращает bEquals
```

<a id="sym-193230"></a>

## UDatasmithMaterialInstanceTemplate::HasSameBase

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithMaterialInstanceTemplate.cpp, строка 492 · function

```
bool UDatasmithMaterialInstanceTemplate::HasSameBase(const UDatasmithObjectTemplate * Other) const
```

AST · строки 492–502

```
494 Объявляет — const UDatasmithMaterialInstanceTemplate* TypedOther = Cast< UDatasmithMaterialInstanceTemplate >(Other);
496 Если (!TypedOther)
498   Возвращает false
501 Возвращает ParentMaterial == TypedOther->ParentMaterial
```

<a id="sym-193231"></a>

## DatasmithObjectTemplateUtilsImpl::GetUserDataInterface

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithObjectTemplate.cpp, строка 16 · function

```
IInterface_AssetUserData * DatasmithObjectTemplateUtilsImpl::GetUserDataInterface(UObject * Outer)
```

AST · строки 16–30

```
18 Если (Outer && Outer->GetClass()->IsChildOf(AActor::StaticClass()))
21   Записывает в Outer значение Cast<AActor>(Outer)->GetRootComponent()
24 Если (!Outer || !Outer->GetClass()->ImplementsInterface(UInterface_AssetUserData::StaticClass()))
26   Возвращает nullptr
29 Возвращает Cast< IInterface_AssetUserData >(Outer)
```

<a id="sym-193232"></a>

## FDatasmithObjectTemplateUtils::HasObjectTemplates

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithObjectTemplate.cpp, строка 33 · function

```
bool FDatasmithObjectTemplateUtils::HasObjectTemplates(UObject * Outer)
```

AST · строки 33–48

```
35 Ветка препроцессора — #if WITH_EDITORONLY_DATA
36   Объявляет — IInterface_AssetUserData* AssetUserDataInterface = DatasmithObjectTemplateUtilsImpl::GetUserDataInterface(Outer);
37   Если (!AssetUserDataInterface)
39     Возвращает false
42   Объявляет — UDatasmithAssetUserData* UserData = AssetUserDataInterface->GetAssetUserData< UDatasmithAssetUserData >();
44   Возвращает UserData != nullptr && UserData->ObjectTemplates.Num() > 0
45   Ветка препроцессора — #else
46     Возвращает false
```

<a id="sym-193233"></a>

## FDatasmithObjectTemplateUtils::FindOrCreateDatasmithUserData

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithObjectTemplate.cpp, строка 50 · function

```
UDatasmithAssetUserData * FDatasmithObjectTemplateUtils::FindOrCreateDatasmithUserData(UObject * Outer)
```

AST · строки 50–75

```
52 Объявляет — IInterface_AssetUserData* AssetUserDataInterface = DatasmithObjectTemplateUtilsImpl::GetUserDataInterface(Outer);
53 Если (!AssetUserDataInterface)
55   Возвращает nullptr
58 Объявляет — UDatasmithAssetUserData* UserData = AssetUserDataInterface->GetAssetUserData< UDatasmithAssetUserData >();
60 Если (!UserData)
62   Объявляет — EObjectFlags Flags = RF_Public /*| RF_Transactional*/;
64   Если ( Outer->GetClass()->IsChildOf<AActor>() )
67     Записывает в Outer значение static_cast<AActor*>(Outer)->GetRootComponent()
70   Записывает в UserData значение NewObject< UDatasmithAssetUserData >(Outer, NAME_None, Flags)
71   Вызывает AssetUserDataInterface->AddAssetUserData(UserData)
74 Возвращает UserData
```

<a id="sym-193234"></a>

## FDatasmithObjectTemplateUtils::FindOrCreateObjectTemplates

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithObjectTemplate.cpp, строка 77 · function

```
TMap<TSubclassOf<UDatasmithObjectTemplate>,TObjectPtr<UDatasmithObjectTemplate>> * FDatasmithObjectTemplateUtils::FindOrCreateObjectTemplates(UObject * Outer)
```

AST · строки 77–86

```
79 Ветка препроцессора — #if WITH_EDITORONLY_DATA
80   Если (UDatasmithAssetUserData* UserAssetData = FindOrCreateDatasmithUserData(Outer))
82     Возвращает &UserAssetData->ObjectTemplates
85 Возвращает nullptr
```

<a id="sym-193235"></a>

## UDatasmithObjectTemplate::Apply

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithObjectTemplate.cpp, строка 88 · function

```
void UDatasmithObjectTemplate::Apply(UObject * Destination,bool bForce)
```

AST · строки 88–96

```
90 Ветка препроцессора — #if WITH_EDITORONLY_DATA
91   Если (UObject* Object = UpdateObject(Destination, bForce))
93     Вызывает FDatasmithObjectTemplateUtils::SetObjectTemplate(Object, this)
```

<a id="sym-193236"></a>

## FDatasmithObjectTemplateUtils::GetObjectTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithObjectTemplate.cpp, строка 98 · function

```
UDatasmithObjectTemplate * FDatasmithObjectTemplateUtils::GetObjectTemplate(UObject * Outer,TSubclassOf<UDatasmithObjectTemplate> Subclass)
```

AST · строки 98–114

```
100 Ветка препроцессора — #if WITH_EDITORONLY_DATA
101   Объявляет — TMap< TSubclassOf< UDatasmithObjectTemplate >, TObjectPtr<UDatasmithObjectTemplate> >* ObjectTemplatesMap = FindOrCreateObjectTemplates(Outer);
103   Если (!ObjectTemplatesMap)
105     Возвращает nullptr
108   Объявляет — TObjectPtr<UDatasmithObjectTemplate>* ObjectTemplatePtr = ObjectTemplatesMap->Find(Subclass);
110   Возвращает ObjectTemplatePtr ? *ObjectTemplatePtr : nullptr
111   Ветка препроцессора — #else
112     Возвращает nullptr
```

<a id="sym-193237"></a>

## FDatasmithObjectTemplateUtils::SetObjectTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithObjectTemplate.cpp, строка 116 · function

```
void FDatasmithObjectTemplateUtils::SetObjectTemplate(UObject * Outer,UDatasmithObjectTemplate * ObjectTemplate)
```

AST · строки 116–133

```
118 Ветка препроцессора — #if WITH_EDITORONLY_DATA
119   Если (UDatasmithAssetUserData* UserData = FindOrCreateDatasmithUserData(Outer))
121     Объявляет — TMap< TSubclassOf< UDatasmithObjectTemplate >, TObjectPtr<UDatasmithObjectTemplate> >& ObjectTemplatesMap = UserData->ObjectTemplates;
122     Записывает в ObjectTemplatesMap.FindOrAdd(ObjectTemplate->GetClass()) значение ObjectTemplate
123     Вызывает ObjectTemplate->SetFlags(RF_Public)
125     Если (ObjectTemplate->GetOuter() != UserData)
129       Вызывает ObjectTemplate->Rename(nullptr, UserData, REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
```

<a id="sym-193238"></a>

## FDatasmithObjectTemplateUtils::ThreeWaySetMerge

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithObjectTemplate.cpp, строка 135 · function

```
TSet<FName> FDatasmithObjectTemplateUtils::ThreeWaySetMerge(const TSet<FName> & OldSet,const TSet<FName> & CurrentSet,const TSet<FName> & NewSet)
```

AST · строки 135–140

```
137 Объявляет — TSet<FName> UserRemoved = OldSet.Difference(CurrentSet);
138 Объявляет — TSet<FName> UserAdded = CurrentSet.Difference(OldSet);
139 Возвращает NewSet.Union(UserAdded).Difference(UserRemoved)
```

<a id="sym-193239"></a>

## FDatasmithObjectTemplateUtils::SetsEquals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithObjectTemplate.cpp, строка 142 · function

```
bool FDatasmithObjectTemplateUtils::SetsEquals(const TSet<FName> & Left,const TSet<FName> & Right)
```

AST · строки 142–145

```
144 Возвращает Left.Num() == Right.Num() && Left.Includes(Right)
```

<a id="sym-193240"></a>

## UDatasmithObjectTemplate::GetDifference

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithObjectTemplate.cpp, строка 147 · function

```
UDatasmithObjectTemplate * UDatasmithObjectTemplate::GetDifference(UObject * Destination,UDatasmithObjectTemplate * SourceTemplate)
```

AST · строки 147–173

```
150 Объявляет — TStrongObjectPtr< UDatasmithObjectTemplate > DestinationTemplate{ NewObject< UDatasmithObjectTemplate >(GetTransientPackage(), SourceTemplate->GetClass()) };
151 Вызывает DestinationTemplate->Load(Destination)
153 Если ( !SourceTemplate->HasSameBase(DestinationTemplate.Get()) )
156   Объявляет — UDatasmithObjectTemplate* DiffTemplate = NewObject< UDatasmithObjectTemplate >(GetTransientPackage(), SourceTemplate->GetClass());
157   Вызывает DiffTemplate->LoadRebase(Destination, SourceTemplate, true)
159   Возвращает DiffTemplate
163 Вызывает SourceTemplate->UpdateObject(Destination)
166 Объявляет — UDatasmithObjectTemplate* DiffTemplate = NewObject< UDatasmithObjectTemplate >(GetTransientPackage(), SourceTemplate->GetClass());
167 Вызывает DiffTemplate->Load(Destination)
170 Вызывает DestinationTemplate->UpdateObject(Destination, true)
172 Возвращает DiffTemplate
```

<a id="sym-193241"></a>

## UDatasmithPointLightComponentTemplate::UDatasmithPointLightComponentTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithPointLightComponentTemplate.cpp, строка 9 · function

```
UDatasmithPointLightComponentTemplate::UDatasmithPointLightComponentTemplate()
```

AST · строки 9–12

```
11 Вызывает UDatasmithPointLightComponentTemplate::Load( UPointLightComponent::StaticClass()->GetDefaultObject() )
```

<a id="sym-193242"></a>

## UDatasmithPointLightComponentTemplate::UpdateObject

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithPointLightComponentTemplate.cpp, строка 14 · function

```
UObject * UDatasmithPointLightComponentTemplate::UpdateObject(UObject * Destination,bool bForce)
```

AST · строки 14–33

```
16 Объявляет — UPointLightComponent* PointLightComponent = Cast< UPointLightComponent >( Destination );
18 Если ( !PointLightComponent )
20   Возвращает nullptr
22 Ветка препроцессора — #if WITH_EDITORONLY_DATA
24   Объявляет — UDatasmithPointLightComponentTemplate* PreviousTemplate = !bForce ? FDatasmithObjectTemplateUtils::GetObjectTemplate< UDatasmithPointLightComponentTemplate >( Destination ) : nullptr;
26   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( IntensityUnits, PointLightComponent, PreviousTemplate )
27   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( SourceRadius, PointLightComponent, PreviousTemplate )
28   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( SourceLength, PointLightComponent, PreviousTemplate )
29   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( AttenuationRadius, PointLightComponent, PreviousTemplate )
32 Возвращает Destination
```

<a id="sym-193243"></a>

## UDatasmithPointLightComponentTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithPointLightComponentTemplate.cpp, строка 35 · function

```
void UDatasmithPointLightComponentTemplate::Load(const UObject * Source)
```

AST · строки 35–50

```
37 Ветка препроцессора — #if WITH_EDITORONLY_DATA
38   Объявляет — const UPointLightComponent* PointLightComponent = Cast< UPointLightComponent >( Source );
40   Если ( !PointLightComponent )
42     Завершает вызов без значения
45   Записывает в IntensityUnits значение PointLightComponent->IntensityUnits
46   Записывает в SourceRadius значение PointLightComponent->SourceRadius
47   Записывает в SourceLength значение PointLightComponent->SourceLength
48   Записывает в AttenuationRadius значение PointLightComponent->AttenuationRadius
```

<a id="sym-193244"></a>

## UDatasmithPointLightComponentTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithPointLightComponentTemplate.cpp, строка 52 · function

```
bool UDatasmithPointLightComponentTemplate::Equals(const UDatasmithObjectTemplate * Other) const
```

AST · строки 52–67

```
54 Объявляет — const UDatasmithPointLightComponentTemplate* TypedOther = Cast< UDatasmithPointLightComponentTemplate >( Other );
56 Если ( !TypedOther )
58   Возвращает false
61 Объявляет — bool bEquals = IntensityUnits == TypedOther->IntensityUnits;
62 Записывает в bEquals значение bEquals && FMath::IsNearlyEqual( SourceRadius, TypedOther->SourceRadius )
63 Записывает в bEquals значение bEquals && FMath::IsNearlyEqual( SourceLength, TypedOther->SourceLength )
64 Записывает в bEquals значение bEquals && FMath::IsNearlyEqual( AttenuationRadius, TypedOther->AttenuationRadius )
66 Возвращает bEquals
```

<a id="sym-193245"></a>

## UDatasmithPostProcessVolumeTemplate::UpdateObject

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithPostProcessVolumeTemplate.cpp, строка 11 · function

```
UObject * UDatasmithPostProcessVolumeTemplate::UpdateObject(UObject * Destination,bool bForce)
```

AST · строки 11–30

```
13 Объявляет — APostProcessVolume* PostProcessVolume = UDatasmithActorTemplate::GetActor< APostProcessVolume >( Destination );
15 Если ( !PostProcessVolume )
17   Возвращает nullptr
20 Ветка препроцессора — #if WITH_EDITORONLY_DATA
21   Объявляет — UDatasmithPostProcessVolumeTemplate* PreviousTemplate = !bForce ? FDatasmithObjectTemplateUtils::GetObjectTemplate< UDatasmithPostProcessVolumeTemplate >( Destination ) : nullptr;
23   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( bEnabled, PostProcessVolume, PreviousTemplate )
24   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( bUnbound, PostProcessVolume, PreviousTemplate )
26   Вызывает Settings.Apply( &PostProcessVolume->Settings, PreviousTemplate ? &PreviousTemplate->Settings : nullptr )
29 Возвращает PostProcessVolume->GetRootComponent()
```

<a id="sym-193246"></a>

## UDatasmithPostProcessVolumeTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithPostProcessVolumeTemplate.cpp, строка 32 · function

```
void UDatasmithPostProcessVolumeTemplate::Load(const UObject * Source)
```

AST · строки 32–46

```
34 Ветка препроцессора — #if WITH_EDITORONLY_DATA
35   Объявляет — const APostProcessVolume* PostProcessVolume = UDatasmithActorTemplate::GetActor< const APostProcessVolume >( Source );
36   Если ( !PostProcessVolume )
38     Завершает вызов без значения
41   Записывает в bEnabled значение PostProcessVolume->bEnabled
42   Записывает в bUnbound значение PostProcessVolume->bUnbound
44   Вызывает Settings.Load( PostProcessVolume->Settings )
```

<a id="sym-193247"></a>

## UDatasmithPostProcessVolumeTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithPostProcessVolumeTemplate.cpp, строка 48 · function

```
bool UDatasmithPostProcessVolumeTemplate::Equals(const UDatasmithObjectTemplate * Other) const
```

AST · строки 48–62

```
50 Объявляет — const UDatasmithPostProcessVolumeTemplate* TypedOther = Cast< UDatasmithPostProcessVolumeTemplate >( Other );
52 Если ( !TypedOther )
54   Возвращает false
57 Объявляет — bool bEquals = ( bEnabled == TypedOther->bEnabled );
58 Записывает в bEquals значение bEquals && ( bUnbound == TypedOther->bUnbound )
59 Записывает в bEquals значение bEquals && Settings.Equals( TypedOther->Settings )
61 Возвращает bEquals
```

<a id="sym-193248"></a>

## __anon8aa100440111::AreTransformsEqual

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithSceneComponentTemplate.cpp, строка 15 · function

```
bool __anon8aa100440111::AreTransformsEqual(const FTransform & A,const FTransform & B)
```

AST · строки 15–18

```
17 Возвращает A.TranslationEquals( B, THRESH_POINTS_ARE_NEAR ) && A.RotationEquals( B, KINDA_SMALL_NUMBER) && A.Scale3DEquals( B, KINDA_SMALL_NUMBER )
```

<a id="sym-193249"></a>

## UDatasmithSceneComponentTemplate::UpdateObject

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithSceneComponentTemplate.cpp, строка 21 · function

```
UObject * UDatasmithSceneComponentTemplate::UpdateObject(UObject * Destination,bool bForce)
```

AST · строки 21–122

```
23 Объявляет — USceneComponent* SceneComponent = Cast< USceneComponent >( Destination );
25 Если ( !SceneComponent )
27   Возвращает nullptr
30 Ветка препроцессора — #if WITH_EDITORONLY_DATA
31   Объявляет — UDatasmithSceneComponentTemplate* PreviousTemplate = !bForce ? FDatasmithObjectTemplateUtils::GetObjectTemplate< UDatasmithSceneComponentTemplate >( Destination ) : nullptr;
33   Если ( !PreviousTemplate || PreviousTemplate->Mobility == SceneComponent->Mobility )
36     Объявляет — EComponentMobility::Type TargetMobility = Mobility;
37     Если (AttachParent)
39       Записывает в TargetMobility значение (EComponentMobility::Type) FMath::Max((uint8)Mobility, (uint8)AttachParent->Mobility)
42     Вызывает SceneComponent->SetMobility( TargetMobility )
45   Если ( !PreviousTemplate || PreviousTemplate->bVisible == SceneComponent->GetVisibleFlag() )
47     Вызывает SceneComponent->SetVisibility( bVisible )
50   Если ( UPrimitiveComponent* PrimComponent = Cast< UPrimitiveComponent >( SceneComponent ) )
52     Если ( !PreviousTemplate || PreviousTemplate->bCastShadow == PrimComponent->CastShadow )
54       Вызывает PrimComponent->SetCastShadow( bCastShadow )
58   Объявляет — const ULevel* SceneComponentLevel = SceneComponent->GetComponentLevel();
59   Объявляет — bool bCanAttach = ( AttachParent && AttachParent->GetComponentLevel() == SceneComponentLevel );
60   Обновляет bCanAttach операцией |= с ( !AttachParent && ( SceneComponentLevel == nullptr || SceneComponentLevel->OwningWorld == Destination->GetWorld() ) )
62   Если ( !PreviousTemplate || PreviousTemplate->AttachParent == SceneComponent->GetAttachParent() )
64     Объявляет — FAttachmentTransformRules AttachmentTransformRules = FAttachmentTransformRules::KeepRelativeTransform;
69     Объявляет — const bool bLostItsParent = PreviousTemplate && PreviousTemplate->AttachParent == nullptr;
71     Если ( bLostItsParent )
73       Записывает в AttachmentTransformRules значение FAttachmentTransformRules::KeepWorldTransform
76     Если ( bCanAttach )
78       Если ( AttachParent )
80         Вызывает SceneComponent->AttachToComponent( AttachParent.Get(), AttachmentTransformRules )
84       Иначе
84         Если ( AActor* ParentActor = SceneComponent->GetTypedOuter< AActor >() )
86           Вызывает SceneComponent->DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
91   Если ( !PreviousTemplate || AreTransformsEqual( PreviousTemplate->RelativeTransform, SceneComponent->GetRelativeTransform() ) )
93     Если ( bCanAttach )
95       Вызывает SceneComponent->SetRelativeTransform( RelativeTransform )
97     Иначе
100       Объявляет — FTransform WorldTransform = RelativeTransform;
102       Если ( AttachParent )
104         Обновляет WorldTransform операцией *= с AttachParent->GetComponentTransform()
107       Вызывает SceneComponent->SetRelativeTransform( WorldTransform )
111   Если ( !PreviousTemplate )
113     Записывает в SceneComponent->ComponentTags значение Tags.Array()
115   Иначе
117     Записывает в SceneComponent->ComponentTags значение FDatasmithObjectTemplateUtils::ThreeWaySetMerge(PreviousTemplate->Tags, TSet<FName>(SceneComponent->ComponentTags), Tags).Array()
121 Возвращает Destination
```

<a id="sym-193250"></a>

## UDatasmithSceneComponentTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithSceneComponentTemplate.cpp, строка 124 · function

```
void UDatasmithSceneComponentTemplate::Load(const UObject * Source)
```

AST · строки 124–143

```
126 Ветка препроцессора — #if WITH_EDITORONLY_DATA
127   Объявляет — const USceneComponent* SceneComponent = Cast< USceneComponent >( Source );
129   Если ( !SceneComponent )
131     Завершает вызов без значения
134   Записывает в RelativeTransform значение SceneComponent->GetRelativeTransform()
135   Записывает в Mobility значение SceneComponent->Mobility
136   Записывает в bVisible значение SceneComponent->GetVisibleFlag()
137   Записывает в AttachParent значение SceneComponent->GetAttachParent()
138   Записывает в Tags значение TSet<FName>(SceneComponent->ComponentTags)
140   Объявляет — const UPrimitiveComponent* PrimComponent = Cast< const UPrimitiveComponent >( SceneComponent );
141   Записывает в bCastShadow значение PrimComponent ? PrimComponent->CastShadow : true
```

<a id="sym-193251"></a>

## UDatasmithSceneComponentTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithSceneComponentTemplate.cpp, строка 145 · function

```
bool UDatasmithSceneComponentTemplate::Equals(const UDatasmithObjectTemplate * Other) const
```

AST · строки 145–162

```
147 Объявляет — const UDatasmithSceneComponentTemplate* TypedOther = Cast< UDatasmithSceneComponentTemplate >( Other );
149 Если ( !TypedOther )
151   Возвращает false
154 Объявляет — bool bEquals = AreTransformsEqual( RelativeTransform, TypedOther->RelativeTransform );
155 Записывает в bEquals значение bEquals && ( Mobility == TypedOther->Mobility )
156 Записывает в bEquals значение bEquals && ( bVisible == TypedOther->bVisible )
157 Записывает в bEquals значение bEquals && ( bCastShadow == TypedOther->bCastShadow )
158 Записывает в bEquals значение bEquals && ( AttachParent == TypedOther->AttachParent )
159 Записывает в bEquals значение bEquals && FDatasmithObjectTemplateUtils::SetsEquals(Tags, TypedOther->Tags)
161 Возвращает bEquals
```

<a id="sym-193252"></a>

## UDatasmithSkyLightComponentTemplate::UDatasmithSkyLightComponentTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithSkyLightComponentTemplate.cpp, строка 7 · function

```
UDatasmithSkyLightComponentTemplate::UDatasmithSkyLightComponentTemplate()
```

AST · строки 7–10

```
9 Вызывает UDatasmithSkyLightComponentTemplate::Load( USkyLightComponent::StaticClass()->GetDefaultObject() )
```

<a id="sym-193253"></a>

## UDatasmithSkyLightComponentTemplate::UpdateObject

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithSkyLightComponentTemplate.cpp, строка 12 · function

```
UObject * UDatasmithSkyLightComponentTemplate::UpdateObject(UObject * Destination,bool bForce)
```

AST · строки 12–30

```
14 Объявляет — USkyLightComponent* SkyLightComponent = Cast< USkyLightComponent >( Destination );
16 Если ( !SkyLightComponent )
18   Возвращает nullptr
21 Ветка препроцессора — #if WITH_EDITORONLY_DATA
22   Объявляет — UDatasmithSkyLightComponentTemplate* PreviousTemplate = !bForce ? FDatasmithObjectTemplateUtils::GetObjectTemplate< UDatasmithSkyLightComponentTemplate >( Destination ) : nullptr;
24   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( SourceType, SkyLightComponent, PreviousTemplate )
25   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( CubemapResolution, SkyLightComponent, PreviousTemplate )
26   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( Cubemap, SkyLightComponent, PreviousTemplate )
29 Возвращает Destination
```

<a id="sym-193254"></a>

## UDatasmithSkyLightComponentTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithSkyLightComponentTemplate.cpp, строка 32 · function

```
void UDatasmithSkyLightComponentTemplate::Load(const UObject * Source)
```

AST · строки 32–46

```
34 Ветка препроцессора — #if WITH_EDITORONLY_DATA
35   Объявляет — const USkyLightComponent* SkyLightComponent = Cast< USkyLightComponent >( Source );
37   Если ( !SkyLightComponent )
39     Завершает вызов без значения
42   Записывает в SourceType значение SkyLightComponent->SourceType
43   Записывает в CubemapResolution значение SkyLightComponent->CubemapResolution
44   Записывает в Cubemap значение SkyLightComponent->Cubemap
```

<a id="sym-193255"></a>

## UDatasmithSkyLightComponentTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithSkyLightComponentTemplate.cpp, строка 48 · function

```
bool UDatasmithSkyLightComponentTemplate::Equals(const UDatasmithObjectTemplate * Other) const
```

AST · строки 48–62

```
50 Объявляет — const UDatasmithSkyLightComponentTemplate* TypedOther = Cast< UDatasmithSkyLightComponentTemplate >( Other );
52 Если ( !TypedOther )
54   Возвращает false
57 Объявляет — bool bEquals = SourceType == TypedOther->SourceType;
58 Записывает в bEquals значение bEquals && ( CubemapResolution == TypedOther->CubemapResolution )
59 Записывает в bEquals значение bEquals && ( Cubemap == TypedOther->Cubemap )
61 Возвращает bEquals
```

<a id="sym-193256"></a>

## UDatasmithSpotLightComponentTemplate::UDatasmithSpotLightComponentTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithSpotLightComponentTemplate.cpp, строка 9 · function

```
UDatasmithSpotLightComponentTemplate::UDatasmithSpotLightComponentTemplate()
```

AST · строки 9–12

```
11 Вызывает UDatasmithSpotLightComponentTemplate::Load( USpotLightComponent::StaticClass()->GetDefaultObject() )
```

<a id="sym-193257"></a>

## UDatasmithSpotLightComponentTemplate::UpdateObject

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithSpotLightComponentTemplate.cpp, строка 14 · function

```
UObject * UDatasmithSpotLightComponentTemplate::UpdateObject(UObject * Destination,bool bForce)
```

AST · строки 14–31

```
16 Объявляет — USpotLightComponent* SpotLightComponent = Cast< USpotLightComponent >( Destination );
18 Если ( !SpotLightComponent )
20   Возвращает nullptr
23 Ветка препроцессора — #if WITH_EDITORONLY_DATA
24   Объявляет — UDatasmithSpotLightComponentTemplate* PreviousTemplate = !bForce ? FDatasmithObjectTemplateUtils::GetObjectTemplate< UDatasmithSpotLightComponentTemplate >( Destination ) : nullptr;
26   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( InnerConeAngle, SpotLightComponent, PreviousTemplate )
27   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( OuterConeAngle, SpotLightComponent, PreviousTemplate )
30 Возвращает Destination
```

<a id="sym-193258"></a>

## UDatasmithSpotLightComponentTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithSpotLightComponentTemplate.cpp, строка 33 · function

```
void UDatasmithSpotLightComponentTemplate::Load(const UObject * Source)
```

AST · строки 33–46

```
35 Ветка препроцессора — #if WITH_EDITORONLY_DATA
36   Объявляет — const USpotLightComponent* SpotLightComponent = Cast< USpotLightComponent >( Source );
38   Если ( !SpotLightComponent )
40     Завершает вызов без значения
43   Записывает в InnerConeAngle значение SpotLightComponent->InnerConeAngle
44   Записывает в OuterConeAngle значение SpotLightComponent->OuterConeAngle
```

<a id="sym-193259"></a>

## UDatasmithSpotLightComponentTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithSpotLightComponentTemplate.cpp, строка 48 · function

```
bool UDatasmithSpotLightComponentTemplate::Equals(const UDatasmithObjectTemplate * Other) const
```

AST · строки 48–61

```
50 Объявляет — const UDatasmithSpotLightComponentTemplate* TypedOther = Cast< UDatasmithSpotLightComponentTemplate >( Other );
52 Если ( !TypedOther )
54   Возвращает false
57 Объявляет — bool bEquals = FMath::IsNearlyEqual( InnerConeAngle, TypedOther->InnerConeAngle );
58 Записывает в bEquals значение bEquals && FMath::IsNearlyEqual( OuterConeAngle, TypedOther->OuterConeAngle )
60 Возвращает bEquals
```

<a id="sym-193260"></a>

## UDatasmithStaticMeshComponentTemplate::UpdateObject

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithStaticMeshComponentTemplate.cpp, строка 9 · function

```
UObject * UDatasmithStaticMeshComponentTemplate::UpdateObject(UObject * Destination,bool bForce)
```

AST · строки 9–72

```
11 Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast< UStaticMeshComponent >( Destination );
13 Если ( !StaticMeshComponent )
15   Возвращает nullptr
18 Ветка препроцессора — #if WITH_EDITORONLY_DATA
19   Объявляет — UDatasmithStaticMeshComponentTemplate* PreviousStaticMeshTemplate = !bForce ? FDatasmithObjectTemplateUtils::GetObjectTemplate< UDatasmithStaticMeshComponentTemplate >( Destination ) : nullptr;
21   Если ( !PreviousStaticMeshTemplate || PreviousStaticMeshTemplate->StaticMesh == StaticMeshComponent->GetStaticMesh() )
23     Вызывает StaticMeshComponent->SetStaticMesh( StaticMesh )
26   Если ( !PreviousStaticMeshTemplate )
28     Вызывает StaticMeshComponent->OverrideMaterials.Empty( OverrideMaterials.Num() )
31   Цикл — for ( int32 MaterialIndex = 0; MaterialIndex < OverrideMaterials.Num(); ++MaterialIndex )
33     Объявляет — UMaterialInterface* CurrentOverrideOnComponent = nullptr;
34     Если ( StaticMeshComponent->OverrideMaterials.IsValidIndex( MaterialIndex ) )
36       Записывает в CurrentOverrideOnComponent значение StaticMeshComponent->OverrideMaterials[ MaterialIndex ]
39     Объявляет — UMaterialInterface* PreviousTemplateOverride = nullptr;
40     Если ( PreviousStaticMeshTemplate && PreviousStaticMeshTemplate->OverrideMaterials.IsValidIndex( MaterialIndex ) )
42       Записывает в PreviousTemplateOverride значение PreviousStaticMeshTemplate->OverrideMaterials[ MaterialIndex ]
45     Объявляет — UMaterialInterface* NewTemplateOverride = OverrideMaterials[ MaterialIndex ];
49     Если ( PreviousTemplateOverride == CurrentOverrideOnComponent )
51       Вызывает StaticMeshComponent->SetMaterial( MaterialIndex, NewTemplateOverride )
56   Если ( PreviousStaticMeshTemplate )
58     Цикл — for ( int32 MaterialIndexToRemove = PreviousStaticMeshTemplate->OverrideMaterials.Num() - 1; MaterialIndexToRemove >= OverrideMaterials.Num(); --MaterialIndexToRemove )
60       Если ( StaticMeshComponent->OverrideMaterials.IsValidIndex( MaterialIndexToRemove ) && StaticMeshComponent->OverrideMaterials[MaterialIndexToRemove] == PreviousStaticMeshTemplate->OverrideMaterials[MaterialIndexToRemove] )
63         Вызывает StaticMeshComponent->OverrideMaterials.RemoveAt( MaterialIndexToRemove )
68   Вызывает StaticMeshComponent->MarkRenderStateDirty()
71 Возвращает Destination
```

<a id="sym-193261"></a>

## UDatasmithStaticMeshComponentTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithStaticMeshComponentTemplate.cpp, строка 74 · function

```
void UDatasmithStaticMeshComponentTemplate::Load(const UObject * Source)
```

AST · строки 74–87

```
76 Ветка препроцессора — #if WITH_EDITORONLY_DATA
77   Объявляет — const UStaticMeshComponent* SourceComponent = Cast< UStaticMeshComponent >( Source );
79   Если ( !SourceComponent )
81     Завершает вызов без значения
84   Записывает в StaticMesh значение SourceComponent->GetStaticMesh()
85   Записывает в OverrideMaterials значение SourceComponent->OverrideMaterials
```

<a id="sym-193262"></a>

## UDatasmithStaticMeshComponentTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithStaticMeshComponentTemplate.cpp, строка 89 · function

```
bool UDatasmithStaticMeshComponentTemplate::Equals(const UDatasmithObjectTemplate * Other) const
```

AST · строки 89–102

```
91 Объявляет — const UDatasmithStaticMeshComponentTemplate* TypedOther = Cast< UDatasmithStaticMeshComponentTemplate >( Other );
93 Если ( !TypedOther )
95   Возвращает false
98 Объявляет — bool bEquals = StaticMesh == TypedOther->StaticMesh;
99 Записывает в bEquals значение bEquals && ( OverrideMaterials == TypedOther->OverrideMaterials )
101 Возвращает bEquals
```

<a id="sym-193263"></a>

## FDatasmithMeshBuildSettingsTemplate::FDatasmithMeshBuildSettingsTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithStaticMeshTemplate.cpp, строка 14 · function

```
FDatasmithMeshBuildSettingsTemplate::FDatasmithMeshBuildSettingsTemplate()
```

AST · строки 14–17

```
16 Вызывает Load ( FMeshBuildSettings() )
```

<a id="sym-193264"></a>

## FDatasmithMeshBuildSettingsTemplate::Apply

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithStaticMeshTemplate.cpp, строка 19 · function

```
void FDatasmithMeshBuildSettingsTemplate::Apply(FMeshBuildSettings * Destination,FDatasmithMeshBuildSettingsTemplate * PreviousTemplate)
```

AST · строки 19–42

```
21 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( bUseMikkTSpace, Destination, PreviousTemplate )
25 Записывает в Destination->bRecomputeNormals значение PreviousTemplate ? PreviousTemplate->bRecomputeNormals | bRecomputeNormals : bRecomputeNormals
27 Записывает в Destination->bRecomputeTangents значение PreviousTemplate ? PreviousTemplate->bRecomputeTangents | bRecomputeTangents : bRecomputeTangents
29 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( bRemoveDegenerates, Destination, PreviousTemplate )
31 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( bUseHighPrecisionTangentBasis, Destination, PreviousTemplate )
33 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( bUseFullPrecisionUVs, Destination, PreviousTemplate )
35 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( bGenerateLightmapUVs, Destination, PreviousTemplate )
37 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( MinLightmapResolution, Destination, PreviousTemplate )
39 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( SrcLightmapIndex, Destination, PreviousTemplate )
41 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( DstLightmapIndex, Destination, PreviousTemplate )
```

<a id="sym-193265"></a>

## FDatasmithMeshBuildSettingsTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithStaticMeshTemplate.cpp, строка 44 · function

```
void FDatasmithMeshBuildSettingsTemplate::Load(const FMeshBuildSettings & Source)
```

AST · строки 44–56

```
46 Записывает в bUseMikkTSpace значение Source.bUseMikkTSpace
47 Записывает в bRecomputeNormals значение Source.bRecomputeNormals
48 Записывает в bRecomputeTangents значение Source.bRecomputeTangents
49 Записывает в bRemoveDegenerates значение Source.bRemoveDegenerates
50 Записывает в bUseHighPrecisionTangentBasis значение Source.bUseHighPrecisionTangentBasis
51 Записывает в bUseFullPrecisionUVs значение Source.bUseFullPrecisionUVs
52 Записывает в bGenerateLightmapUVs значение Source.bGenerateLightmapUVs
53 Записывает в MinLightmapResolution значение Source.MinLightmapResolution
54 Записывает в SrcLightmapIndex значение Source.SrcLightmapIndex
55 Записывает в DstLightmapIndex значение Source.DstLightmapIndex
```

<a id="sym-193266"></a>

## FDatasmithMeshBuildSettingsTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithStaticMeshTemplate.cpp, строка 58 · function

```
bool FDatasmithMeshBuildSettingsTemplate::Equals(const FDatasmithMeshBuildSettingsTemplate & Other) const
```

AST · строки 58–72

```
60 Объявляет — bool bEquals = bUseMikkTSpace == Other.bUseMikkTSpace;
61 Записывает в bEquals значение bEquals && ( bRecomputeNormals == Other.bRecomputeNormals )
62 Записывает в bEquals значение bEquals && ( bRecomputeTangents == Other.bRecomputeTangents )
63 Записывает в bEquals значение bEquals && ( bRemoveDegenerates == Other.bRemoveDegenerates )
64 Записывает в bEquals значение bEquals && ( bUseHighPrecisionTangentBasis == Other.bUseHighPrecisionTangentBasis )
65 Записывает в bEquals значение bEquals && ( bUseFullPrecisionUVs == Other.bUseFullPrecisionUVs )
66 Записывает в bEquals значение bEquals && ( bGenerateLightmapUVs == Other.bGenerateLightmapUVs )
67 Записывает в bEquals значение bEquals && ( MinLightmapResolution == Other.MinLightmapResolution )
68 Записывает в bEquals значение bEquals && ( SrcLightmapIndex == Other.SrcLightmapIndex )
69 Записывает в bEquals значение bEquals && ( DstLightmapIndex == Other.DstLightmapIndex )
71 Возвращает bEquals
```

<a id="sym-193267"></a>

## FDatasmithStaticMaterialTemplate::FDatasmithStaticMaterialTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithStaticMeshTemplate.cpp, строка 74 · function

```
FDatasmithStaticMaterialTemplate::FDatasmithStaticMaterialTemplate()
```

AST · строки 74–77

```
76 Вызывает Load( FStaticMaterial() )
```

<a id="sym-193268"></a>

## FDatasmithStaticMaterialTemplate::Apply

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithStaticMeshTemplate.cpp, строка 79 · function

```
void FDatasmithStaticMaterialTemplate::Apply(FStaticMaterial * Destination,FDatasmithStaticMaterialTemplate * PreviousTemplate)
```

AST · строки 79–85

```
81 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( MaterialSlotName, Destination, PreviousTemplate )
82 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( MaterialInterface, Destination, PreviousTemplate )
84 Записывает в Destination->ImportedMaterialSlotName значение MaterialSlotName
```

<a id="sym-193269"></a>

## FDatasmithStaticMaterialTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithStaticMeshTemplate.cpp, строка 87 · function

```
void FDatasmithStaticMaterialTemplate::Load(const FStaticMaterial & Source)
```

AST · строки 87–91

```
89 Записывает в MaterialSlotName значение Source.MaterialSlotName
90 Записывает в MaterialInterface значение Source.MaterialInterface
```

<a id="sym-193270"></a>

## FDatasmithStaticMaterialTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithStaticMeshTemplate.cpp, строка 93 · function

```
bool FDatasmithStaticMaterialTemplate::Equals(const FDatasmithStaticMaterialTemplate & Other) const
```

AST · строки 93–99

```
95 Объявляет — bool bEquals = MaterialSlotName == Other.MaterialSlotName;
96 Записывает в bEquals значение bEquals && ( MaterialInterface == Other.MaterialInterface )
98 Возвращает bEquals
```

<a id="sym-193271"></a>

## FDatasmithMeshSectionInfoTemplate::FDatasmithMeshSectionInfoTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithStaticMeshTemplate.cpp, строка 101 · function

```
FDatasmithMeshSectionInfoTemplate::FDatasmithMeshSectionInfoTemplate()
```

AST · строки 101–104

```
103 Вызывает Load( FMeshSectionInfo() )
```

<a id="sym-193272"></a>

## FDatasmithMeshSectionInfoTemplate::Apply

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithStaticMeshTemplate.cpp, строка 106 · function

```
void FDatasmithMeshSectionInfoTemplate::Apply(FMeshSectionInfo * Destination,FDatasmithMeshSectionInfoTemplate * PreviousTemplate)
```

Передаёт управление DATASMITHOBJECTTEMPLATE_CONDITIONALSET с аргументами  MaterialIndex, Destination, PreviousTemplate . Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET( MaterialIndex, Destination, PreviousTemplate )
```

<a id="sym-193273"></a>

## FDatasmithMeshSectionInfoTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithStaticMeshTemplate.cpp, строка 111 · function

```
void FDatasmithMeshSectionInfoTemplate::Load(const FMeshSectionInfo & Source)
```

Выполняет присваивание MaterialIndex из Source.MaterialIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–114

```
113 Записывает в MaterialIndex значение Source.MaterialIndex
```

<a id="sym-193274"></a>

## FDatasmithMeshSectionInfoTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithStaticMeshTemplate.cpp, строка 116 · function

```
bool FDatasmithMeshSectionInfoTemplate::Equals(const FDatasmithMeshSectionInfoTemplate & Other) const
```

Результат определяет оператор == для левого операнда MaterialIndex и правого операнда Other.MaterialIndex.

AST · строки 116–119

```
118 Возвращает MaterialIndex == Other.MaterialIndex
```

<a id="sym-193275"></a>

## FDatasmithMeshSectionInfoMapTemplate::Apply

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithStaticMeshTemplate.cpp, строка 121 · function

```
void FDatasmithMeshSectionInfoMapTemplate::Apply(FMeshSectionInfoMap * Destination,FDatasmithMeshSectionInfoMapTemplate * PreviousTemplate)
```

AST · строки 121–137

```
123 Цикл — for ( auto It = Map.CreateIterator(); It; ++It )
125   Объявляет — FMeshSectionInfo* SectionInfo = Destination->Map.Find( It->Key );
126   Если ( !SectionInfo )
129     Записывает в SectionInfo значение &Destination->Map.Add( It->Key )
130     Вызывает It->Value.Apply(SectionInfo, nullptr)
132   Иначе
134     Вызывает It->Value.Apply(SectionInfo, PreviousTemplate ? PreviousTemplate->Map.Find(It->Key) : nullptr)
```

<a id="sym-193276"></a>

## FDatasmithMeshSectionInfoMapTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithStaticMeshTemplate.cpp, строка 139 · function

```
void FDatasmithMeshSectionInfoMapTemplate::Load(const FMeshSectionInfoMap & Source)
```

AST · строки 139–150

```
141 Вызывает Map.Empty()
143 Цикл — for ( auto It = Source.Map.CreateConstIterator(); It; ++It )
145   Объявляет — FDatasmithMeshSectionInfoTemplate MeshSectionInfoTemplate;
146   Вызывает MeshSectionInfoTemplate.Load( It->Value )
148   Вызывает Map.Add( It->Key, MoveTemp( MeshSectionInfoTemplate ) )
```

<a id="sym-193277"></a>

## FDatasmithMeshSectionInfoMapTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithStaticMeshTemplate.cpp, строка 152 · function

```
bool FDatasmithMeshSectionInfoMapTemplate::Equals(const FDatasmithMeshSectionInfoMapTemplate & Other) const
```

AST · строки 152–175

```
154 Объявляет — bool bEquals = ( Map.Num() == Other.Map.Num() );
156 Если ( bEquals )
158   Перебор — for ( const auto& It : Map )
160     Записывает в bEquals значение bEquals && ( Other.Map.Contains( It.Key ) )
162     Если ( bEquals )
164       Записывает в bEquals значение bEquals && It.Value.Equals( *Other.Map.Find( It.Key ) )
167     Если ( !bEquals )
169       Выходит из ближайшего цикла или switch — break;
174 Возвращает bEquals
```

<a id="sym-193278"></a>

## UDatasmithStaticMeshTemplate::UpdateObject

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithStaticMeshTemplate.cpp, строка 177 · function

```
UObject * UDatasmithStaticMeshTemplate::UpdateObject(UObject * Destination,bool bForce)
```

AST · строки 177–298

```
179 Объявляет — UStaticMesh* StaticMesh = Cast< UStaticMesh >( Destination );
181 Если ( !StaticMesh )
183   Возвращает nullptr
186 Ветка препроцессора — #if WITH_EDITORONLY_DATA
187   Объявляет — UDatasmithStaticMeshTemplate* PreviousStaticMeshTemplate = !bForce ? FDatasmithObjectTemplateUtils::GetObjectTemplate< UDatasmithStaticMeshTemplate >( StaticMesh ) : nullptr;
189   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET_ACCESSORS( LightMapCoordinateIndex, StaticMesh, PreviousStaticMeshTemplate )
191   Вызывает DATASMITHOBJECTTEMPLATE_CONDITIONALSET_ACCESSORS( LightMapResolution, StaticMesh, PreviousStaticMeshTemplate )
194   Объявляет — bool bResetSectionInfoMap = false;
195   Если ( PreviousStaticMeshTemplate )
198     Записывает в bResetSectionInfoMap значение PreviousStaticMeshTemplate->SectionInfoMap.Map.Num() != StaticMesh->GetSectionInfoMap().Map.Num()
201   Вызывает SectionInfoMap.Apply(&StaticMesh->GetSectionInfoMap(), !bResetSectionInfoMap && PreviousStaticMeshTemplate ? &PreviousStaticMeshTemplate->SectionInfoMap : nullptr)
204   Цикл — for ( int32 SourceModelIndex = 0; SourceModelIndex < BuildSettings.Num(); ++SourceModelIndex )
206     Если ( !StaticMesh->IsSourceModelValid( SourceModelIndex ) )
208       Переходит к следующей итерации — continue;
211     Объявляет — FStaticMeshSourceModel& SourceModel = StaticMesh->GetSourceModel( SourceModelIndex );
213     Объявляет — FDatasmithMeshBuildSettingsTemplate* PreviousBuildSettingsTemplate = nullptr;
215     Если ( PreviousStaticMeshTemplate && PreviousStaticMeshTemplate->BuildSettings.IsValidIndex( SourceModelIndex ) )
217       Записывает в PreviousBuildSettingsTemplate значение &PreviousStaticMeshTemplate->BuildSettings[ SourceModelIndex ]
220     Вызывает BuildSettings[ SourceModelIndex ].Apply( &SourceModel.BuildSettings, PreviousBuildSettingsTemplate )
224   Цикл — for ( int32 StaticMaterialIndex = 0; StaticMaterialIndex < StaticMaterials.Num(); ++StaticMaterialIndex )
227     Объявляет — bool bIgnorePreviousTemplate = bResetSectionInfoMap;
228     Если ( !StaticMesh->GetStaticMaterials().IsValidIndex( StaticMaterialIndex ) )
231       Вызывает StaticMesh->GetStaticMaterials().AddDefaulted()
232       Записывает в bIgnorePreviousTemplate значение true
235     Объявляет — FStaticMaterial& StaticMaterial = StaticMesh->GetStaticMaterials()[ StaticMaterialIndex ];
237     Объявляет — FDatasmithStaticMaterialTemplate* PreviousStaticMaterialTemplate = nullptr;
239     Если ( !bIgnorePreviousTemplate && PreviousStaticMeshTemplate && PreviousStaticMeshTemplate->StaticMaterials.IsValidIndex( StaticMaterialIndex ) )
241       Записывает в PreviousStaticMaterialTemplate значение &PreviousStaticMeshTemplate->StaticMaterials[ StaticMaterialIndex ]
244     Вызывает StaticMaterials[ StaticMaterialIndex ].Apply( &StaticMaterial, PreviousStaticMaterialTemplate )
247   Если ( PreviousStaticMeshTemplate )
250     Цикл — for ( int32 MaterialIndexToRemove = PreviousStaticMeshTemplate->StaticMaterials.Num() - 1; MaterialIndexToRemove >= StaticMaterials.Num(); --MaterialIndexToRemove )
252       Если ( StaticMesh->GetStaticMaterials().IsValidIndex( MaterialIndexToRemove ) )
254         Вызывает StaticMesh->GetStaticMaterials().RemoveAt( MaterialIndexToRemove )
260   Объявляет — const int32 NumLODs = StaticMesh->GetNumSourceModels();
261   Цикл — for ( int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex )
263     Объявляет — const FMeshDescription* MeshDescription = StaticMesh->GetMeshDescription( LODIndex );
264     Если ( MeshDescription && MeshDescription->PolygonGroups().Num() == StaticMesh->GetStaticMaterials().Num() )
266       Объявляет — FStaticMeshConstAttributes Attributes(*MeshDescription);
267       Объявляет — TArray< FStaticMaterial > TempStaticMaterials;
268       Объявляет — TPolygonGroupAttributesConstRef< FName > PolygonGroupImportedMaterialSlotNames = Attributes.GetPolygonGroupMaterialSlotNames();
269       Объявляет — int32 SectionIndex = 0;
270       Перебор — for ( const FPolygonGroupID PolygonGroupID : MeshDescription->PolygonGroups().GetElementIDs() )
272         Объявляет — int32 MaterialIndex = StaticMesh->GetMaterialIndexFromImportedMaterialSlotName( PolygonGroupImportedMaterialSlotNames[ PolygonGroupID ] );
273         Если ( MaterialIndex == INDEX_NONE )
275           Записывает в MaterialIndex значение PolygonGroupID.GetValue()
277         Вызывает TempStaticMaterials.Add( StaticMesh->GetStaticMaterials()[ MaterialIndex ] )
281         Объявляет — FMeshSectionInfo SectionInfo = StaticMesh->GetSectionInfoMap().Get( LODIndex, SectionIndex );
282         Записывает в SectionInfo.MaterialIndex значение SectionIndex
283         Вызывает StaticMesh->GetSectionInfoMap().Set( LODIndex, SectionIndex, SectionInfo )
285         Операция — ++SectionIndex
289       Если ( LODIndex == 0 )
291         Вызывает StaticMesh->SetStaticMaterials(MoveTemp( TempStaticMaterials ))
297 Возвращает Destination
```

<a id="sym-193279"></a>

## UDatasmithStaticMeshTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithStaticMeshTemplate.cpp, строка 300 · function

```
void UDatasmithStaticMeshTemplate::Load(const UObject * Source)
```

AST · строки 300–338

```
302 Ветка препроцессора — #if WITH_EDITORONLY_DATA
303   Объявляет — const UStaticMesh* SourceStaticMesh = Cast< UStaticMesh >( Source );
305   Если ( !SourceStaticMesh )
307     Завершает вызов без значения
310   Записывает в LightMapCoordinateIndex значение SourceStaticMesh->GetLightMapCoordinateIndex()
311   Записывает в LightMapResolution значение SourceStaticMesh->GetLightMapResolution()
314   Вызывает SectionInfoMap.Load( SourceStaticMesh->GetSectionInfoMap() )
317   Вызывает BuildSettings.Empty( SourceStaticMesh->GetNumSourceModels() )
319   Перебор — for ( const FStaticMeshSourceModel& SourceModel : SourceStaticMesh->GetSourceModels() )
321     Объявляет — FDatasmithMeshBuildSettingsTemplate BuildSettingsTemplate;
322     Вызывает BuildSettingsTemplate.Load( SourceModel.BuildSettings )
324     Вызывает BuildSettings.Add( MoveTemp( BuildSettingsTemplate ) )
328   Вызывает StaticMaterials.Empty( SourceStaticMesh->GetStaticMaterials().Num() )
330   Перебор — for ( const FStaticMaterial& StaticMaterial : SourceStaticMesh->GetStaticMaterials())
332     Объявляет — FDatasmithStaticMaterialTemplate StaticMaterialTemplate;
333     Вызывает StaticMaterialTemplate.Load( StaticMaterial )
335     Вызывает StaticMaterials.Add( MoveTemp( StaticMaterialTemplate ) )
```

<a id="sym-193280"></a>

## UDatasmithStaticMeshTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Private/ObjectTemplates/DatasmithStaticMeshTemplate.cpp, строка 340 · function

```
bool UDatasmithStaticMeshTemplate::Equals(const UDatasmithObjectTemplate * Other) const
```

AST · строки 340–387

```
342 Объявляет — const UDatasmithStaticMeshTemplate* TypedOther = Cast< UDatasmithStaticMeshTemplate >( Other );
344 Если ( !TypedOther )
346   Возвращает false
349 Объявляет — bool bEquals = LightMapCoordinateIndex == TypedOther->LightMapCoordinateIndex;
350 Записывает в bEquals значение bEquals && ( LightMapResolution == TypedOther->LightMapResolution )
352 Записывает в bEquals значение bEquals && SectionInfoMap.Equals( TypedOther->SectionInfoMap )
355 Записывает в bEquals значение bEquals && ( BuildSettings.Num() == TypedOther->BuildSettings.Num() )
357 Если ( bEquals )
359   Цикл — for ( int32 BuildSettingIndex = 0; BuildSettingIndex < BuildSettings.Num(); ++BuildSettingIndex )
361     Записывает в bEquals значение bEquals && BuildSettings[ BuildSettingIndex ].Equals( TypedOther->BuildSettings[ BuildSettingIndex ] )
363     Если ( !bEquals )
365       Возвращает false
371 Записывает в bEquals значение bEquals && ( StaticMaterials.Num() == TypedOther->StaticMaterials.Num() )
373 Если ( bEquals )
375   Цикл — for ( int32 StaticMaterialIndex = 0; StaticMaterialIndex < StaticMaterials.Num(); ++StaticMaterialIndex )
377     Записывает в bEquals значение bEquals && StaticMaterials[ StaticMaterialIndex ].Equals( TypedOther->StaticMaterials[ StaticMaterialIndex ] )
379     Если ( !bEquals )
381       Возвращает false
386 Возвращает bEquals
```

<a id="sym-193281"></a>

## UDatasmithAdditionalData::UDatasmithAdditionalData

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithAdditionalData.h, строка 30 · prototype

```
UE_API UDatasmithAdditionalData::UDatasmithAdditionalData()
```

[Разбор связанной реализации](symbols-0194.md#sym-193115)

<a id="sym-193282"></a>

## Datasmith::MakeAdditionalData

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithAdditionalData.h, строка 46 · function

```
DataType * Datasmith::MakeAdditionalData()
```

AST · строки 46–53

```
48 Объявляет — UClass* Class = DataType::StaticClass();
49 Объявляет — UObject* Outer = (UObject*)GetTransientPackage();
50 Объявляет — EObjectFlags Flags = RF_NoFlags;
52 Возвращает NewObject<DataType>(Outer, Class, NAME_None, Flags)
```

<a id="sym-193283"></a>

## Datasmith::GetMultipleAdditionalData

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithAdditionalData.h, строка 67 · function

```
TArray<DataType * > Datasmith::GetMultipleAdditionalData(const FAssetData & SourceAssetData,int MaxCount=0)
```

AST · строки 67–90

```
69 Объявляет — TArray<DataType*> Result;
71 Ветка препроцессора — #if WITH_EDITOR
72   Объявляет — UObject* Asset = SourceAssetData.GetAsset();
73   Если (UDatasmithAssetImportData* ImportData = Cast<UDatasmithAssetImportData>(Datasmith::GetAssetImportData(Asset)))
75     Перебор — for (UDatasmithAdditionalData* Data : ImportData->AdditionalData)
77       Если (DataType* TypedData = Cast<DataType>(Data))
79         Вызывает Result.Add(TypedData)
80         Если (MaxCount && Result.Num() >= MaxCount)
82           Выходит из ближайшего цикла или switch — break;
89 Возвращает Result
```

<a id="sym-193284"></a>

## Datasmith::GetAdditionalData

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithAdditionalData.h, строка 103 · function

```
DataType * Datasmith::GetAdditionalData(const FAssetData & SourceAssetData)
```

AST · строки 103–107

```
105 Объявляет — TArray<DataType*> Result = GetMultipleAdditionalData<DataType>(SourceAssetData, 1);
106 Возвращает Result.Num() ? Result[0] : nullptr
```

<a id="sym-193285"></a>

## ADatasmithAreaLightActor::ADatasmithAreaLightActor

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithAreaLightActor.h, строка 89 · prototype

```
ADatasmithAreaLightActor::ADatasmithAreaLightActor()
```

[Разбор связанной реализации](symbols-0194.md#sym-193116)

<a id="sym-193286"></a>

## FDatasmithImportInfo::FDatasmithImportInfo

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithAssetImportData.h, строка 24 · function

```
FDatasmithImportInfo::FDatasmithImportInfo()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-193287"></a>

## FDatasmithImportInfo::FDatasmithImportInfo

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithAssetImportData.h, строка 27 · function

```
FDatasmithImportInfo::FDatasmithImportInfo(const FString & InSourceUri,FString InSourceHashString=FString ())
```

AST · строки 27–30

```
28 Инициализирует — : SourceUri(InSourceUri) , SourceHash(InSourceHashString)
30 Пустое тело функции.
```

<a id="sym-193288"></a>

## FDatasmithImportInfo::FDatasmithImportInfo

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithAssetImportData.h, строка 32 · function

```
FDatasmithImportInfo::FDatasmithImportInfo(const FString & InSourceUri,FMD5Hash InSourceHash)
```

AST · строки 32–35

```
33 Инициализирует — : SourceUri(InSourceUri) , SourceHash(LexToString(InSourceHash))
35 Пустое тело функции.
```

<a id="sym-193289"></a>

## FDatasmithImportInfo::GetAssetRegistryTags

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithAssetImportData.h, строка 47 · prototype

```
UE_API void FDatasmithImportInfo::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193118)

<a id="sym-193290"></a>

## FDatasmithImportInfo::GetAssetRegistryTags

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithAssetImportData.h, строка 49 · prototype

```
UE_API void FDatasmithImportInfo::GetAssetRegistryTags(TArray<UObject::FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193117)

<a id="sym-193291"></a>

## UDatasmithStaticMeshImportData::GetImportDataForStaticMesh

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithAssetImportData.h, строка 83 · prototype

```
UE_API UDatasmithStaticMeshImportData * UDatasmithStaticMeshImportData::GetImportDataForStaticMesh(UStaticMesh * StaticMesh,TOptional<DefaultOptionsPair> DefaultImportOptions=TOptional<DefaultOptionsPair> ())
```

[Разбор связанной реализации](symbols-0194.md#sym-193120)

<a id="sym-193292"></a>

## UDatasmithStaticMeshCADImportData::GetCADImportDataForStaticMesh

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithAssetImportData.h, строка 117 · prototype

```
UE_API UDatasmithStaticMeshCADImportData * UDatasmithStaticMeshCADImportData::GetCADImportDataForStaticMesh(UStaticMesh * StaticMesh,TOptional<DefaultOptionsTuple> DefaultImportOptions=TOptional<DefaultOptionsTuple> ())
```

[Разбор связанной реализации](symbols-0194.md#sym-193121)

<a id="sym-193293"></a>

## UDatasmithStaticMeshCADImportData::SetResourcePath

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithAssetImportData.h, строка 119 · prototype

```
UE_API void UDatasmithStaticMeshCADImportData::SetResourcePath(const FString & FilePath)
```

[Разбор связанной реализации](symbols-0194.md#sym-193122)

<a id="sym-193294"></a>

## UDatasmithStaticMeshCADImportData::GetResourcePath

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithAssetImportData.h, строка 120 · prototype

```
UE_API const FString & UDatasmithStaticMeshCADImportData::GetResourcePath()
```

[Разбор связанной реализации](symbols-0194.md#sym-193123)

<a id="sym-193295"></a>

## UDatasmithStaticMeshCADImportData::Serialize

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithAssetImportData.h, строка 125 · prototype

```
UE_API void UDatasmithStaticMeshCADImportData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0194.md#sym-193124)

Комментарий исходника

```
Overridden serialize function to read in/write out the unexposed data
```

<a id="sym-193296"></a>

## UDatasmithSceneImportData::CanEditChange

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithAssetImportData.h, строка 146 · prototype

```
UE_API bool UDatasmithSceneImportData::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193119)

<a id="sym-193297"></a>

## Datasmith::GetAssetImportData

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithAssetImportData.h, строка 331 · prototype

```
UAssetImportData * Datasmith::GetAssetImportData(UObject * Asset)
```

[Разбор связанной реализации](symbols-0194.md#sym-193125)

<a id="sym-193298"></a>

## UDatasmithAssetUserData::IsPostLoadThreadSafe

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithAssetUserData.h, строка 32 · prototype

```
UE_API bool UDatasmithAssetUserData::IsPostLoadThreadSafe() const
```

[Разбор связанной реализации](symbols-0194.md#sym-193126)

<a id="sym-193299"></a>

## UDatasmithAssetUserData::PostLoad

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithAssetUserData.h, строка 33 · prototype

```
UE_API void UDatasmithAssetUserData::PostLoad()
```

[Разбор связанной реализации](symbols-0194.md#sym-193127)

<a id="sym-193300"></a>

## UDatasmithAssetUserData::GetDatasmithUserDataValueForKey

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithAssetUserData.h, строка 36 · prototype

```
UE_API FString UDatasmithAssetUserData::GetDatasmithUserDataValueForKey(UObject * Object,FName Key,bool bPartialMatchKey=false)
```

[Разбор связанной реализации](symbols-0194.md#sym-193129)

<a id="sym-193301"></a>

## UDatasmithAssetUserData::GetDatasmithUserDataValuesForKey

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithAssetUserData.h, строка 37 · prototype

```
UE_API TArray<FString> UDatasmithAssetUserData::GetDatasmithUserDataValuesForKey(UObject * Object,FName Key,bool bPartialMatchKey=false)
```

[Разбор связанной реализации](symbols-0194.md#sym-193130)

<a id="sym-193302"></a>

## UDatasmithAssetUserData::GetDatasmithUserData

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithAssetUserData.h, строка 38 · prototype

```
UE_API UDatasmithAssetUserData * UDatasmithAssetUserData::GetDatasmithUserData(UObject * Object)
```

[Разбор связанной реализации](symbols-0194.md#sym-193128)

<a id="sym-193303"></a>

## UDatasmithAssetUserData::SetDatasmithUserDataValueForKey

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithAssetUserData.h, строка 39 · prototype

```
UE_API bool UDatasmithAssetUserData::SetDatasmithUserDataValueForKey(UObject * Object,FName Key,const FString & Value)
```

[Разбор связанной реализации](symbols-0194.md#sym-193131)

<a id="sym-193304"></a>

## UDatasmithContentBlueprintLibrary::GetDatasmithUserData

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithContentBlueprintLibrary.h, строка 26 · prototype

```
UE_API UDatasmithAssetUserData * UDatasmithContentBlueprintLibrary::GetDatasmithUserData(UObject * Object)
```

[Разбор связанной реализации](symbols-0194.md#sym-193132)

Комментарий исходника

```
Get the Datasmith User Data of a given object
@param	Object	The Object from which to retrieve the Datasmith User Data.
@return			The Datasmith User Data if it exists; nullptr, otherwise
```

<a id="sym-193305"></a>

## UDatasmithContentBlueprintLibrary::GetDatasmithUserDataValueForKey

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithContentBlueprintLibrary.h, строка 35 · prototype

```
UE_API FString UDatasmithContentBlueprintLibrary::GetDatasmithUserDataValueForKey(UObject * Object,FName Key,bool bPartialMatchKey=false)
```

[Разбор связанной реализации](symbols-0194.md#sym-193133)

Комментарий исходника

```
Get the value of the given key for the Datasmith User Data of the given object.
@param	Object				The Object from which to retrieve the Datasmith User Data.
@param	Key					The key to find in the Datasmith User Data.
@return						The string value associated with the given key
```

<a id="sym-193306"></a>

## UDatasmithContentBlueprintLibrary::GetDatasmithUserDataValuesForKey

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithContentBlueprintLibrary.h, строка 45 · prototype

```
UE_API TArray<FString> UDatasmithContentBlueprintLibrary::GetDatasmithUserDataValuesForKey(UObject * Object,FName Key,bool bPartialMatchKey=false)
```

[Разбор связанной реализации](symbols-0194.md#sym-193134)

Комментарий исходника

```
Get the values of the given key for the Datasmith User Data of the given object.
@param	Object				The Object from which to retrieve the Datasmith User Data.
@param	Key					The key to find in the Datasmith User Data.
@param	bPartialMatchKey	If true, check for contains, rather than exact match.
@return						The string value associated with the given key
```

<a id="sym-193307"></a>

## UDatasmithContentBlueprintLibrary::GetDatasmithUserDataKeysAndValuesForValue

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithContentBlueprintLibrary.h, строка 55 · prototype

```
UE_API void UDatasmithContentBlueprintLibrary::GetDatasmithUserDataKeysAndValuesForValue(UObject * Object,const FString & StringToMatch,TArray<FName> & OutKeys,TArray<FString> & OutValues)
```

[Разбор связанной реализации](symbols-0194.md#sym-193135)

Комментарий исходника

```
Get the keys and values for which the associated value contains the string to match for the Datasmith User Data of the given object.
@param	Object			The Object from which to retrieve the Datasmith User Data.
@param	StringToMatch	The string to match in the values.
@param	OutKeys			Output array of keys for which the associated values contain the string to match.
@param	OutValues		Output array of values associated to the keys.
```

<a id="sym-193308"></a>

## UDatasmithContentBlueprintLibrary::GetAllDatasmithUserData

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithContentBlueprintLibrary.h, строка 66 · prototype

```
UE_API void UDatasmithContentBlueprintLibrary::GetAllDatasmithUserData(TSubclassOf<UObject> ObjectClass,TArray<UDatasmithAssetUserData * > & OutUserData)
```

[Разбор связанной реализации](symbols-0194.md#sym-193136)

Комментарий исходника

```
Find all Datasmith User Data of loaded objects of the given type.
This is a slow operation, so editor only.
@param	ObjectClass		Class of the object on which to filter, if specificed; otherwise there's no filtering
@param	OutUserData		Output array of Datasmith User Data.
```

<a id="sym-193309"></a>

## UDatasmithContentBlueprintLibrary::GetAllObjectsAndValuesForKey

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithContentBlueprintLibrary.h, строка 77 · prototype

```
UE_API void UDatasmithContentBlueprintLibrary::GetAllObjectsAndValuesForKey(FName Key,TSubclassOf<UObject> ObjectClass,TArray<UObject * > & OutObjects,TArray<FString> & OutValues)
```

[Разбор связанной реализации](symbols-0194.md#sym-193137)

Комментарий исходника

```
Find all loaded objects of the given type that have a Datasmith User Data that contains the given key and their associated values.
This is a slow operation, so editor only.
@param	Key			The key to find in the Datasmith User Data.
@param	ObjectClass	Class of the object on which to filter, if specificed; otherwise there's no filtering
@param	OutObjects	Output array of objects for which the Datasmith User Data match the given key.
@param	OutValues	Output array of values associated with each object in OutObjects.
```

<a id="sym-193310"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithContentModule.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDatasmithContent,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-193311"></a>

## IDatasmithContentModule::Get

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithContentModule.h, строка 26 · function

```
IDatasmithContentModule & IDatasmithContentModule::Get()
```

Границы Ctags · строки 26–29

```
28 Возвращает FModuleManager::LoadModuleChecked<IDatasmithContentModule>(DATASMITHCONTENT_MODULE_NAME)
```

<a id="sym-193312"></a>

## IDatasmithContentModule::IsAvailable

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithContentModule.h, строка 36 · function

```
bool IDatasmithContentModule::IsAvailable()
```

AST · строки 36–39

```
38 Возвращает FModuleManager::Get().IsModuleLoaded(DATASMITHCONTENT_MODULE_NAME)
```

<a id="sym-193313"></a>

## IDatasmithContentModule::GetTempDir

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithContentModule.h, строка 45 · prototype

```
const FString & IDatasmithContentModule::GetTempDir() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193314"></a>

## IDatasmithCustomAction::~IDatasmithCustomAction

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithCustomAction.h, строка 19 · prototype

```
IDatasmithCustomAction::~IDatasmithCustomAction()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-193315"></a>

## IDatasmithCustomAction::GetLabel

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithCustomAction.h, строка 22 · prototype

```
const FText & IDatasmithCustomAction::GetLabel()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193316"></a>

## IDatasmithCustomAction::GetTooltip

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithCustomAction.h, строка 25 · prototype

```
const FText & IDatasmithCustomAction::GetTooltip()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193317"></a>

## IDatasmithCustomAction::CanApplyOnAssets

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithCustomAction.h, строка 34 · prototype

```
bool IDatasmithCustomAction::CanApplyOnAssets(const TArray<FAssetData> & SelectedAssets)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193318"></a>

## IDatasmithCustomAction::ApplyOnAssets

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithCustomAction.h, строка 40 · prototype

```
void IDatasmithCustomAction::ApplyOnAssets(const TArray<FAssetData> & SelectedAssets)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193319"></a>

## IDatasmithCustomAction::CanApplyOnActors

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithCustomAction.h, строка 49 · prototype

```
bool IDatasmithCustomAction::CanApplyOnActors(const TArray<AActor * > & SelectedActors)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193320"></a>

## IDatasmithCustomAction::ApplyOnActors

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithCustomAction.h, строка 55 · prototype

```
void IDatasmithCustomAction::ApplyOnActors(const TArray<AActor * > & SelectedActors)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193321"></a>

## UDatasmithCustomActionBase::GetLabel

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithCustomAction.h, строка 69 · function

```
const FText & UDatasmithCustomActionBase::GetLabel()
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 69–72

```
72 Возвращает false
```

<a id="sym-193322"></a>

## UDatasmithCustomActionBase::ApplyOnAssets

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithCustomAction.h, строка 73 · function

```
void UDatasmithCustomActionBase::ApplyOnAssets(const TArray<FAssetData> &)
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-193323"></a>

## UDatasmithCustomActionBase::CanApplyOnActors

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithCustomAction.h, строка 75 · function

```
bool UDatasmithCustomActionBase::CanApplyOnActors(const TArray<AActor * > &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 75–75

```
75 Возвращает false
```

<a id="sym-193324"></a>

## UDatasmithCustomActionBase::ApplyOnActors

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithCustomAction.h, строка 76 · function

```
void UDatasmithCustomActionBase::ApplyOnActors(const TArray<AActor * > &)
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-193325"></a>

## FDatasmithCustomActionManager::FDatasmithCustomActionManager

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithCustomAction.h, строка 83 · prototype

```
UE_API FDatasmithCustomActionManager::FDatasmithCustomActionManager()
```

[Разбор связанной реализации](symbols-0194.md#sym-193142)

<a id="sym-193326"></a>

## FDatasmithCustomActionManager::GetApplicableActions

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithCustomAction.h, строка 85 · prototype

```
UE_API TArray<UDatasmithCustomActionBase * > FDatasmithCustomActionManager::GetApplicableActions(const TArray<FAssetData> & SelectedAssets)
```

[Разбор связанной реализации](symbols-0194.md#sym-193143)

<a id="sym-193327"></a>

## FDatasmithCustomActionManager::GetApplicableActions

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithCustomAction.h, строка 86 · prototype

```
UE_API TArray<UDatasmithCustomActionBase * > FDatasmithCustomActionManager::GetApplicableActions(const TArray<AActor * > & SelectedActors)
```

[Разбор связанной реализации](symbols-0194.md#sym-193144)

<a id="sym-193328"></a>

## FDatasmithAssetImportOptions::GENERATED_USTRUCT_BODY

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithImportOptions.h, строка 115 · prototype

```
FDatasmithAssetImportOptions::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-193329"></a>

## FDatasmithStaticMeshImportOptions::GENERATED_USTRUCT_BODY

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithImportOptions.h, строка 124 · prototype

```
FDatasmithStaticMeshImportOptions::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-193330"></a>

## FDatasmithStaticMeshImportOptions::ConvertLightmapEnumToValue

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithImportOptions.h, строка 143 · prototype

```
UE_API int32 FDatasmithStaticMeshImportOptions::ConvertLightmapEnumToValue(EDatasmithImportLightmapMin EnumValue)
```

[Разбор связанной реализации](symbols-0194.md#sym-193151)

<a id="sym-193331"></a>

## FDatasmithStaticMeshImportOptions::ConvertLightmapEnumToValue

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithImportOptions.h, строка 144 · prototype

```
UE_API int32 FDatasmithStaticMeshImportOptions::ConvertLightmapEnumToValue(EDatasmithImportLightmapMax EnumValue)
```

[Разбор связанной реализации](symbols-0194.md#sym-193152)

<a id="sym-193332"></a>

## FDatasmithStaticMeshImportOptions::operator ==

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithImportOptions.h, строка 146 · function

```
bool FDatasmithStaticMeshImportOptions::operator ==(const FDatasmithStaticMeshImportOptions & Other) const
```

AST · строки 146–152

```
148 Возвращает MinLightmapResolution == Other.MinLightmapResolution && MaxLightmapResolution == Other.MaxLightmapResolution && bGenerateLightmapUVs == Other.bGenerateLightmapUVs && bRemoveDegenerates == Other.bRemoveDegenerates
```

<a id="sym-193333"></a>

## FDatasmithStaticMeshImportOptions::operator !=

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithImportOptions.h, строка 154 · function

```
bool FDatasmithStaticMeshImportOptions::operator !=(const FDatasmithStaticMeshImportOptions & Other) const
```

AST · строки 154–156

```
155 Возвращает !operator==(Other)
```

<a id="sym-193334"></a>

## FDatasmithReimportOptions::FDatasmithReimportOptions

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithImportOptions.h, строка 165 · prototype

```
UE_API FDatasmithReimportOptions::FDatasmithReimportOptions()
```

[Разбор связанной реализации](symbols-0194.md#sym-193145)

<a id="sym-193335"></a>

## FDatasmithImportBaseOptions::GENERATED_USTRUCT_BODY

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithImportOptions.h, строка 179 · prototype

```
FDatasmithImportBaseOptions::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-193336"></a>

## FDatasmithImportBaseOptions::CanIncludeAnimation

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithImportOptions.h, строка 213 · function

```
bool FDatasmithImportBaseOptions::CanIncludeAnimation() const
```

AST · строки 213–213

```
213 Возвращает bIncludeGeometry || bIncludeCamera || bIncludeLight
```

<a id="sym-193337"></a>

## FDatasmithTessellationOptions::FDatasmithTessellationOptions

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithImportOptions.h, строка 228 · function

```
FDatasmithTessellationOptions::FDatasmithTessellationOptions(float InChordTolerance=0.2f,float InMaxEdgeLength=0.0f,float InNormalTolerance=20.0f,EDatasmithCADStitchingTechnique InStitchingTechnique=EDatasmithCADStitchingTechnique::StitchingSew)
```

AST · строки 228–234

```
229 Инициализирует — : ChordTolerance(InChordTolerance) , MaxEdgeLength(InMaxEdgeLength) , NormalTolerance(InNormalTolerance) , StitchingTechnique(InStitchingTechnique)
233 Пустое тело функции.
```

<a id="sym-193338"></a>

## FDatasmithTessellationOptions::operator ==

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithImportOptions.h, строка 291 · function

```
bool FDatasmithTessellationOptions::operator ==(const FDatasmithTessellationOptions & Other) const
```

AST · строки 291–299

```
293 Возвращает FMath::IsNearlyEqual(ChordTolerance, Other.ChordTolerance) && FMath::IsNearlyEqual(MaxEdgeLength, Other.MaxEdgeLength) && FMath::IsNearlyEqual(NormalTolerance, Other.NormalTolerance) && StitchingTechnique == Other.StitchingTechnique && FMath::IsNearlyEqual(GeometricTolerance, Other.GeometricTolerance) && FMath::IsNearlyEqual(StitchingTolerance, Other.StitchingTolerance)
```

<a id="sym-193339"></a>

## FDatasmithTessellationOptions::GetHash

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithImportOptions.h, строка 301 · function

```
uint32 FDatasmithTessellationOptions::GetHash() const
```

AST · строки 301–309

```
303 Объявляет — uint32 Hash = uint32(StitchingTechnique);
304 Перебор — for (float Param : {ChordTolerance, MaxEdgeLength, NormalTolerance})
306   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Param))
308 Возвращает Hash
```

<a id="sym-193340"></a>

## FDatasmithTessellationOptions::GetGeometricTolerance

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithImportOptions.h, строка 311 · function

```
double FDatasmithTessellationOptions::GetGeometricTolerance(bool bInMillimeter=false) const
```

AST · строки 311–311

```
311 Возвращает bInMillimeter ? GeometricTolerance * 10. : GeometricTolerance
```

<a id="sym-193341"></a>

## FDatasmithTessellationOptions::GetStitchingTolerance

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithImportOptions.h, строка 312 · function

```
double FDatasmithTessellationOptions::GetStitchingTolerance(bool bInMillimeter=false) const
```

AST · строки 312–312

```
312 Возвращает bInMillimeter ? StitchingTolerance * 10. : StitchingTolerance
```

<a id="sym-193342"></a>

## FDatasmithRetessellationOptions::FDatasmithRetessellationOptions

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithImportOptions.h, строка 320 · function

```
FDatasmithRetessellationOptions::FDatasmithRetessellationOptions(float InChordTolerance=0.2f,float InMaxEdgeLength=0.0f,float InNormalTolerance=20.0f,EDatasmithCADStitchingTechnique InStitchingTechnique=EDatasmithCADStitchingTechnique::StitchingSew,EDatasmithCADRetessellationRule InRetessellationRule=EDatasmithCADRetessellationRule::All)
```

AST · строки 320–324

```
321 Инициализирует — : FDatasmithTessellationOptions(InChordTolerance, InMaxEdgeLength, InNormalTolerance, InStitchingTechnique) , RetessellationRule(InRetessellationRule)
323 Пустое тело функции.
```

<a id="sym-193343"></a>

## FDatasmithRetessellationOptions::operator =

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithImportOptions.h, строка 330 · function

```
void FDatasmithRetessellationOptions::operator =(const FDatasmithTessellationOptions & Other)
```

AST · строки 330–338

```
332 Записывает в ChordTolerance значение Other.ChordTolerance
333 Записывает в MaxEdgeLength значение Other.MaxEdgeLength
334 Записывает в NormalTolerance значение Other.NormalTolerance
335 Записывает в StitchingTechnique значение Other.StitchingTechnique
336 Записывает в GeometricTolerance значение Other.GetGeometricTolerance()
337 Записывает в StitchingTolerance значение Other.GetStitchingTolerance()
```

<a id="sym-193344"></a>

## UDatasmithOptionsBase::Serialize

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithImportOptions.h, строка 354 · prototype

```
UE_API void UDatasmithOptionsBase::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-0194.md#sym-193153)

<a id="sym-193345"></a>

## UDatasmithImportOptions::UpdateNotDisplayedConfig

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithImportOptions.h, строка 430 · prototype

```
UE_API void UDatasmithImportOptions::UpdateNotDisplayedConfig(bool bIsAReimport)
```

[Разбор связанной реализации](symbols-0194.md#sym-193148)

<a id="sym-193346"></a>

## UDatasmithImportOptions::CanEditChange

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithImportOptions.h, строка 434 · prototype

```
UE_API bool UDatasmithImportOptions::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193149)

<a id="sym-193347"></a>

## ADatasmithImportedSequencesActor::ADatasmithImportedSequencesActor

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithImportedSequencesActor.h, строка 19 · prototype

```
UE_API ADatasmithImportedSequencesActor::ADatasmithImportedSequencesActor(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-0194.md#sym-193154)

<a id="sym-193348"></a>

## ADatasmithImportedSequencesActor::PlayLevelSequence

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithImportedSequencesActor.h, строка 25 · prototype

```
UE_API void ADatasmithImportedSequencesActor::PlayLevelSequence(ULevelSequence * SequenceToPlay)
```

[Разбор связанной реализации](symbols-0194.md#sym-193155)

<a id="sym-193349"></a>

## UDatasmithScene::UDatasmithScene

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithScene.h, строка 28 · prototype

```
UE_API UDatasmithScene::UDatasmithScene()
```

[Разбор связанной реализации](symbols-0194.md#sym-193156)

<a id="sym-193350"></a>

## UDatasmithScene::~UDatasmithScene

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithScene.h, строка 30 · prototype

```
UE_API UDatasmithScene::~UDatasmithScene()
```

[Разбор связанной реализации](symbols-0194.md#sym-193157)

<a id="sym-193351"></a>

## UDatasmithScene::GetAssetRegistryTags

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithScene.h, строка 77 · prototype

```
UE_API void UDatasmithScene::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193159)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-193352"></a>

## UDatasmithScene::GetAssetRegistryTags

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithScene.h, строка 79 · prototype

```
UE_API void UDatasmithScene::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193158)

<a id="sym-193353"></a>

## UDatasmithScene::RegisterPreWorldRenameCallback

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithScene.h, строка 83 · prototype

```
UE_API void UDatasmithScene::RegisterPreWorldRenameCallback()
```

[Разбор связанной реализации](symbols-0194.md#sym-193160)

Комментарий исходника

```
Register the DatasmithScene to the PreWorldRename callback as needed
```

<a id="sym-193354"></a>

## UDatasmithScene::AddAssetUserData

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithScene.h, строка 86 · prototype

```
UE_API void UDatasmithScene::AddAssetUserData(UAssetUserData * InUserData)
```

[Разбор связанной реализации](symbols-0194.md#sym-193163)

Комментарий исходника

```
~ Begin IInterface_AssetUserData Interface
```

<a id="sym-193355"></a>

## UDatasmithScene::RemoveUserDataOfClass

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithScene.h, строка 87 · prototype

```
UE_API void UDatasmithScene::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-0194.md#sym-193165)

<a id="sym-193356"></a>

## UDatasmithScene::GetAssetUserDataOfClass

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithScene.h, строка 88 · prototype

```
UE_API UAssetUserData * UDatasmithScene::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-0194.md#sym-193164)

<a id="sym-193357"></a>

## UDatasmithScene::GetAssetUserDataArray

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithScene.h, строка 89 · prototype

```
UE_API const TArray<UAssetUserData * > * UDatasmithScene::GetAssetUserDataArray() const
```

[Разбор связанной реализации](symbols-0194.md#sym-193166)

<a id="sym-193358"></a>

## UDatasmithScene::OnPreWorldRename

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithScene.h, строка 95 · prototype

```
void UDatasmithScene::OnPreWorldRename(UWorld * World,const TCHAR * InName,UObject * NewOuter,ERenameFlags Flags,bool & bShouldFailRename)
```

[Разбор связанной реализации](symbols-0194.md#sym-193161)

Комментарий исходника

```
Called before a world is renamed
```

<a id="sym-193359"></a>

## UDatasmithScene::Serialize

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithScene.h, строка 101 · prototype

```
UE_API void UDatasmithScene::Serialize(FArchive & Archive)
```

[Разбор связанной реализации](symbols-0194.md#sym-193162)

<a id="sym-193360"></a>

## ADatasmithSceneActor::ADatasmithSceneActor

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithSceneActor.h, строка 20 · prototype

```
UE_API ADatasmithSceneActor::ADatasmithSceneActor()
```

[Разбор связанной реализации](symbols-0194.md#sym-193167)

<a id="sym-193361"></a>

## ADatasmithSceneActor::BeginDestroy

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithSceneActor.h, строка 30 · prototype

```
UE_API void ADatasmithSceneActor::BeginDestroy()
```

[Разбор связанной реализации](symbols-0194.md#sym-193168)

Комментарий исходника

```
Clean up delegates before destruction
```

<a id="sym-193362"></a>

## ADatasmithSceneActor::EnsureDatasmithIdsForRelatedActors

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithSceneActor.h, строка 35 · prototype

```
void ADatasmithSceneActor::EnsureDatasmithIdsForRelatedActors()
```

[Разбор связанной реализации](symbols-0194.md#sym-193172)

Комментарий исходника

```
For backward compatibility with UE <= 4.21
```

<a id="sym-193363"></a>

## ADatasmithSceneActor::PostLoad

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithSceneActor.h, строка 38 · prototype

```
UE_API void ADatasmithSceneActor::PostLoad()
```

[Разбор связанной реализации](symbols-0194.md#sym-193171)

Комментарий исходника

```
Backward compatibility fix will happen on PostLoad.
```

<a id="sym-193364"></a>

## ADatasmithSceneActor::OnMapChange

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithSceneActor.h, строка 41 · prototype

```
void ADatasmithSceneActor::OnMapChange(uint32 MapChangeFlags)
```

[Разбор связанной реализации](symbols-0194.md#sym-193173)

Комментарий исходника

```
We need this to monitor when a sub-level is loaded
```

<a id="sym-193365"></a>

## ADatasmithSceneActor::OnActorDeleted

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithSceneActor.h, строка 44 · prototype

```
void ADatasmithSceneActor::OnActorDeleted(AActor * ActorDeleted)
```

[Разбор связанной реализации](symbols-0194.md#sym-193174)

Комментарий исходника

```
Cleans the invalid Soft Object Ptr
```

<a id="sym-193366"></a>

## ADatasmithSceneActor::OnAssetPostImport

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithSceneActor.h, строка 47 · prototype

```
void ADatasmithSceneActor::OnAssetPostImport(UFactory * InFactory,UObject * ActorAdded)
```

[Разбор связанной реализации](symbols-0194.md#sym-193175)

Комментарий исходника

```
Reattach newly imported actors if they've been moved / cut and pasted
```

<a id="sym-193367"></a>

## ADatasmithSceneActor::RegisterDelegates

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithSceneActor.h, строка 49 · prototype

```
void ADatasmithSceneActor::RegisterDelegates()
```

[Разбор связанной реализации](symbols-0194.md#sym-193169)

<a id="sym-193368"></a>

## ADatasmithSceneActor::UnregisterDelegates

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/DatasmithSceneActor.h, строка 50 · prototype

```
void ADatasmithSceneActor::UnregisterDelegates()
```

[Разбор связанной реализации](symbols-0194.md#sym-193170)

<a id="sym-193369"></a>

## UDatasmithActorTemplate::UDatasmithActorTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithActorTemplate.h, строка 21 · function

```
UDatasmithActorTemplate::UDatasmithActorTemplate()
```

AST · строки 21–23

```
22 Инициализирует — : UDatasmithObjectTemplate(true)
23 Пустое тело функции.
```

<a id="sym-193370"></a>

## UDatasmithActorTemplate::UpdateObject

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithActorTemplate.h, строка 33 · prototype

```
UE_API UObject * UDatasmithActorTemplate::UpdateObject(UObject * Destination,bool bForce=false)
```

[Разбор связанной реализации](symbols-0194.md#sym-193176)

<a id="sym-193371"></a>

## UDatasmithActorTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithActorTemplate.h, строка 34 · prototype

```
UE_API void UDatasmithActorTemplate::Load(const UObject * Source)
```

[Разбор связанной реализации](symbols-0194.md#sym-193177)

<a id="sym-193372"></a>

## UDatasmithActorTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithActorTemplate.h, строка 35 · prototype

```
UE_API bool UDatasmithActorTemplate::Equals(const UDatasmithObjectTemplate * Other) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193178)

<a id="sym-193373"></a>

## UDatasmithActorTemplate::GetActor

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithActorTemplate.h, строка 39 · function

```
T * UDatasmithActorTemplate::GetActor(UObject * Object)
```

AST · строки 39–42

```
41 Возвращает const_cast< T* >( GetActor< T >( static_cast< const UObject* >( Object ) ) )
```

<a id="sym-193374"></a>

## UDatasmithActorTemplate::GetActor

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithActorTemplate.h, строка 45 · function

```
const T * UDatasmithActorTemplate::GetActor(const UObject * Object)
```

AST · строки 45–60

```
47 Объявляет — const UActorComponent* ActorComponent = Cast< UActorComponent >( Object );
48 Объявляет — const UObject* Actor;
50 Если ( ActorComponent )
52   Записывает в Actor значение static_cast< const UObject* >( ActorComponent->GetOwner() )
54 Иначе
56   Записывает в Actor значение Object
59 Возвращает Cast< T >( Actor )
```

<a id="sym-193375"></a>

## UDatasmithAreaLightActorTemplate::UDatasmithAreaLightActorTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithAreaLightActorTemplate.h, строка 63 · prototype

```
UE_API UDatasmithAreaLightActorTemplate::UDatasmithAreaLightActorTemplate()
```

[Разбор связанной реализации](symbols-0194.md#sym-193179)

<a id="sym-193376"></a>

## UDatasmithAreaLightActorTemplate::UpdateObject

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithAreaLightActorTemplate.h, строка 65 · prototype

```
UE_API UObject * UDatasmithAreaLightActorTemplate::UpdateObject(UObject * Destination,bool bForce=false)
```

[Разбор связанной реализации](symbols-0194.md#sym-193180)

<a id="sym-193377"></a>

## UDatasmithAreaLightActorTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithAreaLightActorTemplate.h, строка 66 · prototype

```
UE_API void UDatasmithAreaLightActorTemplate::Load(const UObject * Source)
```

[Разбор связанной реализации](symbols-0194.md#sym-193181)

<a id="sym-193378"></a>

## UDatasmithAreaLightActorTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithAreaLightActorTemplate.h, строка 67 · prototype

```
UE_API bool UDatasmithAreaLightActorTemplate::Equals(const UDatasmithObjectTemplate * Other) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193182)

<a id="sym-193379"></a>

## FDatasmithCameraLookatTrackingSettingsTemplate::FDatasmithCameraLookatTrackingSettingsTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithCineCameraActorTemplate.h, строка 29 · prototype

```
UE_API FDatasmithCameraLookatTrackingSettingsTemplate::FDatasmithCameraLookatTrackingSettingsTemplate()
```

[Разбор связанной реализации](symbols-0194.md#sym-193183)

<a id="sym-193380"></a>

## FDatasmithCameraLookatTrackingSettingsTemplate::Apply

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithCineCameraActorTemplate.h, строка 31 · prototype

```
UE_API void FDatasmithCameraLookatTrackingSettingsTemplate::Apply(FCameraLookatTrackingSettings * Destination,FDatasmithCameraLookatTrackingSettingsTemplate * PreviousTemplate)
```

[Разбор связанной реализации](symbols-0194.md#sym-193184)

<a id="sym-193381"></a>

## FDatasmithCameraLookatTrackingSettingsTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithCineCameraActorTemplate.h, строка 32 · prototype

```
UE_API void FDatasmithCameraLookatTrackingSettingsTemplate::Load(const FCameraLookatTrackingSettings & Source)
```

[Разбор связанной реализации](symbols-0194.md#sym-193185)

<a id="sym-193382"></a>

## FDatasmithCameraLookatTrackingSettingsTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithCineCameraActorTemplate.h, строка 33 · prototype

```
UE_API bool FDatasmithCameraLookatTrackingSettingsTemplate::Equals(const FDatasmithCameraLookatTrackingSettingsTemplate & Other) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193186)

<a id="sym-193383"></a>

## UDatasmithCineCameraActorTemplate::UDatasmithCineCameraActorTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithCineCameraActorTemplate.h, строка 42 · function

```
UDatasmithCineCameraActorTemplate::UDatasmithCineCameraActorTemplate()
```

AST · строки 42–44

```
43 Инициализирует — : UDatasmithObjectTemplate(true)
44 Пустое тело функции.
```

<a id="sym-193384"></a>

## UDatasmithCineCameraActorTemplate::UpdateObject

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithCineCameraActorTemplate.h, строка 49 · prototype

```
UE_API UObject * UDatasmithCineCameraActorTemplate::UpdateObject(UObject * Destination,bool bForce=false)
```

[Разбор связанной реализации](symbols-0194.md#sym-193187)

<a id="sym-193385"></a>

## UDatasmithCineCameraActorTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithCineCameraActorTemplate.h, строка 50 · prototype

```
UE_API void UDatasmithCineCameraActorTemplate::Load(const UObject * Source)
```

[Разбор связанной реализации](symbols-0194.md#sym-193188)

<a id="sym-193386"></a>

## UDatasmithCineCameraActorTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithCineCameraActorTemplate.h, строка 51 · prototype

```
UE_API bool UDatasmithCineCameraActorTemplate::Equals(const UDatasmithObjectTemplate * Other) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193189)

<a id="sym-193387"></a>

## FDatasmithCameraFilmbackSettingsTemplate::Apply

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithCineCameraComponentTemplate.h, строка 28 · prototype

```
void FDatasmithCameraFilmbackSettingsTemplate::Apply(FCameraFilmbackSettings * Destination,const FDatasmithCameraFilmbackSettingsTemplate * PreviousTemplate)
```

[Разбор связанной реализации](symbols-0194.md#sym-193190)

<a id="sym-193388"></a>

## FDatasmithCameraFilmbackSettingsTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithCineCameraComponentTemplate.h, строка 29 · prototype

```
void FDatasmithCameraFilmbackSettingsTemplate::Load(const FCameraFilmbackSettings & Source)
```

[Разбор связанной реализации](symbols-0194.md#sym-193191)

<a id="sym-193389"></a>

## FDatasmithCameraFilmbackSettingsTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithCineCameraComponentTemplate.h, строка 30 · prototype

```
bool FDatasmithCameraFilmbackSettingsTemplate::Equals(const FDatasmithCameraFilmbackSettingsTemplate & Other) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193192)

<a id="sym-193390"></a>

## FDatasmithCameraLensSettingsTemplate::Apply

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithCineCameraComponentTemplate.h, строка 41 · prototype

```
void FDatasmithCameraLensSettingsTemplate::Apply(FCameraLensSettings * Destination,const FDatasmithCameraLensSettingsTemplate * PreviousTemplate)
```

[Разбор связанной реализации](symbols-0194.md#sym-193197)

<a id="sym-193391"></a>

## FDatasmithCameraLensSettingsTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithCineCameraComponentTemplate.h, строка 42 · prototype

```
void FDatasmithCameraLensSettingsTemplate::Load(const FCameraLensSettings & Source)
```

[Разбор связанной реализации](symbols-0194.md#sym-193198)

<a id="sym-193392"></a>

## FDatasmithCameraLensSettingsTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithCineCameraComponentTemplate.h, строка 43 · prototype

```
bool FDatasmithCameraLensSettingsTemplate::Equals(const FDatasmithCameraLensSettingsTemplate & Other) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193199)

<a id="sym-193393"></a>

## FDatasmithCameraFocusSettingsTemplate::Apply

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithCineCameraComponentTemplate.h, строка 57 · prototype

```
void FDatasmithCameraFocusSettingsTemplate::Apply(FCameraFocusSettings * Destination,const FDatasmithCameraFocusSettingsTemplate * PreviousTemplate)
```

[Разбор связанной реализации](symbols-0194.md#sym-193200)

<a id="sym-193394"></a>

## FDatasmithCameraFocusSettingsTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithCineCameraComponentTemplate.h, строка 58 · prototype

```
void FDatasmithCameraFocusSettingsTemplate::Load(const FCameraFocusSettings & Source)
```

[Разбор связанной реализации](symbols-0194.md#sym-193201)

<a id="sym-193395"></a>

## FDatasmithCameraFocusSettingsTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithCineCameraComponentTemplate.h, строка 59 · prototype

```
bool FDatasmithCameraFocusSettingsTemplate::Equals(const FDatasmithCameraFocusSettingsTemplate & Other) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193202)

<a id="sym-193396"></a>

## FDatasmithPostProcessSettingsTemplate::FDatasmithPostProcessSettingsTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithCineCameraComponentTemplate.h, строка 111 · prototype

```
UE_API FDatasmithPostProcessSettingsTemplate::FDatasmithPostProcessSettingsTemplate()
```

[Разбор связанной реализации](symbols-0194.md#sym-193193)

<a id="sym-193397"></a>

## FDatasmithPostProcessSettingsTemplate::Apply

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithCineCameraComponentTemplate.h, строка 113 · prototype

```
UE_API void FDatasmithPostProcessSettingsTemplate::Apply(struct FPostProcessSettings * Destination,const FDatasmithPostProcessSettingsTemplate * PreviousTemplate)
```

[Разбор связанной реализации](symbols-0194.md#sym-193194)

<a id="sym-193398"></a>

## FDatasmithPostProcessSettingsTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithCineCameraComponentTemplate.h, строка 114 · prototype

```
UE_API void FDatasmithPostProcessSettingsTemplate::Load(const FPostProcessSettings & Source)
```

[Разбор связанной реализации](symbols-0194.md#sym-193195)

<a id="sym-193399"></a>

## FDatasmithPostProcessSettingsTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithCineCameraComponentTemplate.h, строка 115 · prototype

```
UE_API bool FDatasmithPostProcessSettingsTemplate::Equals(const FDatasmithPostProcessSettingsTemplate & Other) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193196)

<a id="sym-193400"></a>

## UDatasmithCineCameraComponentTemplate::UpdateObject

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithCineCameraComponentTemplate.h, строка 142 · prototype

```
UE_API UObject * UDatasmithCineCameraComponentTemplate::UpdateObject(UObject * Destination,bool bForce=false)
```

[Разбор связанной реализации](symbols-0194.md#sym-193203)

<a id="sym-193401"></a>

## UDatasmithCineCameraComponentTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithCineCameraComponentTemplate.h, строка 143 · prototype

```
UE_API void UDatasmithCineCameraComponentTemplate::Load(const UObject * Source)
```

[Разбор связанной реализации](symbols-0194.md#sym-193204)

<a id="sym-193402"></a>

## UDatasmithCineCameraComponentTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithCineCameraComponentTemplate.h, строка 144 · prototype

```
UE_API bool UDatasmithCineCameraComponentTemplate::Equals(const UDatasmithObjectTemplate * Other) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193205)

<a id="sym-193403"></a>

## UDatasmithDecalComponentTemplate::UDatasmithDecalComponentTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithDecalComponentTemplate.h, строка 17 · prototype

```
UE_API UDatasmithDecalComponentTemplate::UDatasmithDecalComponentTemplate()
```

[Разбор связанной реализации](symbols-0194.md#sym-193206)

<a id="sym-193404"></a>

## UDatasmithDecalComponentTemplate::UpdateObject

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithDecalComponentTemplate.h, строка 28 · prototype

```
UE_API UObject * UDatasmithDecalComponentTemplate::UpdateObject(UObject * Destination,bool bForce=false)
```

[Разбор связанной реализации](symbols-0194.md#sym-193207)

<a id="sym-193405"></a>

## UDatasmithDecalComponentTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithDecalComponentTemplate.h, строка 29 · prototype

```
UE_API void UDatasmithDecalComponentTemplate::Load(const UObject * Source)
```

[Разбор связанной реализации](symbols-0194.md#sym-193208)

<a id="sym-193406"></a>

## UDatasmithDecalComponentTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithDecalComponentTemplate.h, строка 30 · prototype

```
UE_API bool UDatasmithDecalComponentTemplate::Equals(const UDatasmithObjectTemplate * Other) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193209)

<a id="sym-193407"></a>

## UDatasmithLandscapeTemplate::UDatasmithLandscapeTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithLandscapeTemplate.h, строка 19 · function

```
UDatasmithLandscapeTemplate::UDatasmithLandscapeTemplate()
```

AST · строки 19–21

```
20 Инициализирует — : UDatasmithObjectTemplate(true)
21 Пустое тело функции.
```

<a id="sym-193408"></a>

## UDatasmithLandscapeTemplate::UpdateObject

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithLandscapeTemplate.h, строка 29 · prototype

```
UE_API UObject * UDatasmithLandscapeTemplate::UpdateObject(UObject * Destination,bool bForce=false)
```

[Разбор связанной реализации](symbols-0194.md#sym-193210)

<a id="sym-193409"></a>

## UDatasmithLandscapeTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithLandscapeTemplate.h, строка 30 · prototype

```
UE_API void UDatasmithLandscapeTemplate::Load(const UObject * Source)
```

[Разбор связанной реализации](symbols-0194.md#sym-193211)

<a id="sym-193410"></a>

## UDatasmithLandscapeTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithLandscapeTemplate.h, строка 31 · prototype

```
UE_API bool UDatasmithLandscapeTemplate::Equals(const UDatasmithObjectTemplate * Other) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193212)

<a id="sym-193411"></a>

## UDatasmithLightComponentTemplate::UDatasmithLightComponentTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithLightComponentTemplate.h, строка 17 · prototype

```
UE_API UDatasmithLightComponentTemplate::UDatasmithLightComponentTemplate()
```

[Разбор связанной реализации](symbols-0194.md#sym-193213)

<a id="sym-193412"></a>

## UDatasmithLightComponentTemplate::UpdateObject

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithLightComponentTemplate.h, строка 49 · prototype

```
UE_API UObject * UDatasmithLightComponentTemplate::UpdateObject(UObject * Destination,bool bForce=false)
```

[Разбор связанной реализации](symbols-0194.md#sym-193214)

<a id="sym-193413"></a>

## UDatasmithLightComponentTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithLightComponentTemplate.h, строка 50 · prototype

```
UE_API void UDatasmithLightComponentTemplate::Load(const UObject * Source)
```

[Разбор связанной реализации](symbols-0194.md#sym-193215)

<a id="sym-193414"></a>

## UDatasmithLightComponentTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithLightComponentTemplate.h, строка 51 · prototype

```
UE_API bool UDatasmithLightComponentTemplate::Equals(const UDatasmithObjectTemplate * Other) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193216)

<a id="sym-193415"></a>

## FDatasmithStaticParameterSetTemplate::Apply

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithMaterialInstanceTemplate.h, строка 29 · prototype

```
UE_API void FDatasmithStaticParameterSetTemplate::Apply(UMaterialInstanceConstant * Destination,FDatasmithStaticParameterSetTemplate * PreviousTemplate)
```

[Разбор связанной реализации](symbols-0194.md#sym-193221)

<a id="sym-193416"></a>

## FDatasmithStaticParameterSetTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithMaterialInstanceTemplate.h, строка 30 · prototype

```
UE_API void FDatasmithStaticParameterSetTemplate::Load(const UMaterialInstanceConstant & Source,bool bOverridesOnly=true)
```

[Разбор связанной реализации](symbols-0194.md#sym-193222)

<a id="sym-193417"></a>

## FDatasmithStaticParameterSetTemplate::LoadRebase

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithMaterialInstanceTemplate.h, строка 31 · prototype

```
UE_API void FDatasmithStaticParameterSetTemplate::LoadRebase(const UMaterialInstanceConstant & Source,const FDatasmithStaticParameterSetTemplate & ComparedTemplate,const FDatasmithStaticParameterSetTemplate * MergedTemplate)
```

[Разбор связанной реализации](symbols-0194.md#sym-193223)

<a id="sym-193418"></a>

## FDatasmithStaticParameterSetTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithMaterialInstanceTemplate.h, строка 32 · prototype

```
UE_API bool FDatasmithStaticParameterSetTemplate::Equals(const FDatasmithStaticParameterSetTemplate & Other) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193224)

<a id="sym-193419"></a>

## UDatasmithMaterialInstanceTemplate::UpdateObject

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithMaterialInstanceTemplate.h, строка 45 · prototype

```
UE_API UObject * UDatasmithMaterialInstanceTemplate::UpdateObject(UObject * Destination,bool bForce=false)
```

[Разбор связанной реализации](symbols-0194.md#sym-193225)

<a id="sym-193420"></a>

## UDatasmithMaterialInstanceTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithMaterialInstanceTemplate.h, строка 46 · prototype

```
UE_API void UDatasmithMaterialInstanceTemplate::Load(const UObject * Source)
```

[Разбор связанной реализации](symbols-0194.md#sym-193226)

<a id="sym-193421"></a>

## UDatasmithMaterialInstanceTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithMaterialInstanceTemplate.h, строка 47 · prototype

```
UE_API bool UDatasmithMaterialInstanceTemplate::Equals(const UDatasmithObjectTemplate * Other) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193229)

<a id="sym-193422"></a>

## UDatasmithMaterialInstanceTemplate::LoadRebase

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithMaterialInstanceTemplate.h, строка 65 · prototype

```
UE_API void UDatasmithMaterialInstanceTemplate::LoadRebase(const UObject * Source,const UDatasmithObjectTemplate * BaseTemplate,bool bMergeTemplate)
```

[Разбор связанной реализации](symbols-0194.md#sym-193227)

<a id="sym-193423"></a>

## UDatasmithMaterialInstanceTemplate::HasSameBase

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithMaterialInstanceTemplate.h, строка 66 · prototype

```
UE_API bool UDatasmithMaterialInstanceTemplate::HasSameBase(const UDatasmithObjectTemplate * Other) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193230)

<a id="sym-193424"></a>

## UDatasmithMaterialInstanceTemplate::LoadAll

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithMaterialInstanceTemplate.h, строка 70 · prototype

```
UE_API void UDatasmithMaterialInstanceTemplate::LoadAll(const UObject * Source)
```

[Разбор связанной реализации](symbols-0194.md#sym-193228)

Комментарий исходника

```
Loads all the source object properties into the template, regardless if they are different from the default values or not.
```

<a id="sym-193425"></a>

## UDatasmithObjectTemplate::UDatasmithObjectTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithObjectTemplate.h, строка 18 · function

```
UDatasmithObjectTemplate::UDatasmithObjectTemplate()
```

AST · строки 18–21

```
19 Инициализирует — : UObject() , bIsActorTemplate(false)
21 Пустое тело функции.
```

<a id="sym-193426"></a>

## UDatasmithObjectTemplate::UDatasmithObjectTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithObjectTemplate.h, строка 24 · function

```
UDatasmithObjectTemplate::UDatasmithObjectTemplate(bool bInIsActorTemplate)
```

AST · строки 24–27

```
25 Инициализирует — : UObject() , bIsActorTemplate(bInIsActorTemplate)
27 Пустое тело функции.
```

<a id="sym-193427"></a>

## UDatasmithObjectTemplate::UpdateObject

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithObjectTemplate.h, строка 36 · function

```
UObject * UDatasmithObjectTemplate::UpdateObject(UObject * Destination,bool bForce=false)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 36–36

```
36 Возвращает nullptr
```

<a id="sym-193428"></a>

## UDatasmithObjectTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithObjectTemplate.h, строка 41 · function

```
void UDatasmithObjectTemplate::Load(const UObject * Source)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-193429"></a>

## UDatasmithObjectTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithObjectTemplate.h, строка 46 · function

```
bool UDatasmithObjectTemplate::Equals(const UDatasmithObjectTemplate * Other) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-193430"></a>

## UDatasmithObjectTemplate::Apply

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithObjectTemplate.h, строка 55 · prototype

```
UE_API void UDatasmithObjectTemplate::Apply(UObject * Destination,bool bForce=false)
```

[Разбор связанной реализации](symbols-0194.md#sym-193235)

Комментарий исходника

```
Updates the Destination object with the values stored in the object template
If the update is successful, replaces the object template of the Destination object with itself

@param Destination	The object to apply this template to
@param bForce		Force the update of the template on all properties, even if they were changed from the previous template values.
```

<a id="sym-193431"></a>

## UDatasmithObjectTemplate::GetDifference

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithObjectTemplate.h, строка 67 · prototype

```
UE_API UDatasmithObjectTemplate * UDatasmithObjectTemplate::GetDifference(UObject * Destination,UDatasmithObjectTemplate * Source)
```

[Разбор связанной реализации](symbols-0194.md#sym-193240)

Комментарий исходника

```
Returns the difference between the object template of the Destination object and the SourceTemplate
object template

@param Destination		The object to get the difference from
@param SourceTemplate	The object template to compare to.
```

<a id="sym-193432"></a>

## UDatasmithObjectTemplate::LoadRebase

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithObjectTemplate.h, строка 77 · function

```
void UDatasmithObjectTemplate::LoadRebase(const UObject * Source,const UDatasmithObjectTemplate * BaseTemplate,bool bLoadDiff=false)
```

Передаёт управление Load с аргументами Source. Сам вызов записан как отдельная инструкция.

AST · строки 77–77

```
77 Вызывает Load(Source)
```

<a id="sym-193433"></a>

## UDatasmithObjectTemplate::HasSameBase

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithObjectTemplate.h, строка 82 · function

```
bool UDatasmithObjectTemplate::HasSameBase(const UDatasmithObjectTemplate * Other) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 82–82

```
82 Возвращает true
```

<a id="sym-193434"></a>

## FDatasmithObjectTemplateUtils::HasObjectTemplates

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithObjectTemplate.h, строка 108 · prototype

```
UE_API bool FDatasmithObjectTemplateUtils::HasObjectTemplates(UObject * Outer)
```

[Разбор связанной реализации](symbols-0194.md#sym-193232)

<a id="sym-193435"></a>

## FDatasmithObjectTemplateUtils::FindOrCreateDatasmithUserData

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithObjectTemplate.h, строка 110 · prototype

```
UE_API class UDatasmithAssetUserData * FDatasmithObjectTemplateUtils::FindOrCreateDatasmithUserData(UObject * Outer)
```

[Разбор связанной реализации](symbols-0194.md#sym-193233)

<a id="sym-193436"></a>

## FDatasmithObjectTemplateUtils::FindOrCreateObjectTemplates

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithObjectTemplate.h, строка 112 · prototype

```
UE_API TMap<TSubclassOf<UDatasmithObjectTemplate>,TObjectPtr<UDatasmithObjectTemplate>> * FDatasmithObjectTemplateUtils::FindOrCreateObjectTemplates(UObject * Outer)
```

[Разбор связанной реализации](symbols-0194.md#sym-193234)

<a id="sym-193437"></a>

## FDatasmithObjectTemplateUtils::GetObjectTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithObjectTemplate.h, строка 114 · prototype

```
UE_API UDatasmithObjectTemplate * FDatasmithObjectTemplateUtils::GetObjectTemplate(UObject * Outer,TSubclassOf<UDatasmithObjectTemplate> Subclass)
```

[Разбор связанной реализации](symbols-0194.md#sym-193236)

<a id="sym-193438"></a>

## FDatasmithObjectTemplateUtils::GetObjectTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithObjectTemplate.h, строка 117 · function

```
T * FDatasmithObjectTemplateUtils::GetObjectTemplate(UObject * Outer)
```

AST · строки 117–120

```
119 Возвращает Cast< T >( GetObjectTemplate( Outer, T::StaticClass() ) )
```

<a id="sym-193439"></a>

## FDatasmithObjectTemplateUtils::SetObjectTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithObjectTemplate.h, строка 122 · prototype

```
UE_API void FDatasmithObjectTemplateUtils::SetObjectTemplate(UObject * Outer,UDatasmithObjectTemplate * ObjectTemplate)
```

[Разбор связанной реализации](symbols-0194.md#sym-193237)

<a id="sym-193440"></a>

## FDatasmithObjectTemplateUtils::ThreeWaySetMerge

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithObjectTemplate.h, строка 135 · prototype

```
UE_API TSet<FName> FDatasmithObjectTemplateUtils::ThreeWaySetMerge(const TSet<FName> & OldSet,const TSet<FName> & CurrentSet,const TSet<FName> & NewSet)
```

[Разбор связанной реализации](symbols-0194.md#sym-193238)

Комментарий исходника

```
Based on existing data, last import and current import, deduce resulting data that reflects User work.
 - Use values from the new set
 - Keep User-added values
 - Ignore User-removed values

@param OldSet        Previously imported set
@param CurrentSet    Data after user edition
@param NewSet        Data being imported
@return              Merged data set
```

<a id="sym-193441"></a>

## FDatasmithObjectTemplateUtils::SetsEquals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithObjectTemplate.h, строка 141 · prototype

```
UE_API bool FDatasmithObjectTemplateUtils::SetsEquals(const TSet<FName> & Left,const TSet<FName> & Right)
```

[Разбор связанной реализации](symbols-0194.md#sym-193239)

Комментарий исходника

```
Compares two sets for equality. Order has no influence.
@note: LegacyCompareEqual also check for order
```

<a id="sym-193442"></a>

## UDatasmithPointLightComponentTemplate::UDatasmithPointLightComponentTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithPointLightComponentTemplate.h, строка 18 · prototype

```
UE_API UDatasmithPointLightComponentTemplate::UDatasmithPointLightComponentTemplate()
```

[Разбор связанной реализации](symbols-0194.md#sym-193241)

<a id="sym-193443"></a>

## UDatasmithPointLightComponentTemplate::UpdateObject

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithPointLightComponentTemplate.h, строка 32 · prototype

```
UE_API UObject * UDatasmithPointLightComponentTemplate::UpdateObject(UObject * Destination,bool bForce=false)
```

[Разбор связанной реализации](symbols-0194.md#sym-193242)

<a id="sym-193444"></a>

## UDatasmithPointLightComponentTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithPointLightComponentTemplate.h, строка 33 · prototype

```
UE_API void UDatasmithPointLightComponentTemplate::Load(const UObject * Source)
```

[Разбор связанной реализации](symbols-0194.md#sym-193243)

<a id="sym-193445"></a>

## UDatasmithPointLightComponentTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithPointLightComponentTemplate.h, строка 34 · prototype

```
UE_API bool UDatasmithPointLightComponentTemplate::Equals(const UDatasmithObjectTemplate * Other) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193244)

<a id="sym-193446"></a>

## UDatasmithPostProcessVolumeTemplate::UDatasmithPostProcessVolumeTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithPostProcessVolumeTemplate.h, строка 21 · function

```
UDatasmithPostProcessVolumeTemplate::UDatasmithPostProcessVolumeTemplate()
```

AST · строки 21–23

```
22 Инициализирует — : UDatasmithObjectTemplate(true)
23 Пустое тело функции.
```

<a id="sym-193447"></a>

## UDatasmithPostProcessVolumeTemplate::UpdateObject

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithPostProcessVolumeTemplate.h, строка 34 · prototype

```
UE_API UObject * UDatasmithPostProcessVolumeTemplate::UpdateObject(UObject * Destination,bool bForce=false)
```

[Разбор связанной реализации](symbols-0194.md#sym-193245)

<a id="sym-193448"></a>

## UDatasmithPostProcessVolumeTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithPostProcessVolumeTemplate.h, строка 35 · prototype

```
UE_API void UDatasmithPostProcessVolumeTemplate::Load(const UObject * Source)
```

[Разбор связанной реализации](symbols-0194.md#sym-193246)

<a id="sym-193449"></a>

## UDatasmithPostProcessVolumeTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithPostProcessVolumeTemplate.h, строка 36 · prototype

```
UE_API bool UDatasmithPostProcessVolumeTemplate::Equals(const UDatasmithObjectTemplate * Other) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193247)

<a id="sym-193450"></a>

## UDatasmithSceneComponentTemplate::UpdateObject

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithSceneComponentTemplate.h, строка 37 · prototype

```
UE_API UObject * UDatasmithSceneComponentTemplate::UpdateObject(UObject * Destination,bool bForce=false)
```

[Разбор связанной реализации](symbols-0194.md#sym-193249)

<a id="sym-193451"></a>

## UDatasmithSceneComponentTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithSceneComponentTemplate.h, строка 38 · prototype

```
UE_API void UDatasmithSceneComponentTemplate::Load(const UObject * Source)
```

[Разбор связанной реализации](symbols-0194.md#sym-193250)

<a id="sym-193452"></a>

## UDatasmithSceneComponentTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithSceneComponentTemplate.h, строка 39 · prototype

```
UE_API bool UDatasmithSceneComponentTemplate::Equals(const UDatasmithObjectTemplate * Other) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193251)

<a id="sym-193453"></a>

## UDatasmithSkyLightComponentTemplate::UDatasmithSkyLightComponentTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithSkyLightComponentTemplate.h, строка 19 · prototype

```
UE_API UDatasmithSkyLightComponentTemplate::UDatasmithSkyLightComponentTemplate()
```

[Разбор связанной реализации](symbols-0194.md#sym-193252)

<a id="sym-193454"></a>

## UDatasmithSkyLightComponentTemplate::UpdateObject

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithSkyLightComponentTemplate.h, строка 30 · prototype

```
UE_API UObject * UDatasmithSkyLightComponentTemplate::UpdateObject(UObject * Destination,bool bForce=false)
```

[Разбор связанной реализации](symbols-0194.md#sym-193253)

<a id="sym-193455"></a>

## UDatasmithSkyLightComponentTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithSkyLightComponentTemplate.h, строка 31 · prototype

```
UE_API void UDatasmithSkyLightComponentTemplate::Load(const UObject * Source)
```

[Разбор связанной реализации](symbols-0194.md#sym-193254)

<a id="sym-193456"></a>

## UDatasmithSkyLightComponentTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithSkyLightComponentTemplate.h, строка 32 · prototype

```
UE_API bool UDatasmithSkyLightComponentTemplate::Equals(const UDatasmithObjectTemplate * Other) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193255)

<a id="sym-193457"></a>

## UDatasmithSpotLightComponentTemplate::UDatasmithSpotLightComponentTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithSpotLightComponentTemplate.h, строка 15 · prototype

```
UDatasmithSpotLightComponentTemplate::UDatasmithSpotLightComponentTemplate()
```

[Разбор связанной реализации](symbols-0194.md#sym-193256)

<a id="sym-193458"></a>

## UDatasmithSpotLightComponentTemplate::UpdateObject

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithSpotLightComponentTemplate.h, строка 23 · prototype

```
UObject * UDatasmithSpotLightComponentTemplate::UpdateObject(UObject * Destination,bool bForce=false)
```

[Разбор связанной реализации](symbols-0194.md#sym-193257)

<a id="sym-193459"></a>

## UDatasmithSpotLightComponentTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithSpotLightComponentTemplate.h, строка 24 · prototype

```
void UDatasmithSpotLightComponentTemplate::Load(const UObject * Source)
```

[Разбор связанной реализации](symbols-0194.md#sym-193258)

<a id="sym-193460"></a>

## UDatasmithSpotLightComponentTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithSpotLightComponentTemplate.h, строка 25 · prototype

```
bool UDatasmithSpotLightComponentTemplate::Equals(const UDatasmithObjectTemplate * Other) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193259)

<a id="sym-193461"></a>

## UDatasmithStaticMeshComponentTemplate::UpdateObject

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithStaticMeshComponentTemplate.h, строка 24 · prototype

```
UE_API UObject * UDatasmithStaticMeshComponentTemplate::UpdateObject(UObject * Destination,bool bForce=false)
```

[Разбор связанной реализации](symbols-0194.md#sym-193260)

<a id="sym-193462"></a>

## UDatasmithStaticMeshComponentTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithStaticMeshComponentTemplate.h, строка 25 · prototype

```
UE_API void UDatasmithStaticMeshComponentTemplate::Load(const UObject * Source)
```

[Разбор связанной реализации](symbols-0194.md#sym-193261)

<a id="sym-193463"></a>

## UDatasmithStaticMeshComponentTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithStaticMeshComponentTemplate.h, строка 26 · prototype

```
UE_API bool UDatasmithStaticMeshComponentTemplate::Equals(const UDatasmithObjectTemplate * Other) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193262)

<a id="sym-193464"></a>

## FDatasmithMeshBuildSettingsTemplate::FDatasmithMeshBuildSettingsTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithStaticMeshTemplate.h, строка 53 · prototype

```
UE_API FDatasmithMeshBuildSettingsTemplate::FDatasmithMeshBuildSettingsTemplate()
```

[Разбор связанной реализации](symbols-0194.md#sym-193263)

<a id="sym-193465"></a>

## FDatasmithMeshBuildSettingsTemplate::Apply

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithStaticMeshTemplate.h, строка 55 · prototype

```
UE_API void FDatasmithMeshBuildSettingsTemplate::Apply(FMeshBuildSettings * Destination,FDatasmithMeshBuildSettingsTemplate * PreviousTemplate)
```

[Разбор связанной реализации](symbols-0194.md#sym-193264)

<a id="sym-193466"></a>

## FDatasmithMeshBuildSettingsTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithStaticMeshTemplate.h, строка 56 · prototype

```
UE_API void FDatasmithMeshBuildSettingsTemplate::Load(const FMeshBuildSettings & Source)
```

[Разбор связанной реализации](symbols-0194.md#sym-193265)

<a id="sym-193467"></a>

## FDatasmithMeshBuildSettingsTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithStaticMeshTemplate.h, строка 57 · prototype

```
UE_API bool FDatasmithMeshBuildSettingsTemplate::Equals(const FDatasmithMeshBuildSettingsTemplate & Other) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193266)

<a id="sym-193468"></a>

## FDatasmithStaticMaterialTemplate::FDatasmithStaticMaterialTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithStaticMeshTemplate.h, строка 66 · prototype

```
UE_API FDatasmithStaticMaterialTemplate::FDatasmithStaticMaterialTemplate()
```

[Разбор связанной реализации](symbols-0194.md#sym-193267)

<a id="sym-193469"></a>

## FDatasmithStaticMaterialTemplate::Apply

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithStaticMeshTemplate.h, строка 74 · prototype

```
UE_API void FDatasmithStaticMaterialTemplate::Apply(FStaticMaterial * Destination,FDatasmithStaticMaterialTemplate * PreviousTemplate)
```

[Разбор связанной реализации](symbols-0194.md#sym-193268)

<a id="sym-193470"></a>

## FDatasmithStaticMaterialTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithStaticMeshTemplate.h, строка 75 · prototype

```
UE_API void FDatasmithStaticMaterialTemplate::Load(const FStaticMaterial & Source)
```

[Разбор связанной реализации](symbols-0194.md#sym-193269)

<a id="sym-193471"></a>

## FDatasmithStaticMaterialTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithStaticMeshTemplate.h, строка 76 · prototype

```
UE_API bool FDatasmithStaticMaterialTemplate::Equals(const FDatasmithStaticMaterialTemplate & Other) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193270)

<a id="sym-193472"></a>

## FDatasmithMeshSectionInfoTemplate::FDatasmithMeshSectionInfoTemplate

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithStaticMeshTemplate.h, строка 85 · prototype

```
UE_API FDatasmithMeshSectionInfoTemplate::FDatasmithMeshSectionInfoTemplate()
```

[Разбор связанной реализации](symbols-0194.md#sym-193271)

<a id="sym-193473"></a>

## FDatasmithMeshSectionInfoTemplate::Apply

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithStaticMeshTemplate.h, строка 90 · prototype

```
UE_API void FDatasmithMeshSectionInfoTemplate::Apply(FMeshSectionInfo * Destination,FDatasmithMeshSectionInfoTemplate * PreviousTemplate)
```

[Разбор связанной реализации](symbols-0194.md#sym-193272)

<a id="sym-193474"></a>

## FDatasmithMeshSectionInfoTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithStaticMeshTemplate.h, строка 91 · prototype

```
UE_API void FDatasmithMeshSectionInfoTemplate::Load(const FMeshSectionInfo & Source)
```

[Разбор связанной реализации](symbols-0194.md#sym-193273)

<a id="sym-193475"></a>

## FDatasmithMeshSectionInfoTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithStaticMeshTemplate.h, строка 92 · prototype

```
UE_API bool FDatasmithMeshSectionInfoTemplate::Equals(const FDatasmithMeshSectionInfoTemplate & Other) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193274)

<a id="sym-193476"></a>

## FDatasmithMeshSectionInfoMapTemplate::Apply

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithStaticMeshTemplate.h, строка 103 · prototype

```
UE_API void FDatasmithMeshSectionInfoMapTemplate::Apply(FMeshSectionInfoMap * Destination,FDatasmithMeshSectionInfoMapTemplate * PreviousTemplate)
```

[Разбор связанной реализации](symbols-0194.md#sym-193275)

<a id="sym-193477"></a>

## FDatasmithMeshSectionInfoMapTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithStaticMeshTemplate.h, строка 104 · prototype

```
UE_API void FDatasmithMeshSectionInfoMapTemplate::Load(const FMeshSectionInfoMap & Source)
```

[Разбор связанной реализации](symbols-0194.md#sym-193276)

<a id="sym-193478"></a>

## FDatasmithMeshSectionInfoMapTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithStaticMeshTemplate.h, строка 105 · prototype

```
UE_API bool FDatasmithMeshSectionInfoMapTemplate::Equals(const FDatasmithMeshSectionInfoMapTemplate & Other) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193277)

<a id="sym-193479"></a>

## UDatasmithStaticMeshTemplate::UpdateObject

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithStaticMeshTemplate.h, строка 114 · prototype

```
UE_API UObject * UDatasmithStaticMeshTemplate::UpdateObject(UObject * Destination,bool bForce=false)
```

[Разбор связанной реализации](symbols-0194.md#sym-193278)

<a id="sym-193480"></a>

## UDatasmithStaticMeshTemplate::Load

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithStaticMeshTemplate.h, строка 115 · prototype

```
UE_API void UDatasmithStaticMeshTemplate::Load(const UObject * Source)
```

[Разбор связанной реализации](symbols-0194.md#sym-193279)

<a id="sym-193481"></a>

## UDatasmithStaticMeshTemplate::Equals

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/Public/ObjectTemplates/DatasmithStaticMeshTemplate.h, строка 116 · prototype

```
UE_API bool UDatasmithStaticMeshTemplate::Equals(const UDatasmithObjectTemplate * Other) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193280)

<a id="sym-193482"></a>

## UAssetDefinition_DatasmithScene::GetAssetDisplayName

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/AssetDefinition_DatasmithScene.cpp, строка 18 · function

```
FText UAssetDefinition_DatasmithScene::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetTypeActions_DatasmithScene_Name", "Datasmith Scene". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("AssetTypeActions_DatasmithScene_Name", "Datasmith Scene")
```

<a id="sym-193483"></a>

## UAssetDefinition_DatasmithScene::GetAssetClass

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/AssetDefinition_DatasmithScene.cpp, строка 23 · function

```
TSoftClassPtr<UObject> UAssetDefinition_DatasmithScene::GetAssetClass() const
```

Возвращает результат UDatasmithScene::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает UDatasmithScene::StaticClass()
```

<a id="sym-193484"></a>

## UAssetDefinition_DatasmithScene::OpenAssets

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/AssetDefinition_DatasmithScene.cpp, строка 28 · function

```
EAssetCommandResult UAssetDefinition_DatasmithScene::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 28–45

```
30 Объявляет — FOnCreateDatasmithSceneEditor DatasmithSceneEditorHandler = IDatasmithContentEditorModule::Get().GetDatasmithSceneEditorHandler();
32 Если (DatasmithSceneEditorHandler.IsBound() == false)
34   Вызывает FSimpleAssetEditor::CreateEditor(EToolkitMode::Standalone, OpenArgs.ToolkitHost, OpenArgs.LoadObjects<UObject>())
35   Возвращает EAssetCommandResult::Handled
38 Перебор — for (UDatasmithScene* DatasmithScene : OpenArgs.LoadObjects<UDatasmithScene>())
40   Вызывает DatasmithSceneEditorHandler.ExecuteIfBound(EToolkitMode::Standalone, OpenArgs.ToolkitHost, DatasmithScene)
43 Возвращает EAssetCommandResult::Handled
```

<a id="sym-193485"></a>

## UAssetDefinition_DatasmithScene::GetAssetCategories

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/AssetDefinition_DatasmithScene.cpp, строка 47 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DatasmithScene::GetAssetCategories() const
```

AST · строки 47–51

```
49 Объявляет — static const auto Categories = { FAssetCategoryPath(NSLOCTEXT("DatasmithContentEditorModule", "DatasmithContentAssetCategory", "Datasmith")) };
50 Возвращает Categories
```

<a id="sym-193486"></a>

## MenuExtension_DatasmithScene::OpenAssetEditor

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/AssetDefinition_DatasmithScene.cpp, строка 56 · function

```
void MenuExtension_DatasmithScene::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor)
```

AST · строки 56–79

```
58 Если (InObjects.Num() == 0)
60   Завершает вызов без значения
63 Объявляет — FOnCreateDatasmithSceneEditor DatasmithSceneEditorHandler = IDatasmithContentEditorModule::Get().GetDatasmithSceneEditorHandler();
65 Если (DatasmithSceneEditorHandler.IsBound() == false)
67   Вызывает FSimpleAssetEditor::CreateEditor(EToolkitMode::Standalone, EditWithinLevelEditor, InObjects)
68   Завершает вызов без значения
71 Перебор — for (UObject* Object : InObjects)
73   Объявляет — UDatasmithScene* DatasmithScene = Cast<UDatasmithScene>(Object);
74   Если (DatasmithScene != nullptr)
76     Вызывает DatasmithSceneEditorHandler.ExecuteIfBound(EToolkitMode::Standalone, EditWithinLevelEditor, DatasmithScene)
```

<a id="sym-193487"></a>

## MenuExtension_DatasmithScene::ExecuteToggleDirectLinkAutoReimport

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/AssetDefinition_DatasmithScene.cpp, строка 81 · function

```
void MenuExtension_DatasmithScene::ExecuteToggleDirectLinkAutoReimport(const TArray<TWeakObjectPtr<UDatasmithScene>> & Scenes,bool bEnabled)
```

AST · строки 81–92

```
83 Объявляет — const IDatasmithContentEditorModule& DatasmithContentEditorModule = IDatasmithContentEditorModule::Get();
85 Перебор — for (const TWeakObjectPtr<class UDatasmithScene>& Scene : Scenes)
87   Если (Scene.IsValid())
89     Вызывает DatasmithContentEditorModule.SetAssetAutoReimport(Scene.Get(), bEnabled)
```

<a id="sym-193488"></a>

## MenuExtension_DatasmithScene::FilterByDirectLinkAutoReimportSupport

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/AssetDefinition_DatasmithScene.cpp, строка 94 · function

```
void MenuExtension_DatasmithScene::FilterByDirectLinkAutoReimportSupport(TArray<UDatasmithScene * > & Scenes)
```

AST · строки 94–107

```
96 Объявляет — const IDatasmithContentEditorModule& DatasmithContentEditorModule = IDatasmithContentEditorModule::Get();
98 Цикл — for (int32 SceneIndex = Scenes.Num() - 1; SceneIndex >= 0; --SceneIndex)
100   Объявляет — const bool bIsReimportAvailable = DatasmithContentEditorModule.IsAssetAutoReimportAvailable(Scenes[SceneIndex]).Get(false);
101   Если (bIsReimportAvailable)
103     Переходит к следующей итерации — continue;
105   Вызывает Scenes.RemoveAtSwap(SceneIndex)
```

<a id="sym-193489"></a>

## MenuExtension_DatasmithScene::__anonadc1b92f0102

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/AssetDefinition_DatasmithScene.cpp, строка 109 · function

```
MenuExtension_DatasmithScene::__anonadc1b92f0102
```

Лямбда AST · строки 109–153

```
109 Захват лямбды — []
110 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UDatasmithScene::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { // todo: investigate if it's possible to check AutoReimport availability/state without loading the DatasmithScene asset // so that loading would be done only when action(ExecuteToggleDirectLinkAutoReimport) is executed TArray<UDatasmithScene*> Scenes = CBContext->LoadSelectedObjects<UDatasmithScene>(); FilterByDirectLinkAutoReimportSupport(Scenes); const bool bHasCanExecuteAutoReimport = Scenes.Num() > 0; bool bHasAutoReimportEnabled = false; const IDatasmithContentEditorModule& DatasmithContentEditorModule = IDatasmithContentEditorModule::Get(); for (UDatasmithScene* Scene : Scenes) { bHasAutoReimportEnabled = DatasmithContentEditorModule.IsAssetAutoReimportEnabled(Scene).Get(false); if (bHasAutoReimportEnabled) { break; } } const TAttribute<FText> Label = LOCTEXT("DatasmithScene_ToggleDirectLinkAutoReimport", "Direct Link Auto-Reimport"); const TAttribute<FText> ToolTip = LOCTEXT("DatasmithScene_ToggleDirectLinkAutoReimportTooltip", "Toggle Direct Link Auto-Reimport for all selected Datasmith Scenes."); const FSlateIcon Icon = FSlateIcon(FDatasmithContentEditorStyle::GetStyleSetName(), "DatasmithContent.AutoReimportGrayscale"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda([Scenes = TArray<TWeakObjectPtr<UDatasmithScene>>(Scenes), bHasAutoReimportEnabled](const FToolMenuContext& Context) { ExecuteToggleDirectLinkAutoReimport(Scenes, !bHasAutoReimportEnabled); }); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateLambda([bHasCanExecuteAutoReimport](const FToolMenuContext& Context) { return bHasCanExecuteAutoReimport; }); UIAction.GetActionCheckState = FToolMenuGetActionCheckState::CreateLambda([bHasAutoReimportEnabled](const FToolMenuContext& Context) { return bHasAutoReimportEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }); InSection.AddMenuEntry("DatasmithScene_ToggleDirectLinkAutoReimport", Label, ToolTip, Icon, UIAction, EUserInterfaceActionType::Check); } })); }))
```

<a id="sym-193490"></a>

## MenuExtension_DatasmithScene::__anonadc1b92f0102::__anonadc1b92f0202

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/AssetDefinition_DatasmithScene.cpp, строка 111 · function

```
MenuExtension_DatasmithScene::__anonadc1b92f0102::__anonadc1b92f0202()
```

Лямбда AST · строки 111–152

```
110 Захват лямбды — []
112 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
113 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UDatasmithScene::StaticClass());
115 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
116 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { // todo: investigate if it's possible to check AutoReimport availability/state without loading the DatasmithScene asset // so that loading would be done only when action(ExecuteToggleDirectLinkAutoReimport) is executed TArray<UDatasmithScene*> Scenes = CBContext->LoadSelectedObjects<UDatasmithScene>(); FilterByDirectLinkAutoReimportSupport(Scenes); const bool bHasCanExecuteAutoReimport = Scenes.Num() > 0; bool bHasAutoReimportEnabled = false; const IDatasmithContentEditorModule& DatasmithContentEditorModule = IDatasmithContentEditorModule::Get(); for (UDatasmithScene* Scene : Scenes) { bHasAutoReimportEnabled = DatasmithContentEditorModule.IsAssetAutoReimportEnabled(Scene).Get(false); if (bHasAutoReimportEnabled) { break; } } const TAttribute<FText> Label = LOCTEXT("DatasmithScene_ToggleDirectLinkAutoReimport", "Direct Link Auto-Reimport"); const TAttribute<FText> ToolTip = LOCTEXT("DatasmithScene_ToggleDirectLinkAutoReimportTooltip", "Toggle Direct Link Auto-Reimport for all selected Datasmith Scenes."); const FSlateIcon Icon = FSlateIcon(FDatasmithContentEditorStyle::GetStyleSetName(), "DatasmithContent.AutoReimportGrayscale"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda([Scenes = TArray<TWeakObjectPtr<UDatasmithScene>>(Scenes), bHasAutoReimportEnabled](const FToolMenuContext& Context) { ExecuteToggleDirectLinkAutoReimport(Scenes, !bHasAutoReimportEnabled); }); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateLambda([bHasCanExecuteAutoReimport](const FToolMenuContext& Context) { return bHasCanExecuteAutoReimport; }); UIAction.GetActionCheckState = FToolMenuGetActionCheckState::CreateLambda([bHasAutoReimportEnabled](const FToolMenuContext& Context) { return bHasAutoReimportEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }); InSection.AddMenuEntry("DatasmithScene_ToggleDirectLinkAutoReimport", Label, ToolTip, Icon, UIAction, EUserInterfaceActionType::Check); } }))
```

<a id="sym-193491"></a>

## MenuExtension_DatasmithScene::__anonadc1b92f0102::__anonadc1b92f0202::__anonadc1b92f0302

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/AssetDefinition_DatasmithScene.cpp, строка 117 · function

```
MenuExtension_DatasmithScene::__anonadc1b92f0102::__anonadc1b92f0202::__anonadc1b92f0302(FToolMenuSection& InSection)
```

Лямбда AST · строки 117–151

```
116 Захват лямбды — []
118 Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
122   Объявляет — TArray<UDatasmithScene*> Scenes = CBContext->LoadSelectedObjects<UDatasmithScene>();
124   Вызывает FilterByDirectLinkAutoReimportSupport(Scenes)
126   Объявляет — const bool bHasCanExecuteAutoReimport = Scenes.Num() > 0;
128   Объявляет — bool bHasAutoReimportEnabled = false;
129   Объявляет — const IDatasmithContentEditorModule& DatasmithContentEditorModule = IDatasmithContentEditorModule::Get();
130   Перебор — for (UDatasmithScene* Scene : Scenes)
132     Записывает в bHasAutoReimportEnabled значение DatasmithContentEditorModule.IsAssetAutoReimportEnabled(Scene).Get(false)
133     Если (bHasAutoReimportEnabled)
135       Выходит из ближайшего цикла или switch — break;
139   Объявляет — const TAttribute<FText> Label = LOCTEXT("DatasmithScene_ToggleDirectLinkAutoReimport", "Direct Link Auto-Reimport");
140   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("DatasmithScene_ToggleDirectLinkAutoReimportTooltip", "Toggle Direct Link Auto-Reimport for all selected Datasmith Scenes.");
141   Объявляет — const FSlateIcon Icon = FSlateIcon(FDatasmithContentEditorStyle::GetStyleSetName(), "DatasmithContent.AutoReimportGrayscale");
143   Объявляет — FToolUIAction UIAction;
144   Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([Scenes = TArray<TWeakObjectPtr<UDatasmithScene>>(Scenes), bHasAutoReimportEnabled](const FToolMenuContext& Context) { ExecuteToggleDirectLinkAutoReimport(Scenes, !bHasAutoReimportEnabled); })
145   Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateLambda([bHasCanExecuteAutoReimport](const FToolMenuContext& Context) { return bHasCanExecuteAutoReimport; })
146   Записывает в UIAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateLambda([bHasAutoReimportEnabled](const FToolMenuContext& Context) { return bHasAutoReimportEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
148   Вызывает InSection.AddMenuEntry("DatasmithScene_ToggleDirectLinkAutoReimport", Label, ToolTip, Icon, UIAction, EUserInterfaceActionType::Check)
```

<a id="sym-193492"></a>

## MenuExtension_DatasmithScene::__anonadc1b92f0102::__anonadc1b92f0202::__anonadc1b92f0302::__anonadc1b92f0402

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/AssetDefinition_DatasmithScene.cpp, строка 144 · function

```
MenuExtension_DatasmithScene::__anonadc1b92f0102::__anonadc1b92f0202::__anonadc1b92f0302::__anonadc1b92f0402(const FToolMenuContext& Context)
```

Лямбда AST · строки 144–144

```
144 Захват лямбды — [Scenes = TArray<TWeakObjectPtr<UDatasmithScene>>(Scenes), bHasAutoReimportEnabled]
144 Вызывает ExecuteToggleDirectLinkAutoReimport(Scenes, !bHasAutoReimportEnabled)
```

<a id="sym-193493"></a>

## MenuExtension_DatasmithScene::__anonadc1b92f0102::__anonadc1b92f0202::__anonadc1b92f0302::__anonadc1b92f0502

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/AssetDefinition_DatasmithScene.cpp, строка 145 · function

```
MenuExtension_DatasmithScene::__anonadc1b92f0102::__anonadc1b92f0202::__anonadc1b92f0302::__anonadc1b92f0502(const FToolMenuContext& Context)
```

Лямбда AST · строки 145–145

```
145 Захват лямбды — [bHasCanExecuteAutoReimport]
145 Возвращает bHasCanExecuteAutoReimport
```

<a id="sym-193494"></a>

## MenuExtension_DatasmithScene::__anonadc1b92f0102::__anonadc1b92f0202::__anonadc1b92f0302::__anonadc1b92f0602

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/AssetDefinition_DatasmithScene.cpp, строка 146 · function

```
MenuExtension_DatasmithScene::__anonadc1b92f0102::__anonadc1b92f0202::__anonadc1b92f0302::__anonadc1b92f0602(const FToolMenuContext& Context)
```

Лямбда AST · строки 146–146

```
146 Захват лямбды — [bHasAutoReimportEnabled]
146 Возвращает bHasAutoReimportEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-193495"></a>

## UAssetDefinition_DatasmithScene::GetAssetDisplayName

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/AssetDefinition_DatasmithScene.h, строка 18 · prototype

```
FText UAssetDefinition_DatasmithScene::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0194.md#sym-193482)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-193496"></a>

## UAssetDefinition_DatasmithScene::GetAssetColor

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/AssetDefinition_DatasmithScene.h, строка 19 · function

```
FLinearColor UAssetDefinition_DatasmithScene::GetAssetColor() const
```

Возвращает результат FColor с аргументами 0, 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает FColor(0, 0, 0)
```

<a id="sym-193497"></a>

## UAssetDefinition_DatasmithScene::GetAssetClass

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/AssetDefinition_DatasmithScene.h, строка 20 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_DatasmithScene::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0194.md#sym-193483)

<a id="sym-193498"></a>

## UAssetDefinition_DatasmithScene::OpenAssets

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/AssetDefinition_DatasmithScene.h, строка 21 · prototype

```
EAssetCommandResult UAssetDefinition_DatasmithScene::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193484)

<a id="sym-193499"></a>

## UAssetDefinition_DatasmithScene::GetAssetCategories

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/AssetDefinition_DatasmithScene.h, строка 22 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DatasmithScene::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0194.md#sym-193485)

<a id="sym-193500"></a>

## UAssetDefinition_DatasmithScene::CanImport

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/AssetDefinition_DatasmithScene.h, строка 23 · function

```
bool UAssetDefinition_DatasmithScene::CanImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-193501"></a>

## FDatasmithAreaLightActorDetailsPanel::FDatasmithAreaLightActorDetailsPanel

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithAreaLightActorDetailsPanel.cpp, строка 27 · function

```
FDatasmithAreaLightActorDetailsPanel::FDatasmithAreaLightActorDetailsPanel()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-193502"></a>

## FDatasmithAreaLightActorDetailsPanel::MakeInstance

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithAreaLightActorDetailsPanel.cpp, строка 31 · function

```
TSharedRef<IDetailCustomization> FDatasmithAreaLightActorDetailsPanel::MakeInstance()
```

AST · строки 31–34

```
33 Возвращает MakeShared< FDatasmithAreaLightActorDetailsPanel >()
```

<a id="sym-193503"></a>

## FDatasmithAreaLightActorDetailsPanel::CustomizeDetails

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithAreaLightActorDetailsPanel.cpp, строка 36 · function

```
void FDatasmithAreaLightActorDetailsPanel::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 36–43

```
38 Объявляет — IDetailCategoryBuilder& TransformCategory = DetailBuilder.EditCategory("TransformCommon", LOCTEXT("TransformCommonCategory", "Transform"), ECategoryPriority::Transform);
39 Объявляет — TSharedPtr<IPropertyHandle> MobilityHandle = DetailBuilder.GetProperty("Mobility");
41 Объявляет — uint8 RestrictedMobilityBits = 0u;
42 Вызывает TransformCategory.AddCustomBuilder(MakeShared<FMobilityCustomization>(MobilityHandle, RestrictedMobilityBits, true /* bForLight */))
```

<a id="sym-193504"></a>

## FDatasmithAreaLightActorDetailsPanel::FDatasmithAreaLightActorDetailsPanel

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithAreaLightActorDetailsPanel.h, строка 14 · prototype

```
FDatasmithAreaLightActorDetailsPanel::FDatasmithAreaLightActorDetailsPanel()
```

[Разбор связанной реализации](symbols-0194.md#sym-193501)

<a id="sym-193505"></a>

## FDatasmithAreaLightActorDetailsPanel::MakeInstance

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithAreaLightActorDetailsPanel.h, строка 17 · prototype

```
TSharedRef<IDetailCustomization> FDatasmithAreaLightActorDetailsPanel::MakeInstance()
```

[Разбор связанной реализации](symbols-0194.md#sym-193502)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-193506"></a>

## FDatasmithAreaLightActorDetailsPanel::CustomizeDetails

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithAreaLightActorDetailsPanel.h, строка 20 · prototype

```
void FDatasmithAreaLightActorDetailsPanel::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0194.md#sym-193503)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-193507"></a>

## FDatasmithContentEditorModule::StartupModule

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorModule.cpp, строка 27 · function

```
void FDatasmithContentEditorModule::StartupModule()
```

AST · строки 27–37

```
30 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked< FPropertyEditorModule >( TEXT("PropertyEditor") );
31 Вызывает PropertyModule.RegisterCustomClassLayout( TEXT("DatasmithSceneActor"), FOnGetDetailCustomizationInstance::CreateStatic( &FDatasmithSceneActorDetailsPanel::MakeInstance ) )
32 Вызывает PropertyModule.RegisterCustomClassLayout( TEXT("DatasmithAreaLightActor"), FOnGetDetailCustomizationInstance::CreateStatic(&FDatasmithAreaLightActorDetailsPanel::MakeInstance))
34 Вызывает FDatasmithContentEditorStyle::Initialize()
36 Вызывает RegisterDetailCustomization()
```

<a id="sym-193508"></a>

## FDatasmithContentEditorModule::ShutdownModule

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorModule.cpp, строка 39 · function

```
void FDatasmithContentEditorModule::ShutdownModule()
```

AST · строки 39–53

```
42 Если ( FModuleManager::Get().IsModuleLoaded( TEXT("PropertyEditor") ) )
44   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked< FPropertyEditorModule >( TEXT("PropertyEditor") );
45   Вызывает PropertyModule.UnregisterCustomClassLayout( TEXT("DatasmithSceneActor") )
46   Вызывает PropertyModule.NotifyCustomizationModuleChanged()
50 Вызывает FDatasmithContentEditorStyle::Shutdown()
52 Вызывает UnregisterDetailCustomization()
```

<a id="sym-193509"></a>

## FDatasmithContentEditorModule::RegisterSpawnDatasmithSceneActorsHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorModule.cpp, строка 55 · function

```
void FDatasmithContentEditorModule::RegisterSpawnDatasmithSceneActorsHandler(FOnSpawnDatasmithSceneActors InSpawnActorsDelegate)
```

Выполняет присваивание SpawnActorsDelegate из InSpawnActorsDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–58

```
57 Записывает в SpawnActorsDelegate значение InSpawnActorsDelegate
```

<a id="sym-193510"></a>

## FDatasmithContentEditorModule::UnregisterSpawnDatasmithSceneActorsHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorModule.cpp, строка 60 · function

```
void FDatasmithContentEditorModule::UnregisterSpawnDatasmithSceneActorsHandler(FOnSpawnDatasmithSceneActors InSpawnActorsDelegate)
```

Передаёт управление SpawnActorsDelegate.Unbind без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает SpawnActorsDelegate.Unbind()
```

<a id="sym-193511"></a>

## FDatasmithContentEditorModule::GetSpawnDatasmithSceneActorsHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorModule.cpp, строка 65 · function

```
FOnSpawnDatasmithSceneActors FDatasmithContentEditorModule::GetSpawnDatasmithSceneActorsHandler() const
```

AST · строки 65–68

```
67 Возвращает SpawnActorsDelegate
```

<a id="sym-193512"></a>

## FDatasmithContentEditorModule::RegisterDatasmithSceneEditorHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorModule.cpp, строка 70 · function

```
void FDatasmithContentEditorModule::RegisterDatasmithSceneEditorHandler(FOnCreateDatasmithSceneEditor InCreateDatasmithSceneEditorDelegate)
```

Выполняет присваивание CreateDatasmithSceneEditorDelegate из InCreateDatasmithSceneEditorDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–73

```
72 Записывает в CreateDatasmithSceneEditorDelegate значение InCreateDatasmithSceneEditorDelegate
```

<a id="sym-193513"></a>

## FDatasmithContentEditorModule::UnregisterDatasmithSceneEditorHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorModule.cpp, строка 75 · function

```
void FDatasmithContentEditorModule::UnregisterDatasmithSceneEditorHandler(FOnCreateDatasmithSceneEditor InCreateDatasmithSceneEditor)
```

AST · строки 75–81

```
77 Если (CreateDatasmithSceneEditorDelegate.IsBound() && InCreateDatasmithSceneEditor.GetHandle() == CreateDatasmithSceneEditorDelegate.GetHandle())
79   Вызывает CreateDatasmithSceneEditorDelegate.Unbind()
```

<a id="sym-193514"></a>

## FDatasmithContentEditorModule::GetDatasmithSceneEditorHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorModule.cpp, строка 83 · function

```
FOnCreateDatasmithSceneEditor FDatasmithContentEditorModule::GetDatasmithSceneEditorHandler() const
```

AST · строки 83–86

```
85 Возвращает CreateDatasmithSceneEditorDelegate
```

<a id="sym-193515"></a>

## FDatasmithContentEditorModule::RegisterDatasmithImporter

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorModule.cpp, строка 88 · function

```
void FDatasmithContentEditorModule::RegisterDatasmithImporter(const void * Registrar,const FImporterDescription & ImporterDescription)
```

AST · строки 88–91

```
90 Записывает в DatasmithImporterMap.Add(Registrar) значение ImporterDescription
```

<a id="sym-193516"></a>

## FDatasmithContentEditorModule::UnregisterDatasmithImporter

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorModule.cpp, строка 93 · function

```
void FDatasmithContentEditorModule::UnregisterDatasmithImporter(const void * Registrar)
```

Передаёт управление DatasmithImporterMap.Remove с аргументами Registrar. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает DatasmithImporterMap.Remove(Registrar)
```

<a id="sym-193517"></a>

## FDatasmithContentEditorModule::GetDatasmithImporters

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorModule.cpp, строка 98 · function

```
TArray<FImporterDescription> FDatasmithContentEditorModule::GetDatasmithImporters()
```

AST · строки 98–108

```
100 Объявляет — TArray<FImporterDescription> Result;
102 Перебор — for (const auto& ImporterDescriptionEntry : DatasmithImporterMap)
104   Вызывает Result.Add(ImporterDescriptionEntry.Value)
107 Возвращает Result
```

<a id="sym-193518"></a>

## FDatasmithContentEditorModule::RegisterSetAssetAutoReimportHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorModule.cpp, строка 110 · function

```
void FDatasmithContentEditorModule::RegisterSetAssetAutoReimportHandler(FOnSetAssetAutoReimport && SetAssetAutoReimportDelegate)
```

AST · строки 110–113

```
112 Записывает в SetAssetAutoReimportHandler значение MoveTemp(SetAssetAutoReimportDelegate)
```

<a id="sym-193519"></a>

## FDatasmithContentEditorModule::UnregisterSetAssetAutoReimportHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorModule.cpp, строка 115 · function

```
void FDatasmithContentEditorModule::UnregisterSetAssetAutoReimportHandler(FDelegateHandle InHandle)
```

AST · строки 115–121

```
117 Если (SetAssetAutoReimportHandler.GetHandle() == InHandle)
119   Вызывает SetAssetAutoReimportHandler.Unbind()
```

<a id="sym-193520"></a>

## FDatasmithContentEditorModule::SetAssetAutoReimport

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorModule.cpp, строка 123 · function

```
TOptional<bool> FDatasmithContentEditorModule::SetAssetAutoReimport(UObject * Asset,bool bEnabled) const
```

AST · строки 123–131

```
125 Если (SetAssetAutoReimportHandler.IsBound())
127   Возвращает SetAssetAutoReimportHandler.Execute(Asset, bEnabled)
130 Возвращает TOptional<bool>()
```

<a id="sym-193521"></a>

## FDatasmithContentEditorModule::RegisterIsAssetAutoReimportAvailableHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorModule.cpp, строка 133 · function

```
void FDatasmithContentEditorModule::RegisterIsAssetAutoReimportAvailableHandler(FOnIsAssetAutoReimportAvailable && IsAssetAutoReimportAvailableDelegate)
```

AST · строки 133–136

```
135 Записывает в IsAssetAutoReimportAvailableHandler значение MoveTemp(IsAssetAutoReimportAvailableDelegate)
```

<a id="sym-193522"></a>

## FDatasmithContentEditorModule::UnregisterIsAssetAutoReimportAvailableHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorModule.cpp, строка 138 · function

```
void FDatasmithContentEditorModule::UnregisterIsAssetAutoReimportAvailableHandler(FDelegateHandle InHandle)
```

AST · строки 138–144

```
140 Если (IsAssetAutoReimportAvailableHandler.GetHandle() == InHandle)
142   Вызывает IsAssetAutoReimportAvailableHandler.Unbind()
```

<a id="sym-193523"></a>

## FDatasmithContentEditorModule::IsAssetAutoReimportAvailable

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorModule.cpp, строка 146 · function

```
TOptional<bool> FDatasmithContentEditorModule::IsAssetAutoReimportAvailable(UObject * Asset) const
```

AST · строки 146–154

```
148 Если (IsAssetAutoReimportAvailableHandler.IsBound())
150   Возвращает IsAssetAutoReimportAvailableHandler.Execute(Asset)
153 Возвращает TOptional<bool>()
```

<a id="sym-193524"></a>

## FDatasmithContentEditorModule::RegisterIsAssetAutoReimportEnabledHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorModule.cpp, строка 156 · function

```
void FDatasmithContentEditorModule::RegisterIsAssetAutoReimportEnabledHandler(FOnIsAssetAutoReimportEnabled && IsAssetAutoReimportEnabledDelegate)
```

AST · строки 156–159

```
158 Записывает в IsAssetAutoReimportEnabledHandler значение MoveTemp(IsAssetAutoReimportEnabledDelegate)
```

<a id="sym-193525"></a>

## FDatasmithContentEditorModule::UnregisterIsAssetAutoReimportEnabledHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorModule.cpp, строка 161 · function

```
void FDatasmithContentEditorModule::UnregisterIsAssetAutoReimportEnabledHandler(FDelegateHandle InHandle)
```

AST · строки 161–167

```
163 Если (IsAssetAutoReimportEnabledHandler.GetHandle() == InHandle)
165   Вызывает IsAssetAutoReimportEnabledHandler.Unbind()
```

<a id="sym-193526"></a>

## FDatasmithContentEditorModule::IsAssetAutoReimportEnabled

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorModule.cpp, строка 169 · function

```
TOptional<bool> FDatasmithContentEditorModule::IsAssetAutoReimportEnabled(UObject * Asset) const
```

AST · строки 169–177

```
171 Если (IsAssetAutoReimportEnabledHandler.IsBound())
173   Возвращает IsAssetAutoReimportEnabledHandler.Execute(Asset)
176 Возвращает TOptional<bool>()
```

<a id="sym-193527"></a>

## FDatasmithContentEditorModule::RegisterBrowseExternalSourceUriHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorModule.cpp, строка 179 · function

```
void FDatasmithContentEditorModule::RegisterBrowseExternalSourceUriHandler(FOnBrowseExternalSourceUri && BrowseExternalSourceUriDelegate)
```

AST · строки 179–182

```
181 Записывает в BrowseExternalSourceUriHandler значение MoveTemp(BrowseExternalSourceUriDelegate)
```

<a id="sym-193528"></a>

## FDatasmithContentEditorModule::UnregisterBrowseExternalSourceUriHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorModule.cpp, строка 184 · function

```
void FDatasmithContentEditorModule::UnregisterBrowseExternalSourceUriHandler(FDelegateHandle InHandle)
```

AST · строки 184–190

```
186 Если (BrowseExternalSourceUriHandler.GetHandle() == InHandle)
188   Вызывает BrowseExternalSourceUriHandler.Unbind()
```

<a id="sym-193529"></a>

## FDatasmithContentEditorModule::BrowseExternalSourceUri

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorModule.cpp, строка 192 · function

```
bool FDatasmithContentEditorModule::BrowseExternalSourceUri(FName UriScheme,const FString & DefaultUri,FString & OutSourceUri,FString & OutFallbackFilepath) const
```

AST · строки 192–200

```
194 Если (IsAssetAutoReimportEnabledHandler.IsBound())
196   Возвращает BrowseExternalSourceUriHandler.Execute(UriScheme, DefaultUri, OutSourceUri, OutFallbackFilepath)
199 Возвращает false
```

<a id="sym-193530"></a>

## FDatasmithContentEditorModule::RegisterGetSupportedUriSchemeHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorModule.cpp, строка 202 · function

```
void FDatasmithContentEditorModule::RegisterGetSupportedUriSchemeHandler(FOnGetSupportedUriSchemes && GetSupportedUriSchemeDelegate)
```

AST · строки 202–205

```
204 Записывает в GetSupportedUriSchemeHandler значение MoveTemp(GetSupportedUriSchemeDelegate)
```

<a id="sym-193531"></a>

## FDatasmithContentEditorModule::UnregisterGetSupportedUriSchemeHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorModule.cpp, строка 207 · function

```
void FDatasmithContentEditorModule::UnregisterGetSupportedUriSchemeHandler(FDelegateHandle InHandle)
```

AST · строки 207–213

```
209 Если (GetSupportedUriSchemeHandler.GetHandle() == InHandle)
211   Вызывает GetSupportedUriSchemeHandler.Unbind()
```

<a id="sym-193532"></a>

## FDatasmithContentEditorModule::GetSupportedUriScheme

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorModule.cpp, строка 215 · function

```
TOptional<TArray<FName>> FDatasmithContentEditorModule::GetSupportedUriScheme() const
```

AST · строки 215–223

```
217 Если (GetSupportedUriSchemeHandler.IsBound())
219   Возвращает GetSupportedUriSchemeHandler.Execute()
222 Возвращает TOptional<TArray<FName>>()
```

<a id="sym-193533"></a>

## FDatasmithContentEditorModule::CreateEmptyDatasmithImportHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorModule.cpp, строка 226 · function

```
TSharedPtr<IDataprepImporterInterface> FDatasmithContentEditorModule::CreateEmptyDatasmithImportHandler()
```

AST · строки 226–229

```
228 Возвращает TSharedPtr<IDataprepImporterInterface>()
```

<a id="sym-193534"></a>

## FDatasmithContentEditorModule::RegisterDetailCustomization

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorModule.cpp, строка 231 · function

```
void FDatasmithContentEditorModule::RegisterDetailCustomization()
```

AST · строки 231–238

```
233 Объявляет — const FName PropertyEditor("PropertyEditor");
235 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(PropertyEditor);
236 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FDatasmithImportInfo::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDatasmithImportInfoCustomization::MakeInstance))
237 Вызывает PropertyModule.RegisterCustomClassLayout(UDatasmithScene::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FDatasmithSceneDetails::MakeDetails))
```

<a id="sym-193535"></a>

## FDatasmithContentEditorModule::UnregisterDetailCustomization

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorModule.cpp, строка 240 · function

```
void FDatasmithContentEditorModule::UnregisterDetailCustomization()
```

AST · строки 240–250

```
242 Объявляет — const FName PropertyEditor("PropertyEditor");
244 Если (UObjectInitialized() && FModuleManager::Get().IsModuleLoaded(PropertyEditor))
246   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(PropertyEditor);
247   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(FDatasmithImportInfo::StaticStruct()->GetFName())
248   Вызывает PropertyModule.UnregisterCustomClassLayout(UDatasmithScene::StaticClass()->GetFName())
```

<a id="sym-193536"></a>

## IMPLEMENT_MODULE

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorModule.cpp, строка 266 · prototype

```
IMPLEMENT_MODULE(FDatasmithContentEditorModule,DatasmithContentEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-193537"></a>

## FDatasmithContentEditorStyle::Initialize

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorStyle.cpp, строка 19 · function

```
void FDatasmithContentEditorStyle::Initialize()
```

AST · строки 19–58

```
21 Объявляет — using namespace CoreStyleConstants;
23 Если (StyleSet.IsValid())
25   Завершает вызов без значения
28 Записывает в StyleSet значение MakeShared<FSlateStyleSet>(GetStyleSetName())
30 Вызывает StyleSet->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
31 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
33 Вызывает StyleSet->Set("DatasmithContent.AutoReimportGrayscale", new IMAGE_PLUGIN_BRUSH_SVG(TEXT("Icons/DataSmithAutoReimport_16"), Icon16x16))
36 Объявляет — FButtonStyle ButtonLeftStyle = FAppStyle::Get().GetWidgetStyle<FButtonStyle>(TEXT("Button"));
37 Вызывает ButtonLeftStyle.SetNormal(FSlateRoundedBoxBrush(FStyleColors::Secondary, FVector4(4.0f, 0.0f, 0.0f, 4.0f), FStyleColors::Input, InputFocusThickness)) .SetHovered(FSlateRoundedBoxBrush(FStyleColors::Hover, FVector4(4.0f, 0.0f, 0.0f, 4.0f), FStyleColors::Input, InputFocusThickness)) .SetPressed(FSlateRoundedBoxBrush(FStyleColors::Header, FVector4(4.0f, 0.0f, 0.0f, 4.0f), FStyleColors::Input, InputFocusThickness)) .SetDisabled(FSlateRoundedBoxBrush(FStyleColors::Dropdown, FVector4(4.0f, 0.0f, 0.0f, 4.0f), FStyleColors::Recessed, InputFocusThickness))
42 Вызывает StyleSet->Set("DatasmithDataprepEditor.ButtonLeft", ButtonLeftStyle)
45 Объявляет — FComboBoxStyle ComboRightStyle = FAppStyle::Get().GetWidgetStyle<FComboBoxStyle>(TEXT("SimpleComboBox"));
46 Объявляет — FComboButtonStyle& ComboButtonStyle = ComboRightStyle.ComboButtonStyle;
47 Вызывает ComboButtonStyle.SetDownArrowPadding(1)
48 Объявляет — FButtonStyle& SimpleButtonStyle = ComboButtonStyle.ButtonStyle;
49 Вызывает SimpleButtonStyle .SetNormal(FSlateRoundedBoxBrush(FStyleColors::Secondary, FVector4(0.0f, 4.0f, 4.0f, 0.0f), FStyleColors::Input, InputFocusThickness)) .SetHovered(FSlateRoundedBoxBrush(FStyleColors::Hover, FVector4(0.0f, 4.0f, 4.0f, 0.0f), FStyleColors::Input, InputFocusThickness)) .SetPressed(FSlateRoundedBoxBrush(FStyleColors::Header, FVector4(0.0f, 4.0f, 4.0f, 0.0f), FStyleColors::Input, InputFocusThickness)) .SetDisabled(FSlateRoundedBoxBrush(FStyleColors::Dropdown, FVector4(0.0f, 4.0f, 4.0f, 0.0f), FStyleColors::Recessed, InputFocusThickness))
55 Вызывает StyleSet->Set("DatasmithDataprepEditor.SimpleComboBoxRight", ComboRightStyle)
57 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-193538"></a>

## FDatasmithContentEditorStyle::Shutdown

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorStyle.cpp, строка 60 · function

```
void FDatasmithContentEditorStyle::Shutdown()
```

AST · строки 60–68

```
62 Если (StyleSet.IsValid())
64   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
65   Вызывает ensure(StyleSet.IsUnique())
66   Вызывает StyleSet.Reset()
```

<a id="sym-193539"></a>

## FDatasmithContentEditorStyle::GetStyleSetName

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorStyle.cpp, строка 70 · function

```
FName FDatasmithContentEditorStyle::GetStyleSetName()
```

AST · строки 70–74

```
72 Объявляет — static FName StyleName("DatasmithContentEditorStyle");
73 Возвращает StyleName
```

<a id="sym-193540"></a>

## FDatasmithContentEditorStyle::InContent

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithContentEditorStyle.cpp, строка 76 · function

```
FString FDatasmithContentEditorStyle::InContent(const FString & RelativePath,const TCHAR * Extension)
```

AST · строки 76–80

```
78 Объявляет — static FString ContentDir = IPluginManager::Get().FindPlugin(DATASMITHCONTENT_MODULE_NAME)->GetContentDir();
79 Возвращает (ContentDir / RelativePath) + Extension
```

<a id="sym-193541"></a>

## FDatasmithImportInfoCustomization::FDatasmithImportInfoCustomization

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithImportInfoCustomization.cpp, строка 23 · function

```
FDatasmithImportInfoCustomization::FDatasmithImportInfoCustomization()
```

AST · строки 23–29

```
25 Если (TOptional<TArray<FName>> SupportedSchemes = IDatasmithContentEditorModule::Get().GetSupportedUriScheme())
27   Записывает в AvailableUriSchemes значение MoveTemp(SupportedSchemes.GetValue())
```

<a id="sym-193542"></a>

## FDatasmithImportInfoCustomization::MakeInstance

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithImportInfoCustomization.cpp, строка 31 · function

```
TSharedRef<IPropertyTypeCustomization> FDatasmithImportInfoCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FDatasmithImportInfoCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает MakeShareable(new FDatasmithImportInfoCustomization)
```

<a id="sym-193543"></a>

## FDatasmithImportInfoCustomization::CustomizeChildren

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithImportInfoCustomization.cpp, строка 36 · function

```
void FDatasmithImportInfoCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 36–103

```
38 Записывает в PropertyHandle значение InPropertyHandle
40 Если (GetImportInfo() != nullptr)
42   Объявляет — const FSlateFontInfo Font = IDetailLayoutBuilder::GetDetailFont();
43   Объявляет — const FText SourceUriLabel = LOCTEXT("SourceUri", "Source URI");
45   Объявляет — const FButtonStyle* ButtonStyle = &FDatasmithContentEditorStyle::Get()->GetWidgetStyle<FButtonStyle>(TEXT("DatasmithDataprepEditor.ButtonLeft"));
46   Объявляет — const FComboBoxStyle* ComboBoxStyle = &FDatasmithContentEditorStyle::Get()->GetWidgetStyle<FComboBoxStyle>(TEXT("DatasmithDataprepEditor.SimpleComboBoxRight"));
48   Операция — ChildBuilder.AddCustomRow(SourceUriLabel) .NameContent() [ SNew(STextBlock) .Text(SourceUriLabel) .Font(Font) ] .ValueContent() .HAlign(HAlign_Fill) .MaxDesiredWidth(TOptional<float>()) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.f) [ SNew(SEditableText) .IsReadOnly(true) .Text(this, &FDatasmithImportInfoCustomization::GetUriText) .ToolTipText(this, &FDatasmithImportInfoCustomization::GetUriText) .Font(Font) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .ButtonStyle(ButtonStyle) .OnClicked(this, &FDatasmithImportInfoCustomization::OnBrowseSourceClicked) .ToolTipText(LOCTEXT("ChangePath_Tooltip", "Browse for a new source.")) [ SNew(STextBlock) .Text(LOCTEXT("...", "...")) .Font(Font) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SAssignNew(SchemeComboBox, SComboBox<FName>) .OptionsSource(&AvailableUriSchemes) .OnSelectionChanged(this, &FDatasmithImportInfoCustomization::OnSchemeComboBoxChanged) .OnGenerateWidget_Lambda([](FName InItem) { return SNew(STextBlock).Text(FText::FromName(InItem)); }) .ComboBoxStyle(ComboBoxStyle) [ // We only need to display the "down arrow" but SComboBox does not accept SNullWidget as valid content. // Use an empty STextBlock instead. SNew(STextBlock) ] ] ]
```

<a id="sym-193544"></a>

## FDatasmithImportInfoCustomization::CustomizeChildren::__anon3bab60f90102

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithImportInfoCustomization.cpp, строка 93 · function

```
FDatasmithImportInfoCustomization::CustomizeChildren::__anon3bab60f90102(FName InItem)
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — []
93 Возвращает SNew(STextBlock).Text(FText::FromName(InItem))
```

<a id="sym-193545"></a>

## FDatasmithImportInfoCustomization::GetCurrentScheme

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithImportInfoCustomization.cpp, строка 105 · function

```
FName FDatasmithImportInfoCustomization::GetCurrentScheme() const
```

AST · строки 105–126

```
107 Объявляет — FName CurrentScheme;
109 Если (FDatasmithImportInfo* Info = GetImportInfo())
112   Объявляет — int32 SchemeSeparatorIndex = Info->SourceUri.Find("://");
113   Если (SchemeSeparatorIndex != INDEX_NONE)
115     Записывает в CurrentScheme значение FName(Info->SourceUri.Left(SchemeSeparatorIndex))
119 Если (CurrentScheme.IsNone())
122   Записывает в CurrentScheme значение FName(TEXT("file"))
125 Возвращает CurrentScheme
```

<a id="sym-193546"></a>

## FDatasmithImportInfoCustomization::GetUriText

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithImportInfoCustomization.cpp, строка 128 · function

```
FText FDatasmithImportInfoCustomization::GetUriText() const
```

AST · строки 128–136

```
130 Объявляет — FDatasmithImportInfo* Info = GetImportInfo();
131 Если (Info)
133   Возвращает FText::FromString(Info->SourceUri)
135 Возвращает LOCTEXT("NoUriFound", "No Source Uri Set")
```

<a id="sym-193547"></a>

## FDatasmithImportInfoCustomization::GetImportInfo

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithImportInfoCustomization.cpp, строка 138 · function

```
FDatasmithImportInfo * FDatasmithImportInfoCustomization::GetImportInfo() const
```

AST · строки 138–152

```
140 Объявляет — TArray<FDatasmithImportInfo*> AssetImportInfo;
142 Если (PropertyHandle->IsValidHandle())
144   Вызывает PropertyHandle->AccessRawData(reinterpret_cast<TArray<void*>&>(AssetImportInfo))
147 Если (AssetImportInfo.Num() == 1)
149   Возвращает AssetImportInfo[0]
151 Возвращает nullptr
```

<a id="sym-193548"></a>

## FDatasmithImportInfoCustomization::GetOuterClass

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithImportInfoCustomization.cpp, строка 154 · function

```
UObject * FDatasmithImportInfoCustomization::GetOuterClass() const
```

AST · строки 154–162

```
156 Объявляет — static TArray<UObject*> OuterObjects;
157 Вызывает OuterObjects.Reset()
159 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
161 Возвращает OuterObjects.Num() ? OuterObjects[0] : nullptr
```

<a id="sym-193549"></a>

## FImportDataSourceFileTransactionScope::FImportDataSourceFileTransactionScope

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithImportInfoCustomization.cpp, строка 167 · function

```
FImportDataSourceFileTransactionScope::FImportDataSourceFileTransactionScope(FText TransactionName,UObject * InOuterObject)
```

AST · строки 167–180

```
169 Вызывает check(InOuterObject)
170 Записывает в OuterObject значение InOuterObject
171 Объявляет — FScopedTransaction Transaction(TransactionName);
173 Записывает в bIsTransactionnal значение (OuterObject->GetFlags() & RF_Transactional) > 0
174 Если (!bIsTransactionnal)
176   Вызывает OuterObject->SetFlags(RF_Transactional)
179 Вызывает OuterObject->Modify()
```

<a id="sym-193550"></a>

## FImportDataSourceFileTransactionScope::~FImportDataSourceFileTransactionScope

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithImportInfoCustomization.cpp, строка 182 · function

```
FImportDataSourceFileTransactionScope::~FImportDataSourceFileTransactionScope()
```

AST · строки 182–190

```
184 Если (!bIsTransactionnal)
187   Вызывает OuterObject->ClearFlags(RF_Transactional)
189 Вызывает OuterObject->MarkPackageDirty()
```

<a id="sym-193551"></a>

## FDatasmithImportInfoCustomization::OnBrowseSourceClicked

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithImportInfoCustomization.cpp, строка 196 · function

```
FReply FDatasmithImportInfoCustomization::OnBrowseSourceClicked() const
```

AST · строки 196–201

```
198 Вызывает SelectNewSource(GetCurrentScheme())
200 Возвращает FReply::Handled()
```

<a id="sym-193552"></a>

## FDatasmithImportInfoCustomization::SelectNewSource

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithImportInfoCustomization.cpp, строка 203 · function

```
bool FDatasmithImportInfoCustomization::SelectNewSource(FName SourceScheme) const
```

AST · строки 203–231

```
205 Объявляет — UAssetImportData* ImportData = Cast<UAssetImportData>(GetOuterClass());
206 Объявляет — UObject* Obj = ImportData ? ImportData->GetOuter() : nullptr;
208 Объявляет — FDatasmithImportInfo* Info = GetImportInfo();
209 Если (!Obj || !Info)
211   Возвращает false
214 Объявляет — FString SourceUri;
215 Объявляет — FString FallbackFilepath;
216 Если (IDatasmithContentEditorModule::Get().BrowseExternalSourceUri(SourceScheme, Info->SourceUri, SourceUri, FallbackFilepath))
218   Объявляет — FImportDataSourceFileTransactionScope TransactionScope(LOCTEXT("SourceUriChanged", "Change Source URI"), ImportData);
220   Записывает в Info->SourceUri значение SourceUri
221   Вызывает Info->SourceHash.Empty()
222   Вызывает ImportData->UpdateFilenameOnly(FallbackFilepath)
225   Объявляет — FPropertyChangedEvent EmptyPropertyChangedEvent(nullptr);
226   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(ImportData, EmptyPropertyChangedEvent)
227   Возвращает true
230 Возвращает false
```

<a id="sym-193553"></a>

## FDatasmithImportInfoCustomization::OnSchemeComboBoxChanged

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithImportInfoCustomization.cpp, строка 233 · function

```
void FDatasmithImportInfoCustomization::OnSchemeComboBoxChanged(FName InItem,ESelectInfo::Type InSeletionInfo)
```

AST · строки 233–243

```
235 Если (!InItem.IsNone())
238   Вызывает SelectNewSource(InItem)
241   Вызывает SchemeComboBox->ClearSelection()
```

<a id="sym-193554"></a>

## FDatasmithImportInfoCustomization::FDatasmithImportInfoCustomization

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithImportInfoCustomization.h, строка 20 · prototype

```
FDatasmithImportInfoCustomization::FDatasmithImportInfoCustomization()
```

[Разбор связанной реализации](symbols-0194.md#sym-193541)

<a id="sym-193555"></a>

## FDatasmithImportInfoCustomization::MakeInstance

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithImportInfoCustomization.h, строка 23 · prototype

```
TSharedRef<IPropertyTypeCustomization> FDatasmithImportInfoCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0194.md#sym-193542)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-193556"></a>

## FDatasmithImportInfoCustomization::CustomizeHeader

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithImportInfoCustomization.h, строка 26 · function

```
void FDatasmithImportInfoCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-193557"></a>

## FDatasmithImportInfoCustomization::CustomizeChildren

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithImportInfoCustomization.h, строка 27 · prototype

```
void FDatasmithImportInfoCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0194.md#sym-193543)

<a id="sym-193558"></a>

## FDatasmithImportInfoCustomization::GetCurrentScheme

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithImportInfoCustomization.h, строка 31 · prototype

```
FName FDatasmithImportInfoCustomization::GetCurrentScheme() const
```

[Разбор связанной реализации](symbols-0194.md#sym-193545)

<a id="sym-193559"></a>

## FDatasmithImportInfoCustomization::OnBrowseSourceClicked

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithImportInfoCustomization.h, строка 33 · prototype

```
FReply FDatasmithImportInfoCustomization::OnBrowseSourceClicked() const
```

[Разбор связанной реализации](symbols-0194.md#sym-193551)

<a id="sym-193560"></a>

## FDatasmithImportInfoCustomization::SelectNewSource

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithImportInfoCustomization.h, строка 35 · prototype

```
bool FDatasmithImportInfoCustomization::SelectNewSource(FName SourceScheme) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193552)

<a id="sym-193561"></a>

## FDatasmithImportInfoCustomization::GetImportInfo

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithImportInfoCustomization.h, строка 37 · prototype

```
FDatasmithImportInfo * FDatasmithImportInfoCustomization::GetImportInfo() const
```

[Разбор связанной реализации](symbols-0194.md#sym-193547)

<a id="sym-193562"></a>

## FDatasmithImportInfoCustomization::GetOuterClass

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithImportInfoCustomization.h, строка 40 · prototype

```
UObject * FDatasmithImportInfoCustomization::GetOuterClass() const
```

[Разбор связанной реализации](symbols-0194.md#sym-193548)

Комментарий исходника

```
Access the outer class that contains this struct
```

<a id="sym-193563"></a>

## FDatasmithImportInfoCustomization::GetUriText

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithImportInfoCustomization.h, строка 43 · prototype

```
FText FDatasmithImportInfoCustomization::GetUriText() const
```

[Разбор связанной реализации](symbols-0194.md#sym-193546)

Комментарий исходника

```
Get text for the UI
```

<a id="sym-193564"></a>

## FDatasmithImportInfoCustomization::OnSchemeComboBoxChanged

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithImportInfoCustomization.h, строка 45 · prototype

```
void FDatasmithImportInfoCustomization::OnSchemeComboBoxChanged(FName InItem,ESelectInfo::Type InSeletionInfo)
```

[Разбор связанной реализации](symbols-0194.md#sym-193553)

<a id="sym-193565"></a>

## FDatasmithSceneActorDetailsPanel::FDatasmithSceneActorDetailsPanel

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithSceneActorDetailsPanel.cpp, строка 27 · function

```
FDatasmithSceneActorDetailsPanel::FDatasmithSceneActorDetailsPanel()
```

AST · строки 27–30

```
28 Инициализирует — : bReimportDeletedActors(false)
29 Пустое тело функции.
```

<a id="sym-193566"></a>

## FDatasmithSceneActorDetailsPanel::MakeInstance

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithSceneActorDetailsPanel.cpp, строка 32 · function

```
TSharedRef<IDetailCustomization> FDatasmithSceneActorDetailsPanel::MakeInstance()
```

AST · строки 32–35

```
34 Возвращает MakeShared< FDatasmithSceneActorDetailsPanel >()
```

<a id="sym-193567"></a>

## FDatasmithSceneActorDetailsPanel::CustomizeDetails

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithSceneActorDetailsPanel.cpp, строка 37 · function

```
void FDatasmithSceneActorDetailsPanel::CustomizeDetails(IDetailLayoutBuilder & DetailLayoutBuilder)
```

AST · строки 37–93

```
39 Записывает в SelectedObjectsList значение DetailLayoutBuilder.GetSelectedObjects()
41 Объявляет — TSharedRef<SWrapBox> WrapBox = SNew(SWrapBox).UseAllottedSize(true);
43 Объявляет — FString CategoryName = TEXT("Datasmith");
44 Объявляет — IDetailCategoryBuilder& ActionsCategory = DetailLayoutBuilder.EditCategory(*CategoryName);
47 Вызывает ActionsCategory.AddProperty( DetailLayoutBuilder.GetProperty( GET_MEMBER_NAME_CHECKED( ADatasmithSceneActor, Scene ) ) )
50 Объявляет — const FText ButtonCaption = LOCTEXT("UpdateActorsButton", "Update actors from Scene");
51 Объявляет — const FText RespawnDeletedCheckBoxCaption = LOCTEXT("RespawnDeletedCheckbox", "Respawn deleted actors");
53 Объявляет — auto IsChecked = [ this ]() -> ECheckBoxState { return bReimportDeletedActors ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; };
54 Объявляет — auto RespawnDeletedCheckedStateChanged = [ this ]( ECheckBoxState NewState ) { bReimportDeletedActors = ( NewState == ECheckBoxState::Checked ); };
56 Объявляет — const FText AutoReimportCaption = LOCTEXT("AutoReimportToggle", "Auto-Reimport");
57 Объявляет — const FText AutoReimportTooltip = LOCTEXT("AutoReimportToogleTooltip", "Enable Auto-Reimport if the source associated with the DatasmithScene is an available DirectLink source.");
59 Операция — WrapBox->AddSlot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(ButtonCaption) .OnClicked( FOnClicked::CreateSP(this, &FDatasmithSceneActorDetailsPanel::OnExecuteAction) ) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2) [ SNew(SCheckBox) .ToolTipText(RespawnDeletedCheckBoxCaption) .IsChecked_Lambda( IsChecked ) .OnCheckStateChanged_Lambda( RespawnDeletedCheckedStateChanged ) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text( RespawnDeletedCheckBoxCaption ) ] ]
88 Операция — ActionsCategory.AddCustomRow(FText::GetEmpty()) .ValueContent() [ WrapBox ]
```

<a id="sym-193568"></a>

## FDatasmithSceneActorDetailsPanel::CustomizeDetails::__anon24a3b9b60102

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithSceneActorDetailsPanel.cpp, строка 53 · function

```
ECheckBoxState FDatasmithSceneActorDetailsPanel::CustomizeDetails::__anon24a3b9b60102()
```

Лямбда AST · строки 53–53

```
53 Захват лямбды — [ this ]
53 Возвращает bReimportDeletedActors ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-193569"></a>

## FDatasmithSceneActorDetailsPanel::CustomizeDetails::__anon24a3b9b60202

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithSceneActorDetailsPanel.cpp, строка 54 · function

```
FDatasmithSceneActorDetailsPanel::CustomizeDetails::__anon24a3b9b60202( ECheckBoxState NewState )
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — [ this ]
54 Записывает в bReimportDeletedActors значение ( NewState == ECheckBoxState::Checked )
```

<a id="sym-193570"></a>

## FDatasmithSceneActorDetailsPanel::OnExecuteAction

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithSceneActorDetailsPanel.cpp, строка 95 · function

```
FReply FDatasmithSceneActorDetailsPanel::OnExecuteAction()
```

AST · строки 95–106

```
97 Объявляет — IDatasmithContentEditorModule& DatasmithContentEditorModule = FModuleManager::GetModuleChecked< IDatasmithContentEditorModule >( TEXT("DatasmithContentEditor") );
99 Перебор — for ( const TWeakObjectPtr< UObject >& SelectedObject : SelectedObjectsList )
101   Объявляет — ADatasmithSceneActor* SceneActor = Cast< ADatasmithSceneActor >( SelectedObject.Get() );
102   Вызывает DatasmithContentEditorModule.GetSpawnDatasmithSceneActorsHandler().ExecuteIfBound( SceneActor, bReimportDeletedActors )
105 Возвращает FReply::Handled()
```

<a id="sym-193571"></a>

## FDatasmithSceneActorDetailsPanel::FDatasmithSceneActorDetailsPanel

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithSceneActorDetailsPanel.h, строка 15 · prototype

```
FDatasmithSceneActorDetailsPanel::FDatasmithSceneActorDetailsPanel()
```

[Разбор связанной реализации](symbols-0194.md#sym-193565)

<a id="sym-193572"></a>

## FDatasmithSceneActorDetailsPanel::MakeInstance

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithSceneActorDetailsPanel.h, строка 18 · prototype

```
TSharedRef<IDetailCustomization> FDatasmithSceneActorDetailsPanel::MakeInstance()
```

[Разбор связанной реализации](symbols-0194.md#sym-193566)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-193573"></a>

## FDatasmithSceneActorDetailsPanel::CustomizeDetails

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithSceneActorDetailsPanel.h, строка 21 · prototype

```
void FDatasmithSceneActorDetailsPanel::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0194.md#sym-193567)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-193574"></a>

## FDatasmithSceneActorDetailsPanel::OnExecuteAction

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithSceneActorDetailsPanel.h, строка 25 · prototype

```
FReply FDatasmithSceneActorDetailsPanel::OnExecuteAction()
```

[Разбор связанной реализации](symbols-0194.md#sym-193570)

<a id="sym-193575"></a>

## FDatasmithSceneDetails::CustomizeDetails

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithSceneDetails.cpp, строка 20 · function

```
void FDatasmithSceneDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 20–38

```
22 Объявляет — TArray< TWeakObjectPtr< UObject > > Objects;
23 Вызывает DetailBuilder.GetObjectsBeingCustomized( Objects )
24 Вызывает check( Objects.Num() > 0 )
25 Объявляет — UDatasmithScene* DatasmithScene = Cast< UDatasmithScene >( Objects[0].Get() );
26 Вызывает check( DatasmithScene )
28 Операция — static_assert( std::is_same_v< typename TRemovePointer< typename TRemoveObjectPointer<decltype( UDatasmithScene::AssetImportData )>::Type >::Type, UDatasmithSceneImportData >, "Please update this details customization" );
29 Операция — static_assert( TIsDerivedFrom < UDatasmithSceneImportData, UAssetImportData >::IsDerived, "Please update this details customization" );
31 Объявляет — TSharedRef< IPropertyHandle > AssetImportDataPropertyHandle = DetailBuilder.GetProperty( GET_MEMBER_NAME_CHECKED( UDatasmithScene, AssetImportData ) );
32 Объявляет — TSharedPtr< IPropertyHandle > SourceDataHandle = AssetImportDataPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(UAssetImportData, SourceData));
33 Если (SourceDataHandle)
36   Вызывает SourceDataHandle->MarkHiddenByCustomization()
```

<a id="sym-193576"></a>

## FDatasmithSceneDetails::CustomizeDetails

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithSceneDetails.cpp, строка 40 · function

```
void FDatasmithSceneDetails::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

Передаёт управление CustomizeDetails с аргументами  *DetailBuilder . Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает CustomizeDetails( *DetailBuilder )
```

<a id="sym-193577"></a>

## FDatasmithSceneDetails::MakeDetails

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithSceneDetails.h, строка 17 · function

```
TSharedRef<IDetailCustomization> FDatasmithSceneDetails::MakeDetails()
```

AST · строки 17–17

```
17 Возвращает MakeShared<FDatasmithSceneDetails>()
```

<a id="sym-193578"></a>

## FDatasmithSceneDetails::CustomizeDetails

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithSceneDetails.h, строка 20 · prototype

```
UE_API void FDatasmithSceneDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0194.md#sym-193575)

Комментарий исходника

```
Called when details should be customized
```

<a id="sym-193579"></a>

## FDatasmithSceneDetails::CustomizeDetails

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Private/DatasmithSceneDetails.h, строка 22 · prototype

```
UE_API void FDatasmithSceneDetails::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

[Разбор связанной реализации](symbols-0194.md#sym-193576)

<a id="sym-193580"></a>

## IDataprepImporterInterface::~IDataprepImporterInterface

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 23 · prototype

```
IDataprepImporterInterface::~IDataprepImporterInterface()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-193581"></a>

## IDataprepImporterInterface::Initialize

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 30 · prototype

```
bool IDataprepImporterInterface::Initialize(const FString & Namespace,UWorld * ImportWorld,UDatasmithScene * DatasmithScene)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193582"></a>

## IDataprepImporterInterface::BuildWorld

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 31 · prototype

```
bool IDataprepImporterInterface::BuildWorld(TArray<TWeakObjectPtr<UObject>> & OutAssets)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193583"></a>

## IDataprepImporterInterface::SetFinalWorld

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 32 · prototype

```
bool IDataprepImporterInterface::SetFinalWorld(UWorld * FinalWorld)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193584"></a>

## IDataprepImporterInterface::FinalizeAssets

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 33 · prototype

```
bool IDataprepImporterInterface::FinalizeAssets(const TArray<TWeakObjectPtr<UObject>> & Assets)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193585"></a>

## IDataprepImporterInterface::GetAssetImportDataClass

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 34 · prototype

```
TSubclassOf<class UDatasmithSceneImportData> IDataprepImporterInterface::GetAssetImportDataClass() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193586"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 37 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnSpawnDatasmithSceneActors,class ADatasmithSceneActor *,bool)
```

Явное объявление · строки 37–37

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSpawnDatasmithSceneActors,class ADatasmithSceneActor *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-193587"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 38 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnCreateDatasmithSceneEditor,const EToolkitMode::Type,const TSharedPtr<class IToolkitHost> &,class UDatasmithScene *)
```

Явное объявление · строки 38–38

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCreateDatasmithSceneEditor,const EToolkitMode::Type,const TSharedPtr<class IToolkitHost> &,class UDatasmithScene *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-193588"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 39 · prototype

```
DECLARE_DELEGATE_RetVal(TSharedPtr<IDataprepImporterInterface>,FOnCreateDatasmithImportHandler)
```

Явное объявление · строки 39–39

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<IDataprepImporterInterface>,FOnCreateDatasmithImportHandler). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-193589"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 41 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnSetAssetAutoReimport,UObject *,bool)
```

Явное объявление · строки 41–41

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnSetAssetAutoReimport,UObject *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-193590"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 42 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnIsAssetAutoReimportAvailable,UObject *)
```

Явное объявление · строки 42–42

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnIsAssetAutoReimportAvailable,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-193591"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 43 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnIsAssetAutoReimportEnabled,UObject *)
```

Явное объявление · строки 43–43

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnIsAssetAutoReimportEnabled,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-193592"></a>

## DECLARE_DELEGATE_RetVal_FourParams

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 44 · prototype

```
DECLARE_DELEGATE_RetVal_FourParams(bool,FOnBrowseExternalSourceUri,FName,const FString &,FString &,FString &)
```

Явное объявление · строки 44–44

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnBrowseExternalSourceUri,FName,const FString &,FString &,FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:81  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-193593"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 45 · prototype

```
DECLARE_DELEGATE_RetVal(const TArray<FName> &,FOnGetSupportedUriSchemes)
```

Явное объявление · строки 45–45

```
Объявляет одноадресный делегат. Аргументы объявления — (const TArray<FName> &,FOnGetSupportedUriSchemes). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-193594"></a>

## IDatasmithContentEditorModule::Get

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 72 · function

```
IDatasmithContentEditorModule & IDatasmithContentEditorModule::Get()
```

Границы Ctags · строки 72–75

```
74 Возвращает FModuleManager::LoadModuleChecked<IDatasmithContentEditorModule>(DATASMITHCONTENTEDITOR_MODULE_NAME)
```

<a id="sym-193595"></a>

## IDatasmithContentEditorModule::IsAvailable

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 82 · function

```
bool IDatasmithContentEditorModule::IsAvailable()
```

AST · строки 82–85

```
84 Возвращает FModuleManager::Get().IsModuleLoaded(DATASMITHCONTENTEDITOR_MODULE_NAME)
```

<a id="sym-193596"></a>

## IDatasmithContentEditorModule::RegisterSpawnDatasmithSceneActorsHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 90 · prototype

```
void IDatasmithContentEditorModule::RegisterSpawnDatasmithSceneActorsHandler(FOnSpawnDatasmithSceneActors SpawnActorsDelegate)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193597"></a>

## IDatasmithContentEditorModule::UnregisterSpawnDatasmithSceneActorsHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 91 · prototype

```
void IDatasmithContentEditorModule::UnregisterSpawnDatasmithSceneActorsHandler(FOnSpawnDatasmithSceneActors SpawnActorsDelegate)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193598"></a>

## IDatasmithContentEditorModule::GetSpawnDatasmithSceneActorsHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 92 · prototype

```
FOnSpawnDatasmithSceneActors IDatasmithContentEditorModule::GetSpawnDatasmithSceneActorsHandler() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193599"></a>

## IDatasmithContentEditorModule::RegisterDatasmithSceneEditorHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 97 · prototype

```
void IDatasmithContentEditorModule::RegisterDatasmithSceneEditorHandler(FOnCreateDatasmithSceneEditor InCreateDatasmithSceneEditor)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193600"></a>

## IDatasmithContentEditorModule::UnregisterDatasmithSceneEditorHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 98 · prototype

```
void IDatasmithContentEditorModule::UnregisterDatasmithSceneEditorHandler(FOnCreateDatasmithSceneEditor InCreateDatasmithSceneEditor)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193601"></a>

## IDatasmithContentEditorModule::GetDatasmithSceneEditorHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 99 · prototype

```
FOnCreateDatasmithSceneEditor IDatasmithContentEditorModule::GetDatasmithSceneEditorHandler() const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193602"></a>

## IDatasmithContentEditorModule::RegisterDatasmithImporter

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 104 · prototype

```
void IDatasmithContentEditorModule::RegisterDatasmithImporter(const void * Registrar,const FImporterDescription & ImporterDescription)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193603"></a>

## IDatasmithContentEditorModule::UnregisterDatasmithImporter

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 105 · prototype

```
void IDatasmithContentEditorModule::UnregisterDatasmithImporter(const void * Registrar)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193604"></a>

## IDatasmithContentEditorModule::GetDatasmithImporters

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 106 · prototype

```
TArray<FImporterDescription> IDatasmithContentEditorModule::GetDatasmithImporters()
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193605"></a>

## IDatasmithContentEditorModule::RegisterSetAssetAutoReimportHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 111 · prototype

```
void IDatasmithContentEditorModule::RegisterSetAssetAutoReimportHandler(FOnSetAssetAutoReimport && SetAssetAutoReimportDelegate)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193606"></a>

## IDatasmithContentEditorModule::UnregisterSetAssetAutoReimportHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 112 · prototype

```
void IDatasmithContentEditorModule::UnregisterSetAssetAutoReimportHandler(FDelegateHandle InHandle)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193607"></a>

## IDatasmithContentEditorModule::SetAssetAutoReimport

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 113 · prototype

```
TOptional<bool> IDatasmithContentEditorModule::SetAssetAutoReimport(UObject * Asset,bool bEnabled) const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193608"></a>

## IDatasmithContentEditorModule::RegisterIsAssetAutoReimportAvailableHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 118 · prototype

```
void IDatasmithContentEditorModule::RegisterIsAssetAutoReimportAvailableHandler(FOnIsAssetAutoReimportAvailable && IsAssetAutoReimportAvailableDelegate)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193609"></a>

## IDatasmithContentEditorModule::UnregisterIsAssetAutoReimportAvailableHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 119 · prototype

```
void IDatasmithContentEditorModule::UnregisterIsAssetAutoReimportAvailableHandler(FDelegateHandle InHandle)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193610"></a>

## IDatasmithContentEditorModule::IsAssetAutoReimportAvailable

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 120 · prototype

```
TOptional<bool> IDatasmithContentEditorModule::IsAssetAutoReimportAvailable(UObject * Asset) const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193611"></a>

## IDatasmithContentEditorModule::RegisterIsAssetAutoReimportEnabledHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 125 · prototype

```
void IDatasmithContentEditorModule::RegisterIsAssetAutoReimportEnabledHandler(FOnIsAssetAutoReimportEnabled && IsAssetAutoReimportEnabledDelegate)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193612"></a>

## IDatasmithContentEditorModule::UnregisterIsAssetAutoReimportEnabledHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 126 · prototype

```
void IDatasmithContentEditorModule::UnregisterIsAssetAutoReimportEnabledHandler(FDelegateHandle InHandle)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193613"></a>

## IDatasmithContentEditorModule::IsAssetAutoReimportEnabled

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 127 · prototype

```
TOptional<bool> IDatasmithContentEditorModule::IsAssetAutoReimportEnabled(UObject * Asset) const
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193614"></a>

## IDatasmithContentEditorModule::RegisterBrowseExternalSourceUriHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 129 · prototype

```
void IDatasmithContentEditorModule::RegisterBrowseExternalSourceUriHandler(FOnBrowseExternalSourceUri && BrowseExternalSourceUriDelegate)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193615"></a>

## IDatasmithContentEditorModule::UnregisterBrowseExternalSourceUriHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 130 · prototype

```
void IDatasmithContentEditorModule::UnregisterBrowseExternalSourceUriHandler(FDelegateHandle InHandle)
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193616"></a>

## IDatasmithContentEditorModule::BrowseExternalSourceUri

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 131 · prototype

```
bool IDatasmithContentEditorModule::BrowseExternalSourceUri(FName UriScheme,const FString & DefaultUri,FString & OutSourceUri,FString & OutFallbackFilepath) const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193617"></a>

## IDatasmithContentEditorModule::RegisterGetSupportedUriSchemeHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 133 · prototype

```
void IDatasmithContentEditorModule::RegisterGetSupportedUriSchemeHandler(FOnGetSupportedUriSchemes && GetSupportedUriSchemeDelegate)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193618"></a>

## IDatasmithContentEditorModule::UnregisterGetSupportedUriSchemeHandler

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 134 · prototype

```
void IDatasmithContentEditorModule::UnregisterGetSupportedUriSchemeHandler(FDelegateHandle InHandle)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193619"></a>

## IDatasmithContentEditorModule::GetSupportedUriScheme

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorModule.h, строка 135 · prototype

```
TOptional<TArray<FName>> IDatasmithContentEditorModule::GetSupportedUriScheme() const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193620"></a>

## FDatasmithContentEditorStyle::Initialize

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorStyle.h, строка 14 · prototype

```
UE_API void FDatasmithContentEditorStyle::Initialize()
```

[Разбор связанной реализации](symbols-0194.md#sym-193537)

<a id="sym-193621"></a>

## FDatasmithContentEditorStyle::Shutdown

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorStyle.h, строка 15 · prototype

```
UE_API void FDatasmithContentEditorStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0194.md#sym-193538)

<a id="sym-193622"></a>

## FDatasmithContentEditorStyle::Get

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorStyle.h, строка 16 · function

```
TSharedPtr<ISlateStyle> FDatasmithContentEditorStyle::Get()
```

AST · строки 16–16

```
16 Возвращает StyleSet
```

<a id="sym-193623"></a>

## FDatasmithContentEditorStyle::GetStyleSetName

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorStyle.h, строка 18 · prototype

```
UE_API FName FDatasmithContentEditorStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0194.md#sym-193539)

<a id="sym-193624"></a>

## FDatasmithContentEditorStyle::InContent

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/Public/DatasmithContentEditorStyle.h, строка 21 · prototype

```
UE_API FString FDatasmithContentEditorStyle::InContent(const FString & RelativePath,const TCHAR * Extension)
```

[Разбор связанной реализации](symbols-0194.md#sym-193540)

<a id="sym-193625"></a>

## DeltaGen::InterpolateTime

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.cpp, строка 16 · function

```
void DeltaGen::InterpolateTime(const TArray<float> & InTimes,float InTime,int32 & OutIndex1,int32 & OutIndex2,float & OutLerpFactor)
```

AST · строки 16–32

```
18 Объявляет — const int32 NumTimes = InTimes.Num();
20 Объявляет — int32 Index2 = Algo::UpperBound(InTimes, InTime);
21 Записывает в Index2 значение FMath::Min(Index2, NumTimes - 1)
23 Объявляет — int32 Index1 = Index2 - 1;
24 Записывает в Index1 значение FMath::Max(Index1, 0)
26 Объявляет — float Time1 = InTimes[Index1];
27 Объявляет — float Time2 = InTimes[Index2];
29 Записывает в OutLerpFactor значение FMath::IsNearlyEqual(Time1, Time2) ? 0.0f : (InTime - Time1) / (Time2 - Time1)
30 Записывает в OutIndex1 значение Index1
31 Записывает в OutIndex2 значение Index2
```

<a id="sym-193626"></a>

## DeltaGen::FInterpolator::FInterpolator

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.cpp, строка 34 · function

```
DeltaGen::FInterpolator::FInterpolator(const TArray<float> & InTimes,const TArray<FVector> & InValues)
```

AST · строки 34–39

```
35 Инициализирует — : Times(InTimes) , Values(InValues) , bIsValid(false)
38 Пустое тело функции.
```

<a id="sym-193627"></a>

## DeltaGen::FInterpolator::~FInterpolator

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.cpp, строка 41 · function

```
DeltaGen::FInterpolator::~FInterpolator()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-193628"></a>

## DeltaGen::FInterpolator::GetMinTime

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.cpp, строка 45 · function

```
float DeltaGen::FInterpolator::GetMinTime() const
```

AST · строки 45–53

```
47 Если (Times.Num() == 0)
49   Возвращает 0.0f
52 Возвращает Times[0]
```

<a id="sym-193629"></a>

## DeltaGen::FInterpolator::GetMaxTime

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.cpp, строка 55 · function

```
float DeltaGen::FInterpolator::GetMaxTime() const
```

AST · строки 55–63

```
57 Если (Times.Num() == 0)
59   Возвращает 0.0f
62 Возвращает Times.Last()
```

<a id="sym-193630"></a>

## DeltaGen::FInterpolator::IsValid

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.cpp, строка 65 · function

```
bool DeltaGen::FInterpolator::IsValid() const
```

AST · строки 65–68

```
67 Возвращает bIsValid
```

<a id="sym-193631"></a>

## DeltaGen::FConstInterpolator::FConstInterpolator

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.cpp, строка 70 · function

```
DeltaGen::FConstInterpolator::FConstInterpolator(const TArray<float> & InTimes,const TArray<FVector> & InValues)
```

AST · строки 70–75

```
71 Инициализирует — : FInterpolator(InTimes, InValues)
73 Записывает в bIsValid значение (Times.Num() > 0 && Times.Num() == Values.Num())
```

<a id="sym-193632"></a>

## DeltaGen::FConstInterpolator::Evaluate

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.cpp, строка 77 · function

```
FVector DeltaGen::FConstInterpolator::Evaluate(float Time) const
```

AST · строки 77–90

```
79 Если (!IsValid())
81   Возвращает FVector()
84 Объявляет — int32 Index1 = INDEX_NONE;
85 Объявляет — int32 Index2 = INDEX_NONE;
86 Объявляет — float LerpFactor = FLT_MAX;
87 Вызывает InterpolateTime(Times, Time, Index1, Index2, LerpFactor)
89 Возвращает Values[Index1]
```

<a id="sym-193633"></a>

## DeltaGen::FConstInterpolator::SolveForX

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.cpp, строка 92 · function

```
FVector DeltaGen::FConstInterpolator::SolveForX(float X) const
```

AST · строки 92–105

```
94 Если (!IsValid())
96   Возвращает FVector::ZeroVector
99 Объявляет — int32 Index = Algo::UpperBoundBy(Values, X, [](const FVector& Value) { return Value.X; });
104 Возвращает Values[Index > 0 ? Index - 1 : 0]
```

<a id="sym-193634"></a>

## DeltaGen::FConstInterpolator::SolveForX::__anon90f034030102

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.cpp, строка 100 · function

```
DeltaGen::FConstInterpolator::SolveForX::__anon90f034030102(const FVector& Value)
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — []
101 Возвращает Value.X
```

<a id="sym-193635"></a>

## DeltaGen::FLinearInterpolator::FLinearInterpolator

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.cpp, строка 107 · function

```
DeltaGen::FLinearInterpolator::FLinearInterpolator(const TArray<float> & InTimes,const TArray<FVector> & InValues)
```

AST · строки 107–112

```
108 Инициализирует — : FInterpolator(InTimes, InValues)
110 Записывает в bIsValid значение (Times.Num() > 0 && Times.Num() == Values.Num())
```

<a id="sym-193636"></a>

## DeltaGen::FLinearInterpolator::Evaluate

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.cpp, строка 114 · function

```
FVector DeltaGen::FLinearInterpolator::Evaluate(float Time) const
```

AST · строки 114–127

```
116 Если (!IsValid())
118   Возвращает FVector::ZeroVector
121 Объявляет — int32 Index1 = INDEX_NONE;
122 Объявляет — int32 Index2 = INDEX_NONE;
123 Объявляет — float LerpFactor = FLT_MAX;
124 Вызывает InterpolateTime(Times, Time, Index1, Index2, LerpFactor)
126 Возвращает FMath::Lerp(Values[Index1], Values[Index2], LerpFactor)
```

<a id="sym-193637"></a>

## DeltaGen::FLinearInterpolator::SolveForX

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.cpp, строка 129 · function

```
FVector DeltaGen::FLinearInterpolator::SolveForX(float X) const
```

AST · строки 129–149

```
131 Если (!IsValid())
133   Возвращает FVector::ZeroVector
136 Объявляет — int32 Index2 = Algo::UpperBoundBy(Values, X, [](const FVector& Value) { return Value.X; });
140 Записывает в Index2 значение FMath::Min(Index2, Values.Num() - 1)
141 Объявляет — int32 Index1 = FMath::Max(Index2 - 1, 0);
143 Объявляет — const FVector& Value1 = Values[Index1];
144 Объявляет — const FVector& Value2 = Values[Index2];
146 Объявляет — float LerpFactor = (X - Value1.X) / (Value2.X - Value1.X);
148 Возвращает FMath::Lerp(Value1, Value2, LerpFactor)
```

<a id="sym-193638"></a>

## DeltaGen::FLinearInterpolator::SolveForX::__anon90f034030202

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.cpp, строка 137 · function

```
DeltaGen::FLinearInterpolator::SolveForX::__anon90f034030202(const FVector& Value)
```

Лямбда AST · строки 137–139

```
136 Захват лямбды — []
138 Возвращает Value.X
```

<a id="sym-193639"></a>

## DeltaGen::FCubicInterpolator::FCubicInterpolator

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.cpp, строка 151 · function

```
DeltaGen::FCubicInterpolator::FCubicInterpolator(const TArray<float> & InTimes,const TArray<FVector> & InControlPoints)
```

AST · строки 151–159

```
152 Инициализирует — : FInterpolator(InTimes, InControlPoints)
156 Записывает в bIsValid значение (Values.Num() > 0 && Times.Num() > 0 && Values.Num() == Times.Num() * 3 - 2)
```

<a id="sym-193640"></a>

## DeltaGen::FCubicInterpolator::Evaluate

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.cpp, строка 161 · function

```
FVector DeltaGen::FCubicInterpolator::Evaluate(float Time) const
```

AST · строки 161–182

```
163 Если (!IsValid())
165   Возвращает FVector::ZeroVector
168 Объявляет — int32 Index1 = INDEX_NONE;
169 Объявляет — int32 Index2 = INDEX_NONE;
170 Объявляет — float LerpFactor = FLT_MAX;
171 Вызывает InterpolateTime(Times, Time, Index1, Index2, LerpFactor)
173 Объявляет — const FVector& LeaveControlPoint = Index1 < Times.Num() - 1 ? Values[3 * Index1 + 1] : Values[3 * Index1];
174 Объявляет — const FVector& ArriveControlPoint = Index2 > 0 ? Values[3 * Index2 - 1] : Values[3 * Index2];
177 Возвращает UE::Curves::BezierInterp(Values[Index1 * 3], LeaveControlPoint, ArriveControlPoint, Values[Index2 * 3], LerpFactor)
```

<a id="sym-193641"></a>

## DeltaGen::FCubicInterpolator::SolveForX

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.cpp, строка 184 · function

```
FVector DeltaGen::FCubicInterpolator::SolveForX(float X) const
```

AST · строки 184–270

```
186 Если (!IsValid())
188   Возвращает FVector::ZeroVector
191 Объявляет — int32 NumValues = Values.Num();
197 Если (X >= Values[NumValues - 1].X)
199   Возвращает Values[NumValues - 1]
201 Иначе
201   Если (X <= Values[0].X)
203     Возвращает Values[0]
207 Объявляет — int32 Index2 = INDEX_NONE;
208 Цикл — for (Index2 = 0; Index2 < Values.Num(); Index2 += 3) // Skip arrive/leave control points
210   Объявляет — const FVector& Value = Values[Index2];
211   Если (Value.X > X)
213     Выходит из ближайшего цикла или switch — break;
216 Записывает в Index2 значение FMath::Min(Index2, Values.Num() - 1)
217 Объявляет — int32 Index1 = FMath::Max(Index2 - 3, 0);
220 Объявляет — const FVector& P0 = Values[Index1];
221 Объявляет — const FVector& P1 = Values[FMath::Min(Index1 + 1, Values.Num() - 1)];
222 Объявляет — const FVector& P2 = Values[FMath::Max(Index2 - 1, 0)];
223 Объявляет — const FVector& P3 = Values[Index2];
228 Если (FMath::IsNearlyEqual(P0.X, (FVector::FReal)X))
230   Возвращает P0
232 Иначе
232   Если (FMath::IsNearlyEqual(P3.X, (FVector::FReal)X))
234     Возвращает P3
238 Объявляет — const double CoefT3 = - P0.X + 3 * P1.X - 3 * P2.X + P3.X;
239 Объявляет — const double CoefT2 = 3 * P0.X - 6 * P1.X + 3 * P2.X;
240 Объявляет — const double CoefT1 = - 3 * P0.X + 3 * P1.X;
241 Объявляет — const double CoefConst = P0.X - X;
244 Объявляет — double Coefs[4] = { CoefConst, CoefT1, CoefT2, CoefT3 };
245 Объявляет — double Solutions[3] = {-1., -1., -1.};
246 Объявляет — int32 NumSolutions = UE::Curves::SolveCubic(Coefs, Solutions);
249 Объявляет — float TargetAlpha = FLT_MAX;
250 Перебор — for (const double Solution : Solutions)
252   Если (Solution < 0.0 || Solution > 1.0)
254     Переходит к следующей итерации — continue;
256   Записывает в TargetAlpha значение Solution
257   Выходит из ближайшего цикла или switch — break;
259 Если (TargetAlpha == FLT_MAX)
261   Возвращает FVector::ZeroVector
267 Объявляет — float Time = FMath::Lerp(Times[Index1 / 3], Times[Index2 / 3], TargetAlpha);
269 Возвращает Evaluate(Time)
```

<a id="sym-193642"></a>

## DeltaGen::FInterpolator::FInterpolator

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.h, строка 17 · prototype

```
DeltaGen::FInterpolator::FInterpolator(const TArray<float> & InTimes,const TArray<FVector> & InValues)
```

[Разбор связанной реализации](symbols-0194.md#sym-193626)

<a id="sym-193643"></a>

## DeltaGen::FInterpolator::~FInterpolator

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.h, строка 18 · prototype

```
DeltaGen::FInterpolator::~FInterpolator()
```

[Разбор связанной реализации](symbols-0194.md#sym-193627)

<a id="sym-193644"></a>

## DeltaGen::FInterpolator::Evaluate

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.h, строка 21 · prototype

```
FVector DeltaGen::FInterpolator::Evaluate(float Time) const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193645"></a>

## DeltaGen::FInterpolator::SolveForX

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.h, строка 28 · prototype

```
FVector DeltaGen::FInterpolator::SolveForX(float X) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-193646"></a>

## DeltaGen::FInterpolator::GetMinTime

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.h, строка 31 · prototype

```
float DeltaGen::FInterpolator::GetMinTime() const
```

[Разбор связанной реализации](symbols-0194.md#sym-193628)

Комментарий исходника

```
Gets the smallest stored Time value
```

<a id="sym-193647"></a>

## DeltaGen::FInterpolator::GetMaxTime

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.h, строка 34 · prototype

```
float DeltaGen::FInterpolator::GetMaxTime() const
```

[Разбор связанной реализации](symbols-0194.md#sym-193629)

Комментарий исходника

```
Gets the largest stored Time value
```

<a id="sym-193648"></a>

## DeltaGen::FInterpolator::IsValid

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.h, строка 37 · prototype

```
bool DeltaGen::FInterpolator::IsValid() const
```

[Разбор связанной реализации](symbols-0194.md#sym-193630)

Комментарий исходника

```
Returns whether our arrays are valid for interpolation
```

<a id="sym-193649"></a>

## DeltaGen::FConstInterpolator::FConstInterpolator

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.h, строка 48 · prototype

```
DeltaGen::FConstInterpolator::FConstInterpolator(const TArray<float> & InTimes,const TArray<FVector> & InValues)
```

[Разбор связанной реализации](symbols-0194.md#sym-193631)

<a id="sym-193650"></a>

## DeltaGen::FConstInterpolator::Evaluate

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.h, строка 49 · prototype

```
FVector DeltaGen::FConstInterpolator::Evaluate(float Time) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193632)

<a id="sym-193651"></a>

## DeltaGen::FConstInterpolator::SolveForX

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.h, строка 50 · prototype

```
FVector DeltaGen::FConstInterpolator::SolveForX(float X) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193633)

<a id="sym-193652"></a>

## DeltaGen::FLinearInterpolator::FLinearInterpolator

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.h, строка 56 · prototype

```
DeltaGen::FLinearInterpolator::FLinearInterpolator(const TArray<float> & InTimes,const TArray<FVector> & InValues)
```

[Разбор связанной реализации](symbols-0194.md#sym-193635)

<a id="sym-193653"></a>

## DeltaGen::FLinearInterpolator::Evaluate

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.h, строка 57 · prototype

```
FVector DeltaGen::FLinearInterpolator::Evaluate(float Time) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193636)

<a id="sym-193654"></a>

## DeltaGen::FLinearInterpolator::SolveForX

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.h, строка 58 · prototype

```
FVector DeltaGen::FLinearInterpolator::SolveForX(float X) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193637)

<a id="sym-193655"></a>

## DeltaGen::FCubicInterpolator::FCubicInterpolator

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.h, строка 68 · prototype

```
DeltaGen::FCubicInterpolator::FCubicInterpolator(const TArray<float> & InTimes,const TArray<FVector> & InValues)
```

[Разбор связанной реализации](symbols-0194.md#sym-193639)

<a id="sym-193656"></a>

## DeltaGen::FCubicInterpolator::Evaluate

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.h, строка 69 · prototype

```
FVector DeltaGen::FCubicInterpolator::Evaluate(float Time) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193640)

<a id="sym-193657"></a>

## DeltaGen::FCubicInterpolator::SolveForX

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenAnimationInterpolator.h, строка 70 · prototype

```
FVector DeltaGen::FCubicInterpolator::SolveForX(float X) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193641)

<a id="sym-193658"></a>

## ENUM_CLASS_FLAGS

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImportData.h, строка 141 · prototype

```
ENUM_CLASS_FLAGS(EDeltaGenTmlDataAnimationTrackType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-193659"></a>

## UDatasmithDeltaGenImportOptions::UDatasmithDeltaGenImportOptions

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImportOptions.cpp, строка 10 · function

```
UDatasmithDeltaGenImportOptions::UDatasmithDeltaGenImportOptions(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–19

```
11 Инициализирует — : Super(ObjectInitializer) , bRemoveInvisibleNodes(true) , bSimplifyNodeHierarchy(true) , bImportVar(true) , bImportPos(true) , bImportTml(true) , ShadowTextureMode(EShadowTextureMode::Ignore)
18 Пустое тело функции.
```

<a id="sym-193660"></a>

## DeltaGenImportOptionsImpl::TryGetPath

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImportOptions.cpp, строка 23 · function

```
FString DeltaGenImportOptionsImpl::TryGetPath(const FString & FBXFilePathNoExt,const FString & Extension)
```

AST · строки 23–41

```
25 Объявляет — FString PathAttempt = FPaths::SetExtension(FBXFilePathNoExt, Extension);
26 Если (FPaths::FileExists(PathAttempt))
28   Возвращает PathAttempt
31 Объявляет — FString Folder = FPaths::GetPath(FBXFilePathNoExt);
33 Объявляет — TArray<FString> CandidateFiles;
34 Вызывает IFileManager::Get().FindFiles(CandidateFiles, *Folder, *Extension)
35 Если (CandidateFiles.Num() > 0)
37   Возвращает Folder / CandidateFiles[0]
40 Возвращает FString()
```

<a id="sym-193661"></a>

## DeltaGenImportOptionsImpl::FindBestFile

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImportOptions.cpp, строка 43 · function

```
FString DeltaGenImportOptionsImpl::FindBestFile(const FString & FBXFileWithoutExt,const FString & Extension)
```

AST · строки 43–54

```
45 Объявляет — const FString FBXDirectory = FPaths::GetPath(FBXFileWithoutExt);
47 Объявляет — FString VarPathStr = FPaths::SetExtension(FBXFileWithoutExt, Extension);
48 Если (FPaths::FileExists(VarPathStr))
50   Возвращает VarPathStr
53 Возвращает FString()
```

<a id="sym-193662"></a>

## DeltaGenImportOptionsImpl::FindTexturesFolders

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImportOptions.cpp, строка 58 · function

```
TArray<FString> DeltaGenImportOptionsImpl::FindTexturesFolders(const FString & FBXFileWithoutExt)
```

AST · строки 58–115

```
60 Объявляет — const FString FBXDirectory = FPaths::GetPath(FBXFileWithoutExt);
63 Объявляет — TArray<FString> TexPathFiles;
64 Вызывает IFileManager::Get().FindFiles(TexPathFiles, *FBXDirectory, TEXT("texturePath"))
65 Объявляет — FString IdealFile = FBXFileWithoutExt + TEXT(".rtll.texturePath");
66 Если (FPaths::FileExists(IdealFile))
68   Вызывает TexPathFiles.Insert(IdealFile, 0)
72 Объявляет — TSet<FString> TextureFolders;
73 Перебор — for (const FString& File : TexPathFiles)
75   Объявляет — TArray<FString> FileContentLines;
76   Если (!FFileHelper::LoadFileToStringArray(FileContentLines, *(FBXDirectory / File)))
78     Переходит к следующей итерации — continue;
81   Перебор — for (FString Folder : FileContentLines)
83     Вызывает FPaths::NormalizeDirectoryName(Folder)
84     Записывает в Folder значение FBXDirectory / Folder
85     Вызывает FPaths::CollapseRelativeDirectories(Folder)
89     Обновляет Folder операцией += с TEXT("/")
90     Вызывает Folder.ReplaceInline(TEXT("/./"), TEXT("/"), ESearchCase::CaseSensitive)
91     Вызывает Folder.RemoveFromEnd(TEXT("/"))
93     Если (FPaths::DirectoryExists(Folder))
95       Вызывает TextureFolders.Add(Folder)
100 Объявляет — FString UsualTexturePath = FPaths::Combine(FBXDirectory, TEXT("textures"));
101 Если (FPaths::DirectoryExists(UsualTexturePath))
103   Вызывает TextureFolders.Add(UsualTexturePath)
106 Объявляет — FString UsualShadowTexturePath = FPaths::Combine(FBXDirectory, TEXT("shadowtextures"));
107 Если (FPaths::DirectoryExists(UsualShadowTexturePath))
109   Вызывает TextureFolders.Add(UsualShadowTexturePath)
112 Объявляет — TArray<FString> Result = TextureFolders.Array();
113 Вызывает Result.Sort()
114 Возвращает Result
```

<a id="sym-193663"></a>

## UDatasmithDeltaGenImportOptions::ResetPaths

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImportOptions.cpp, строка 118 · function

```
void UDatasmithDeltaGenImportOptions::ResetPaths(const FString & InFBXFilename,bool bJustEmptyPaths)
```

AST · строки 118–145

```
121 Объявляет — FString PathNoExt = FPaths::ChangeExtension(FPaths::ChangeExtension(InFBXFilename, ""), "");
123 Если (VarPath.FilePath.IsEmpty() || !bJustEmptyPaths)
125   Записывает в VarPath.FilePath значение DeltaGenImportOptionsImpl::FindBestFile(PathNoExt, TEXT("var"))
127 Если (PosPath.FilePath.IsEmpty() || !bJustEmptyPaths)
129   Записывает в PosPath.FilePath значение DeltaGenImportOptionsImpl::FindBestFile(PathNoExt, TEXT("pos"))
131 Если (TmlPath.FilePath.IsEmpty() || !bJustEmptyPaths)
133   Записывает в TmlPath.FilePath значение DeltaGenImportOptionsImpl::FindBestFile(PathNoExt, TEXT("tml"))
136 Если (TextureDirs.Num() == 0 || !bJustEmptyPaths)
138   Объявляет — TArray<FString> Folders = DeltaGenImportOptionsImpl::FindTexturesFolders(PathNoExt);
139   Вызывает TextureDirs.SetNum(Folders.Num())
140   Цикл — for (int32 Index = 0; Index < Folders.Num(); ++Index)
142     Записывает в TextureDirs[Index].Path значение Folders[Index]
```

<a id="sym-193664"></a>

## UDatasmithDeltaGenImportOptions::ResetPaths

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImportOptions.h, строка 55 · prototype

```
void UDatasmithDeltaGenImportOptions::ResetPaths(const FString & InFBXFilename,bool bJustEmptyPaths=true)
```

[Разбор связанной реализации](symbols-0194.md#sym-193663)

<a id="sym-193665"></a>

## DEFINE_LOG_CATEGORY

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.cpp, строка 29 · prototype

```
DEFINE_LOG_CATEGORY(LogDatasmithDeltaGenImport)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-193666"></a>

## FAsyncReleaseFbxScene::FAsyncReleaseFbxScene

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.cpp, строка 50 · function

```
FAsyncReleaseFbxScene::FAsyncReleaseFbxScene(UnFbx::FFbxImporter * InFbxImporter)
```

AST · строки 50–53

```
51 Инициализирует — : FbxImporter( InFbxImporter )
52 Пустое тело функции.
```

<a id="sym-193667"></a>

## FAsyncReleaseFbxScene::DoWork

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.cpp, строка 55 · function

```
void FAsyncReleaseFbxScene::DoWork()
```

Передаёт управление FbxImporter->ReleaseScene без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает FbxImporter->ReleaseScene()
```

<a id="sym-193668"></a>

## FAsyncReleaseFbxScene::GetStatId

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.cpp, строка 60 · function

```
TStatId FAsyncReleaseFbxScene::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAsyncReleaseFbxScene, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAsyncReleaseFbxScene, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-193669"></a>

## FDatasmithDeltaGenImporter::FDatasmithDeltaGenImporter

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.cpp, строка 69 · function

```
FDatasmithDeltaGenImporter::FDatasmithDeltaGenImporter(TSharedRef<IDatasmithScene> & OutScene,UDatasmithDeltaGenImportOptions * InOptions)
```

AST · строки 69–74

```
70 Инициализирует — : FDatasmithFBXImporter() , DatasmithScene(OutScene) , ImportOptions(InOptions)
73 Пустое тело функции.
```

<a id="sym-193670"></a>

## FDatasmithDeltaGenImporter::~FDatasmithDeltaGenImporter

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.cpp, строка 76 · function

```
FDatasmithDeltaGenImporter::~FDatasmithDeltaGenImporter()
```

AST · строки 76–78

```
77 Пустое тело функции.
```

<a id="sym-193671"></a>

## FDatasmithDeltaGenImporter::SetImportOptions

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.cpp, строка 80 · function

```
void FDatasmithDeltaGenImporter::SetImportOptions(UDatasmithDeltaGenImportOptions * InOptions)
```

Выполняет присваивание ImportOptions из InOptions. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–83

```
82 Записывает в ImportOptions значение InOptions
```

<a id="sym-193672"></a>

## FDatasmithDeltaGenImporter::OpenFile

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.cpp, строка 85 · function

```
bool FDatasmithDeltaGenImporter::OpenFile(const FString & FilePath)
```

AST · строки 85–106

```
87 Если (!ParseFbxFile(FilePath))
89   Возвращает false
92 Вызывает ParseAuxFiles(FilePath)
94 Объявляет — FDatasmithFBXScene::FStats Stats = IntermediateScene->GetStats();
95 Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Log, "Scene %ls has %d nodes, %d geometries, %d meshes, %d materials", *FilePath, Stats.NodeCount, Stats.GeometryCount, Stats.MeshCount, Stats.MaterialCount)
98 Вызывает ProcessScene()
100 Записывает в Stats значение IntermediateScene->GetStats()
101 Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Log, "Processed scene %ls has %d nodes, %d geometries, %d meshes, %d materials", *FilePath, Stats.NodeCount, Stats.GeometryCount, Stats.MeshCount, Stats.MaterialCount)
105 Возвращает true
```

<a id="sym-193673"></a>

## FDatasmithDeltaGenImporter::ParseFbxFile

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.cpp, строка 108 · function

```
bool FDatasmithDeltaGenImporter::ParseFbxFile(const FString & FBXPath)
```

AST · строки 108–136

```
110 Объявляет — UnFbx::FFbxImporter* FbxImporter = UnFbx::FFbxImporter::GetInstance();
111 Объявляет — UnFbx::FBXImportOptions* GlobalImportSettings = FbxImporter->GetImportOptions();
112 Вызывает UnFbx::FBXImportOptions::ResetOptions(GlobalImportSettings)
114 Если (!FbxImporter->ImportFromFile(FBXPath, FPaths::GetExtension(FBXPath), false))
116   Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Error, "Error parsing FBX file: %ls", FbxImporter->GetErrorMessage())
118   Вызывает ( new FAutoDeleteAsyncTask< FAsyncReleaseFbxScene >( FbxImporter ) )->StartBackgroundTask()
119   Возвращает false
122 Объявляет — FDatasmithImportBaseOptions DefaultBaseOptions;
124 Объявляет — FDatasmithFBXFileImporter Importer(FbxImporter->Scene, IntermediateScene.Get(), ImportOptions, &DefaultBaseOptions);
125 Вызывает Importer.ImportScene()
127 Если ( FbxImporter->Scene && FbxImporter->Scene->GetSceneInfo() )
129   Вызывает DatasmithScene->SetProductName( UTF8_TO_TCHAR( FbxImporter->Scene->GetSceneInfo()->Original_ApplicationName.Get().Buffer() ) )
130   Вызывает DatasmithScene->SetProductVersion( UTF8_TO_TCHAR( FbxImporter->Scene->GetSceneInfo()->Original_ApplicationVersion.Get().Buffer() ) )
131   Вызывает DatasmithScene->SetVendor( UTF8_TO_TCHAR( FbxImporter->Scene->GetSceneInfo()->Original_ApplicationVendor.Get().Buffer() ) )
134 Вызывает ( new FAutoDeleteAsyncTask< FAsyncReleaseFbxScene >( FbxImporter ) )->StartBackgroundTask()
135 Возвращает true
```

<a id="sym-193674"></a>

## FDatasmithDeltaGenImporter::UnloadScene

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.cpp, строка 138 · function

```
void FDatasmithDeltaGenImporter::UnloadScene()
```

AST · строки 138–140

```
139 Пустое тело функции.
```

<a id="sym-193675"></a>

## FDatasmithDeltaGenImporter::ParseAuxFiles

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.cpp, строка 142 · function

```
void FDatasmithDeltaGenImporter::ParseAuxFiles(const FString & FBXPath)
```

AST · строки 142–205

```
144 Если (ImportOptions->bImportVar)
146   Объявляет — FDatasmithDeltaGenImportVariantsResult VarResult = FDatasmithDeltaGenAuxFiles::ParseVarFile(ImportOptions->VarPath.FilePath);
147   Перебор — for (FName Name : VarResult.SwitchObjects)
149     Вызывает IntermediateScene->SwitchObjects.AddUnique(Name)
151   Перебор — for (FName Name : VarResult.ToggleObjects)
153     Вызывает IntermediateScene->ToggleObjects.AddUnique(Name)
155   Перебор — for (FName Name : VarResult.ObjectSetObjects)
157     Вызывает IntermediateScene->ObjectSetObjects.AddUnique(Name)
159   Записывает в VariantSwitches значение VarResult.VariantSwitches
162   Перебор — for (const FDeltaGenVarDataVariantSwitch& Var : VariantSwitches)
164     Если (Var.Camera.Variants.Num() > 0)
166       Объявляет — TSharedPtr<FDatasmithFBXSceneNode> SceneCameraNode(new FDatasmithFBXSceneNode());
167       Записывает в SceneCameraNode->Name значение SCENECAMERA_NAME
168       Записывает в SceneCameraNode->OriginalName значение SCENECAMERA_NAME
169       Записывает в SceneCameraNode->SplitNodeID значение -1
170       Записывает в SceneCameraNode->LocalTransform значение FTransform::Identity
172       Объявляет — TSharedPtr<FDatasmithFBXSceneCamera> SceneCamera = MakeShared<FDatasmithFBXSceneCamera>();
173       Записывает в SceneCameraNode->Camera значение SceneCamera
175       Вызывает IntermediateScene->RootNode->AddChild(SceneCameraNode)
176       Выходит из ближайшего цикла или switch — break;
181 Если (ImportOptions->bImportPos)
183   Объявляет — FDatasmithDeltaGenImportPosResult PosResult = FDatasmithDeltaGenAuxFiles::ParsePosFile(ImportOptions->PosPath.FilePath);
184   Перебор — for (FName Name : PosResult.SwitchObjects)
186     Вызывает IntermediateScene->SwitchObjects.AddUnique(Name)
188   Перебор — for (FName Name : PosResult.SwitchMaterialObjects)
190     Вызывает IntermediateScene->SwitchMaterialObjects.AddUnique(Name)
192   Записывает в PosStates значение PosResult.PosStates
196 Если (/*Context.Options->BaseOptions.bIncludeAnimation && */ImportOptions->bImportTml)
198   Объявляет — FDatasmithDeltaGenImportTmlResult TmlResult = FDatasmithDeltaGenAuxFiles::ParseTmlFile(ImportOptions->TmlPath.FilePath);
199   Перебор — for (FName Name : TmlResult.AnimatedObjects)
201     Вызывает IntermediateScene->AnimatedObjects.AddUnique(Name)
203   Записывает в TmlTimelines значение TmlResult.Timelines
```

<a id="sym-193676"></a>

## FDatasmithDeltaGenImporter::ProcessScene

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.cpp, строка 207 · function

```
bool FDatasmithDeltaGenImporter::ProcessScene()
```

AST · строки 207–243

```
209 Объявляет — FDatasmithDeltaGenSceneProcessor Processor(IntermediateScene.Get());
211 Вызывает Processor.FindDuplicatedMaterials()
213 Если (ImportOptions->ShadowTextureMode != EShadowTextureMode::Ignore)
215   Вызывает Processor.SetupAOTextures(ImportOptions->TextureDirs)
218 Вызывает Processor.RemoveLightMapNodes()
220 Вызывает Processor.FindPersistentNodes()
222 Вызывает Processor.SplitLightNodes()
224 Вызывает Processor.DecomposePivots(TmlTimelines)
226 Если (ImportOptions->bRemoveInvisibleNodes)
228   Вызывает Processor.RemoveInvisibleNodes()
231 Если (ImportOptions->bSimplifyNodeHierarchy)
233   Вызывает Processor.SimplifyNodeHierarchy()
236 Вызывает Processor.FindDuplicatedMeshes()
238 Вызывает Processor.RemoveEmptyNodes()
240 Вызывает Processor.FixMeshNames()
242 Возвращает true
```

<a id="sym-193677"></a>

## FDatasmithDeltaGenImporter::CheckNodeType

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.cpp, строка 245 · function

```
bool FDatasmithDeltaGenImporter::CheckNodeType(const TSharedPtr<FDatasmithFBXSceneNode> & Node)
```

AST · строки 245–264

```
247 Если (Node->Mesh.IsValid() && Node->Camera.IsValid())
249   Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Error, "Node '%ls' can't have a mesh and a camera at the same time!", *Node->Name)
250   Возвращает false
252 Иначе
252   Если (Node->Mesh.IsValid() && Node->Light.IsValid())
254     Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Error, "Node '%ls' can't have a mesh and a light at the same time!", *Node->Name)
255     Возвращает false
257   Иначе
257     Если (Node->Light.IsValid() && Node->Camera.IsValid())
259       Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Error, "Node '%ls' can't have a light and a camera at the same time!", *Node->Name)
260       Возвращает false
263 Возвращает true
```

<a id="sym-193678"></a>

## FDatasmithDeltaGenImporter::ConvertNode

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.cpp, строка 266 · function

```
TSharedPtr<IDatasmithActorElement> FDatasmithDeltaGenImporter::ConvertNode(const TSharedPtr<FDatasmithFBXSceneNode> & Node)
```

AST с фрагментами · строки 266–509

```
268 Объявляет — TSharedPtr<IDatasmithActorElement> ActorElement;
271 Если (!CheckNodeType(Node))
273   Возвращает ActorElement
276 Если (Node->Mesh.IsValid())
278   Объявляет — TSharedPtr<FDatasmithFBXSceneMesh> ThisMesh = Node->Mesh;
279   Объявляет — FName MeshName = FName(*ThisMesh->Name);
281   Объявляет — TSharedPtr<IDatasmithMeshElement> CreatedMesh = nullptr;
282   Объявляет — TSharedPtr<FDatasmithFBXSceneMesh>* FoundMesh = MeshNameToFBXMesh.Find(MeshName);
283   Если (FoundMesh && (*FoundMesh).IsValid())
286     Вызывает ensure(*FoundMesh == ThisMesh)
288   Иначе
291     Вызывает MeshNameToFBXMesh.Add(MeshName, ThisMesh)
292     Записывает в CreatedMesh значение FDatasmithSceneFactory::CreateMesh(*ThisMesh->Name)
294     Объявляет — FMeshDescription& MeshDescription = ThisMesh->MeshDescription;
295     Объявляет — FStaticMeshAttributes StaticMeshAttributes(MeshDescription);
296     Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = StaticMeshAttributes.GetVertexInstanceUVs();
297     Объявляет — int32 NumUVChannels = VertexInstanceUVs.GetNumChannels();
301     Если (NumUVChannels > 1)
303       Вызывает CreatedMesh->SetLightmapCoordinateIndex(1)
306     Вызывает DatasmithScene->AddMesh(CreatedMesh)
309   Объявляет — TSharedPtr<IDatasmithMeshActorElement> MeshActorElement = FDatasmithSceneFactory::CreateMeshActor(*Node->Name);
310   Вызывает MeshActorElement->SetStaticMeshPathName(*ThisMesh->Name)
313   Цикл — for (int32 MaterialID = 0; MaterialID < Node->Materials.Num(); MaterialID++)
315     Объявляет — TSharedPtr<FDatasmithFBXSceneMaterial>& Material = Node->Materials[MaterialID];
316     Объявляет — TSharedPtr<IDatasmithBaseMaterialElement> MaterialElement = ConvertMaterial(Material);
317     Объявляет — TSharedRef<IDatasmithMaterialIDElement> MaterialIDElement(FDatasmithSceneFactory::CreateMaterialId(MaterialElement->GetName()));
318     Вызывает MaterialIDElement->SetId(MaterialID)
319     Вызывает MeshActorElement->AddMaterialOverride(MaterialIDElement)
322     Если (CreatedMesh)
324       Вызывает CreatedMesh->SetMaterial(MaterialElement->GetName(), MaterialID)
328   Записывает в ActorElement значение MeshActorElement
330 Иначе
330   Если (Node->Light.IsValid())
332     Объявляет — TSharedPtr<IDatasmithLightActorElement> LightActor;
333     Объявляет — TSharedPtr<FDatasmithFBXSceneLight> Light = Node->Light;
337     Выбор ветви — switch (Light->LightType)
339       Ветка ELightType::Point
341         Объявляет — TSharedRef<IDatasmithPointLightElement> PointLight = FDatasmithSceneFactory::CreatePointLight(*Node->Name);
342         Записывает в LightActor значение PointLight
343         Выходит из ближайшего цикла или switch — break;
345       Ветка ELightType::Directional
347         Объявляет — TSharedRef<IDatasmithDirectionalLightElement> DirLight = FDatasmithSceneFactory::CreateDirectionalLight(*Node->Name);
348         Записывает в LightActor значение DirLight
349         Выходит из ближайшего цикла или switch — break;
351       Ветка ELightType::Spot
353         Объявляет — TSharedRef<IDatasmithSpotLightElement> SpotLight = FDatasmithSceneFactory::CreateSpotLight(*Node->Name);
354         Вызывает SpotLight->SetInnerConeAngle(Light->ConeInnerAngle)
355         Вызывает SpotLight->SetOuterConeAngle(Light->ConeOuterAngle)
356         Записывает в LightActor значение SpotLight
357         Выходит из ближайшего цикла или switch — break;
359       Ветка ELightType::Area
361         Объявляет — TSharedRef<IDatasmithAreaLightElement> AreaLight = FDatasmithSceneFactory::CreateAreaLight(*Node->Name);
362         Вызывает AreaLight->SetInnerConeAngle(Light->ConeInnerAngle)
363         Вызывает AreaLight->SetOuterConeAngle(Light->ConeOuterAngle)
364         Вызывает AreaLight->SetLightShape(Light->AreaLightShape)
366         Если ( !Light->VisualizationVisible )
368           Вызывает AreaLight->SetLightShape( EDatasmithLightShape::None )
371         Вызывает AreaLight->SetWidth(0.2f)
372         Вызывает AreaLight->SetLength(0.2f)
374         Если (Light->UseIESProfile)
376           Вызывает AreaLight->SetLightType(EDatasmithAreaLightType::IES_DEPRECATED)
378         Иначе
378           Если (Light->AreaLightUseConeAngle)
380             Вызывает AreaLight->SetLightType(EDatasmithAreaLightType::Spot)
382           Иначе
384             Вызывает AreaLight->SetLightType(EDatasmithAreaLightType::Point)
387         Записывает в LightActor значение AreaLight
388         Выходит из ближайшего цикла или switch — break;
390       Ветка default
392         Объявляет — TSharedRef<IDatasmithLightActorElement> DefaultLight = FDatasmithSceneFactory::CreateAreaLight(*Node->Name);
393         Записывает в LightActor значение DefaultLight
398     Если (LightActor->IsA(EDatasmithElementType::PointLight | EDatasmithElementType::AreaLight | EDatasmithElementType::SpotLight))
400       Объявляет — IDatasmithPointLightElement* LightAsPointLight = static_cast<IDatasmithPointLightElement*>(LightActor.Get());
401       Если (LightAsPointLight)
403         Если (Light->UseIESProfile)
405           Вызывает LightAsPointLight->SetIntensityUnits(EDatasmithLightUnits::Lumens)
407         Иначе
409           Вызывает LightAsPointLight->SetIntensityUnits(EDatasmithLightUnits::Candelas)
414     Вызывает LightActor->SetEnabled(Light->Enabled)
415     Вызывает LightActor->SetIntensity(Light->Intensity)
416     Вызывает LightActor->SetColor(Light->DiffuseColor)
417     Вызывает LightActor->SetTemperature(Light->Temperature)
418     Вызывает LightActor->SetUseTemperature(Light->UseTemperature)
419     Вызывает LightActor->SetUseIes(Light->UseIESProfile)
420     Если (Light->UseIESProfile && !Light->IESPath.IsEmpty())
423       Объявляет — const FString BaseFilename = FPaths::GetBaseFilename(Light->IESPath);
424       Объявляет — FString TextureName = FDatasmithUtils::SanitizeObjectName(BaseFilename + TEXT("_IES"));
425       Объявляет — TSharedPtr<IDatasmithTextureElement> Texture = FDatasmithSceneFactory::CreateTexture(*TextureName);
426       Вызывает Texture->SetTextureMode(EDatasmithTextureMode::Ies)
427       Вызывает Texture->SetLabel(*BaseFilename)
428       Вызывает Texture->SetFile(*Light->IESPath)
429       Вызывает DatasmithScene->AddTexture(Texture)
432       Вызывает LightActor->SetIesTexturePathName(*TextureName)
435     Записывает в ActorElement значение LightActor
437   Иначе
437     Если (Node->Camera.IsValid())
439       Объявляет — TSharedPtr<FDatasmithFBXSceneCamera> Camera = Node->Camera;
440       Объявляет — TSharedPtr<IDatasmithCameraActorElement> CameraActor = FDatasmithSceneFactory::CreateCameraActor(*Node->Name);
442       Вызывает CameraActor->SetFocalLength(Camera->FocalLength)
443       Вызывает CameraActor->SetFocusDistance(Camera->FocusDistance)
444       Вызывает CameraActor->SetSensorAspectRatio(Camera->SensorAspectRatio)
445       Вызывает CameraActor->SetSensorWidth(Camera->SensorWidth)
450       Записывает в ActorElement значение CameraActor
452     Иначе
454       Если (EnumHasAnyFlags(Node->GetNodeType(), ENodeType::Switch))
456         Объявляет — TSharedPtr<IDatasmithCustomActorElement> SwitchActorClass = FDatasmithSceneFactory::CreateCustomActor(*Node->Name);
457         Вызывает SwitchActorClass->SetClassOrPathName(SWITCH_ACTOR_CLASS)
458         Записывает в ActorElement значение SwitchActorClass
460       Иначе
463         Записывает в ActorElement значение FDatasmithSceneFactory::CreateActor(*Node->Name)
467 Если ( Node->Metadata.Num() > 0 )
469   Объявляет — TSharedPtr<IDatasmithMetaDataElement> Metadata = FDatasmithSceneFactory::CreateMetaData( ActorElement->GetName() );
470   Вызывает Metadata->SetAssociatedElement( ActorElement )
471   Вызывает DatasmithScene->AddMetaData( Metadata )
473   Перебор — for ( const TPair<FString, FString>& Pair : Node->Metadata )
475     Объявляет — const FString& Key = Pair.Key;
476     Объявляет — const FString& Value = Pair.Value;
478     Объявляет — TSharedPtr<IDatasmithKeyValueProperty> MetadataPropertyPtr = FDatasmithSceneFactory::CreateKeyValueProperty( *Key );
479     Вызывает MetadataPropertyPtr->SetPropertyType( EDatasmithKeyValuePropertyType::String )
480     Вызывает MetadataPropertyPtr->SetValue( *Value )
481     Вызывает Metadata->AddProperty( MetadataPropertyPtr )
485 Вызывает ActorElement->AddTag(*Node->OriginalName)
486 Вызывает ActorElement->AddTag(*FString::FromInt(Node->SplitNodeID))
488 Объявляет — const FTransform& Transform = Node->GetWorldTransform();
489 Вызывает ActorElement->SetTranslation(Transform.GetTranslation())
490 Вызывает ActorElement->SetScale(Transform.GetScale3D())
491 Вызывает ActorElement->SetRotation(Transform.GetRotation())
493 Ветка препроцессора — #if !REVERSE_ATTACH_ORDER
494   Цикл — for (int32 Index = 0; Index < Node->Children.Num(); Index++) #else
496     Цикл — for (int32 Index = Node->Children.Num() - 1; Index >= 0; Index--)
496       Операция — 
499 Объявляет — TSharedPtr<FDatasmithFBXSceneNode>& ChildNode = Node->Children[Index];
500 Объявляет — auto ChildNodeActor = ConvertNode(ChildNode);
502 Если (ChildNodeActor.IsValid())
504   Вызывает ActorElement->AddChild(ChildNodeActor)
508 Возвращает ActorElement
```

<a id="sym-193679"></a>

## AddBoolProperty

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.cpp, строка 511 · function

```
void AddBoolProperty(IDatasmithMaterialInstanceElement * Element,const FString & PropertyName,bool Value)
```

AST · строки 511–517

```
513 Объявляет — TSharedPtr<IDatasmithKeyValueProperty> MaterialProperty = FDatasmithSceneFactory::CreateKeyValueProperty(*PropertyName);
514 Вызывает MaterialProperty->SetPropertyType(EDatasmithKeyValuePropertyType::Bool)
515 Вызывает MaterialProperty->SetValue(Value ? TEXT("True") : TEXT("False"))
516 Вызывает Element->AddProperty(MaterialProperty)
```

<a id="sym-193680"></a>

## AddColorProperty

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.cpp, строка 519 · function

```
void AddColorProperty(IDatasmithMaterialInstanceElement * Element,const FString & PropertyName,const FVector4 & Value)
```

AST · строки 519–526

```
521 Объявляет — TSharedPtr<IDatasmithKeyValueProperty> MaterialProperty = FDatasmithSceneFactory::CreateKeyValueProperty(*PropertyName);
522 Вызывает MaterialProperty->SetPropertyType(EDatasmithKeyValuePropertyType::Color)
523 Объявляет — FLinearColor Color(Value.X, Value.Y, Value.Z, Value.W);
524 Вызывает MaterialProperty->SetValue(*Color.ToString())
525 Вызывает Element->AddProperty(MaterialProperty)
```

<a id="sym-193681"></a>

## AddFloatProperty

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.cpp, строка 528 · function

```
void AddFloatProperty(IDatasmithMaterialInstanceElement * Element,const FString & PropertyName,float Value)
```

AST · строки 528–534

```
530 Объявляет — TSharedPtr<IDatasmithKeyValueProperty> MaterialProperty = FDatasmithSceneFactory::CreateKeyValueProperty(*PropertyName);
531 Вызывает MaterialProperty->SetPropertyType(EDatasmithKeyValuePropertyType::Float)
532 Вызывает MaterialProperty->SetValue(*FString::SanitizeFloat(Value))
533 Вызывает Element->AddProperty(MaterialProperty)
```

<a id="sym-193682"></a>

## AddStringProperty

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.cpp, строка 536 · function

```
void AddStringProperty(IDatasmithMaterialInstanceElement * Element,const FString & PropertyName,const FString & Value)
```

AST · строки 536–542

```
538 Объявляет — TSharedPtr<IDatasmithKeyValueProperty> MaterialProperty = FDatasmithSceneFactory::CreateKeyValueProperty(*PropertyName);
539 Вызывает MaterialProperty->SetPropertyType(EDatasmithKeyValuePropertyType::String)
540 Вызывает MaterialProperty->SetValue(*Value)
541 Вызывает Element->AddProperty(MaterialProperty)
```

<a id="sym-193683"></a>

## AddTextureProperty

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.cpp, строка 544 · function

```
void AddTextureProperty(IDatasmithMaterialInstanceElement * Element,const FString & PropertyName,const FString & Path)
```

AST · строки 544–550

```
546 Объявляет — TSharedPtr<IDatasmithKeyValueProperty> MaterialProperty = FDatasmithSceneFactory::CreateKeyValueProperty(*PropertyName);
547 Вызывает MaterialProperty->SetPropertyType(EDatasmithKeyValuePropertyType::Texture)
548 Вызывает MaterialProperty->SetValue(*Path)
549 Вызывает Element->AddProperty(MaterialProperty)
```

<a id="sym-193684"></a>

## CreateTextureAndTextureProperties

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.cpp, строка 552 · function

```
TSharedPtr<IDatasmithTextureElement> CreateTextureAndTextureProperties(IDatasmithMaterialInstanceElement * Element,const FString & TextureName,const FDatasmithFBXSceneMaterial::FTextureParams & Tex,EShadowTextureMode ShadowTextureMode)
```

AST · строки 552–610

```
554 Операция — using MapEntry = TPairInitializer<const FString&, const EDatasmithTextureMode&>;
555 Объявляет — const static TMap<FString, EDatasmithTextureMode> TextureModes ({ MapEntry(TEXT("TexBump"), EDatasmithTextureMode::Bump), MapEntry(TEXT("TexNormal"), EDatasmithTextureMode::Bump), MapEntry(TEXT("TexDiffuse"), EDatasmithTextureMode::Diffuse), MapEntry(TEXT("TexSpecular"), EDatasmithTextureMode::Specular), MapEntry(TEXT("TexReflection"), EDatasmithTextureMode::Specular), MapEntry(TEXT("TexTransparent"), EDatasmithTextureMode::Other), MapEntry(TEXT("TexEmissive"), EDatasmithTextureMode::Diffuse), MapEntry(TEXT("TexAO"), EDatasmithTextureMode::Diffuse), MapEntry(TEXT("TexShininess"), EDatasmithTextureMode::Specular), });
569 Объявляет — FString TexFilename = FPaths::GetCleanFilename(Tex.Path);
570 Объявляет — FString TexHandle = TextureName;
571 Записывает в TexHandle[0] значение TexHandle.Left(1).ToUpper()[0]
573 Объявляет — EDatasmithTextureMode TextureMode = EDatasmithTextureMode::Other;
574 Если (const EDatasmithTextureMode* FoundMode = TextureModes.Find(TexHandle))
576   Записывает в TextureMode значение *FoundMode
578 Объявляет — TSharedRef<IDatasmithTextureElement> DSTexture = FDatasmithSceneFactory::CreateTexture(*FPaths::GetBaseFilename(Tex.Path));
579 Вызывает DSTexture->SetTextureMode(TextureMode)
580 Вызывает DSTexture->SetFile(*Tex.Path)
586 Вызывает AddTextureProperty(Element, TexHandle + TEXT("Path"), Tex.Path)
588 Если (TexHandle == TEXT("TexAO"))
591   Если (ShadowTextureMode == EShadowTextureMode::AmbientOcclusion || ShadowTextureMode == EShadowTextureMode::AmbientOcclusionAndMultiplier)
593     Вызывает AddBoolProperty(Element, TEXT("TexAOIsActive"), !Tex.Path.IsEmpty())
596   Если (ShadowTextureMode == EShadowTextureMode::Multiplier || ShadowTextureMode == EShadowTextureMode::AmbientOcclusionAndMultiplier)
598     Вызывает AddBoolProperty(Element, TEXT("TexAOAsMultiplier"), !Tex.Path.IsEmpty())
601 Иначе
603   Вызывает AddBoolProperty(Element, TexHandle + TEXT("IsActive"), !Tex.Path.IsEmpty())
604   Вызывает AddColorProperty(Element, TexHandle + TEXT("Translation"), Tex.Translation)
605   Вызывает AddColorProperty(Element, TexHandle + TEXT("Rotation"), Tex.Rotation)
606   Вызывает AddColorProperty(Element, TexHandle + TEXT("Scale"), Tex.Scale)
609 Возвращает DSTexture
```

<a id="sym-193685"></a>

## DeltaGenImporterImpl::SearchForFile

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.cpp, строка 615 · function

```
FString DeltaGenImporterImpl::SearchForFile(FString Path,const TArray<FDirectoryPath> & TextureFolders)
```

AST · строки 615–652

```
619 Если (Path.IsEmpty() || TextureFolders.Num() == 0)
621   Возвращает FString()
624 Вызывает FPaths::NormalizeFilename(Path)
625 Если (FPaths::FileExists(Path))
627   Возвращает Path
630 Объявляет — FString CleanFilename = FPaths::GetCleanFilename(Path);
632 Перебор — for (const FDirectoryPath& TextureFolderDir : TextureFolders)
634   Объявляет — const FString& TextureFolder = TextureFolderDir.Path;
636   Объявляет — FString InTextureFolder = FPaths::Combine(TextureFolder, CleanFilename);
637   Если (FPaths::FileExists(InTextureFolder))
639     Возвращает InTextureFolder
643   Объявляет — TArray<FString> FoundFiles;
644   Вызывает IFileManager::Get().FindFilesRecursive(FoundFiles, *TextureFolder, *CleanFilename, true, false)
645   Если (FoundFiles.Num() > 0)
647     Возвращает FoundFiles[0]
651 Возвращает FString()
```

<a id="sym-193686"></a>

## FDatasmithDeltaGenImporter::ConvertMaterial

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.cpp, строка 655 · function

```
TSharedPtr<IDatasmithBaseMaterialElement> FDatasmithDeltaGenImporter::ConvertMaterial(const TSharedPtr<FDatasmithFBXSceneMaterial> & Material)
```

AST · строки 655–717

```
657 Объявляет — TSharedPtr<IDatasmithBaseMaterialElement>* OldMaterial = ImportedMaterials.Find(Material);
658 Если (OldMaterial != nullptr)
660   Возвращает *OldMaterial
663 Объявляет — TSharedRef<IDatasmithMaterialInstanceElement> MaterialElement = FDatasmithSceneFactory::CreateMaterialInstance(*Material->Name);
664 Вызывает ImportedMaterials.Add(Material, MaterialElement)
666 Объявляет — IDatasmithMaterialInstanceElement* El = &MaterialElement.Get();
667 Вызывает AddStringProperty(El, TEXT("Type"), Material->Type)
668 Вызывает AddBoolProperty(El, TEXT("ReflectionIsActive"), true)
670 Перебор — for (const auto& Pair : Material->TextureParams)
672   Объявляет — const FString& TexName = Pair.Key;
673   Объявляет — const FDatasmithFBXSceneMaterial::FTextureParams& Tex = Pair.Value;
675   Объявляет — FString FoundTexturePath = DeltaGenImporterImpl::SearchForFile(Tex.Path, ImportOptions->TextureDirs);
676   Если (FoundTexturePath.IsEmpty())
678     Переходит к следующей итерации — continue;
680   Объявляет — TSharedPtr<IDatasmithTextureElement> CreatedTexture = CreateTextureAndTextureProperties(El, TexName, Tex, ImportOptions->ShadowTextureMode);
685   Если (CreatedTexture.IsValid() && !CreatedTextureElementPaths.Contains(FoundTexturePath))
687     Вызывает DatasmithScene->AddTexture(CreatedTexture)
688     Вызывает CreatedTextureElementPaths.Add(FoundTexturePath)
692 Перебор — for (const auto& Pair : Material->BoolParams)
694   Объявляет — const FString& ParamName = Pair.Key;
695   Объявляет — const bool bValue = Pair.Value;
697   Вызывает AddBoolProperty(El, ParamName, bValue)
700 Перебор — for (const auto& Pair : Material->ScalarParams)
702   Объявляет — const FString& ParamName = Pair.Key;
703   Объявляет — const float Value = Pair.Value;
705   Вызывает AddFloatProperty(El, ParamName, Value)
708 Перебор — for (const auto& Pair : Material->VectorParams)
710   Объявляет — const FString& ParamName = Pair.Key;
711   Объявляет — const FVector4& Value = Pair.Value;
713   Вызывает AddColorProperty(El, ParamName, Value)
716 Возвращает MaterialElement
```

<a id="sym-193687"></a>

## DeltaGenImporterImpl::PopulateTransformAnimation

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.cpp, строка 721 · function

```
void DeltaGenImporterImpl::PopulateTransformAnimation(IDatasmithTransformAnimationElement & TransformAnimation,const FDeltaGenTmlDataAnimationTrack & Track,float InFramerate,float TimelineDelayMs)
```

AST · строки 721–882

```
723 Объявляет — EDatasmithTransformType DSType = EDatasmithTransformType::Count;
725 Выбор ветви — switch(Track.Type)
727   Ветка EDeltaGenTmlDataAnimationTrackType::Translation
728     Записывает в DSType значение EDatasmithTransformType::Translation
729     Выходит из ближайшего цикла или switch — break;
731   Ветка EDeltaGenTmlDataAnimationTrackType::Rotation
732   Ветка EDeltaGenTmlDataAnimationTrackType::RotationDeltaGenEuler
733     Записывает в DSType значение EDatasmithTransformType::Rotation
734     Выходит из ближайшего цикла или switch — break;
735   Ветка EDeltaGenTmlDataAnimationTrackType::Scale
736     Записывает в DSType значение EDatasmithTransformType::Scale
737     Выходит из ближайшего цикла или switch — break;
738   Ветка EDeltaGenTmlDataAnimationTrackType::Center
739     Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Warning, "Center animations are currently not supported!")
740     Завершает вызов без значения
741   Ветка default
742     Завершает вызов без значения
745 Объявляет — bool bValidValues = false;
746 Перебор — for (const FVector& Value : Track.Values)
748   Если (Value != FVector::ZeroVector)
750     Записывает в bValidValues значение true
751     Выходит из ближайшего цикла или switch — break;
755 Объявляет — bool bValidControlPoints = false;
756 Перебор — for (const FVector& Value : Track.ValueControlPoints)
758   Если (Value != FVector::ZeroVector)
760     Записывает в bValidControlPoints значение true
761     Выходит из ближайшего цикла или switch — break;
766 Если ((Track.ValueInterpolation == EDeltaGenAnimationInterpolation::Constant || Track.ValueInterpolation == EDeltaGenAnimationInterpolation::Linear) && !bValidValues)
770   Завершает вызов без значения
772 Иначе
772   Если (Track.ValueInterpolation == EDeltaGenAnimationInterpolation::Cubic && (!bValidValues || !bValidControlPoints))
775     Завершает вызов без значения
785 Объявляет — int32 NumKeyControlPoints = Track.KeyControlPoints.Num();
786 Объявляет — TArray<float> KeyCurveKeys;
788 Объявляет — TUniquePtr<DeltaGen::FInterpolator> KeyInterpolator = nullptr;
789 Выбор ветви — switch (Track.KeyInterpolation)
791   Ветка EDeltaGenAnimationInterpolation::Cubic
795     Вызывает KeyCurveKeys.Reserve((NumKeyControlPoints + 2) / 3)
796     Цикл — for (int32 Index = 0; Index < NumKeyControlPoints; Index += 3)
798       Вызывает KeyCurveKeys.Add(Track.KeyControlPoints[Index].X)
801     Записывает в KeyInterpolator значение MakeUnique<DeltaGen::FCubicInterpolator>(KeyCurveKeys, Track.KeyControlPoints)
802     Выходит из ближайшего цикла или switch — break;
804   Ветка default
805     Вызывает KeyCurveKeys.Reserve(NumKeyControlPoints)
806     Цикл — for (int32 Index = 0; Index < NumKeyControlPoints; ++Index)
808       Вызывает KeyCurveKeys.Add(Track.KeyControlPoints[Index].X)
811     Записывает в KeyInterpolator значение MakeUnique<DeltaGen::FLinearInterpolator>(KeyCurveKeys, Track.KeyControlPoints)
812     Выходит из ближайшего цикла или switch — break;
815 Объявляет — TUniquePtr<DeltaGen::FInterpolator> ValueInterpolator = nullptr;
816 Выбор ветви — switch (Track.ValueInterpolation)
818   Ветка EDeltaGenAnimationInterpolation::Constant
819     Записывает в ValueInterpolator значение MakeUnique<DeltaGen::FConstInterpolator>(Track.Keys, Track.Values)
820     Выходит из ближайшего цикла или switch — break;
821   Ветка EDeltaGenAnimationInterpolation::Linear
822     Записывает в ValueInterpolator значение MakeUnique<DeltaGen::FLinearInterpolator>(Track.Keys, Track.Values)
823     Выходит из ближайшего цикла или switch — break;
824   Ветка EDeltaGenAnimationInterpolation::Cubic
825     Записывает в ValueInterpolator значение MakeUnique<DeltaGen::FCubicInterpolator>(Track.Keys, Track.ValueControlPoints)
826     Выходит из ближайшего цикла или switch — break;
827   Ветка EDeltaGenAnimationInterpolation::Unsupported
828   Ветка default
829     Завершает вызов без значения
832 Если (!ValueInterpolator.IsValid() || !KeyInterpolator.IsValid())
834   Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Error, "Unsupported transform animation interpolation type for animation '%ls'!", TransformAnimation.GetLabel())
835   Завершает вызов без значения
838 Объявляет — float DelayS = (Track.DelayMs + TimelineDelayMs) / 1000.0f;
840 Объявляет — FFrameRate Framerate = FFrameRate(static_cast<uint32>(InFramerate + 0.5f), 1);
841 Объявляет — FFrameNumber StartFrame = Framerate.AsFrameNumber(ValueInterpolator->GetMinTime() + DelayS);
844 Объявляет — const double TimeAsFrame = (double(ValueInterpolator->GetMaxTime() + DelayS) * Framerate.Numerator) / Framerate.Denominator;
845 Объявляет — FFrameNumber EndFrame = FFrameNumber(static_cast<int32>(FMath::CeilToDouble(TimeAsFrame)));
850 Цикл — for (int32 Frame = StartFrame.Value; Frame <= EndFrame.Value + 1; ++Frame)
852   Объявляет — float TimeSeconds = Framerate.AsSeconds(Frame) - DelayS;
853   Объявляет — FVector InterpolatedTime = KeyInterpolator->SolveForX(TimeSeconds);
854   Объявляет — FVector Val = ValueInterpolator->Evaluate(InterpolatedTime.Y);
856   Если (DSType == EDatasmithTransformType::Rotation)
858     Объявляет — FQuat Xrot = FQuat(FVector(1.0f, 0.0f, 0.0f), FMath::DegreesToRadians(Val.X));
859     Объявляет — FQuat Yrot = FQuat(FVector(0.0f, 1.0f, 0.0f), FMath::DegreesToRadians(Val.Y));
860     Объявляет — FQuat Zrot = FQuat(FVector(0.0f, 0.0f, 1.0f), FMath::DegreesToRadians(Val.Z));
861     Записывает в Val значение (Xrot * Yrot * Zrot).Euler()
862     Обновляет Val.X операцией *= с -1
863     Обновляет Val.Z операцией *= с -1
865   Иначе
865     Если (DSType == EDatasmithTransformType::Translation)
871       Обновляет Val.Y операцией *= с -1
874   Объявляет — FDatasmithTransformFrameInfo FrameInfo = FDatasmithTransformFrameInfo(Frame, Val);
875   Вызывает TransformAnimation.AddFrame(DSType, FrameInfo)
879 Объявляет — EDatasmithTransformChannels Channels = TransformAnimation.GetEnabledTransformChannels();
880 Объявляет — ETransformChannelComponents Components = ETransformChannelComponents::All;
881 Вызывает TransformAnimation.SetEnabledTransformChannels(Channels | FDatasmithAnimationUtils::SetChannelTypeComponents(Components, DSType))
```

<a id="sym-193688"></a>

## DeltaGenImporterImpl::CombineAnimations

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.cpp, строка 884 · function

```
void DeltaGenImporterImpl::CombineAnimations(const TArray<TSharedRef<IDatasmithTransformAnimationElement>> & InputAnimations,TSharedRef<IDatasmithTransformAnimationElement> & OutputAnimation)
```

AST · строки 884–918

```
886 Объявляет — TArray<FDatasmithTransformFrameInfo> Frames;
887 Цикл — for (uint8 TransformTypeIndex = 0; TransformTypeIndex < (uint8)EDatasmithTransformType::Count; ++TransformTypeIndex)
889   Объявляет — EDatasmithTransformType TransformType = (EDatasmithTransformType)TransformTypeIndex;
891   Объявляет — int32 NumFrames = 0;
892   Перебор — for (const TSharedRef<IDatasmithTransformAnimationElement>& Animation : InputAnimations)
894     Обновляет NumFrames операцией += с Animation->GetFramesCount(TransformType)
896   Вызывает Frames.Reset()
897   Вызывает Frames.Reserve(NumFrames)
899   Перебор — for (const TSharedRef<IDatasmithTransformAnimationElement>& Animation : InputAnimations)
901     Объявляет — int32 FrameCount = Animation->GetFramesCount(TransformType);
902     Цикл — for (int32 FrameIndex = 0; FrameIndex < FrameCount; ++FrameIndex)
904       Вызывает Frames.Add(Animation->GetFrame(TransformType, FrameIndex))
908   Вызывает Algo::Sort(Frames, [](const FDatasmithTransformFrameInfo& A, const FDatasmithTransformFrameInfo& B) { return A.FrameNumber < B.FrameNumber; })
913   Перебор — for (const FDatasmithTransformFrameInfo& Frame : Frames)
915     Вызывает OutputAnimation->AddFrame(TransformType, Frame)
```

<a id="sym-193689"></a>

## DeltaGenImporterImpl::CombineAnimations::__anond96309520102

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.cpp, строка 909 · function

```
DeltaGenImporterImpl::CombineAnimations::__anond96309520102(const FDatasmithTransformFrameInfo& A, const FDatasmithTransformFrameInfo& B)
```

Лямбда AST · строки 909–911

```
908 Захват лямбды — []
910 Возвращает A.FrameNumber < B.FrameNumber
```

<a id="sym-193690"></a>

## FDatasmithDeltaGenImporter::ConvertAnimationTimeline

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.cpp, строка 921 · function

```
TSharedPtr<IDatasmithLevelSequenceElement> FDatasmithDeltaGenImporter::ConvertAnimationTimeline(const FDeltaGenTmlDataTimeline & TmlTimeline)
```

AST · строки 921–979

```
923 Объявляет — TSharedRef<IDatasmithLevelSequenceElement> SequenceElement = FDatasmithSceneFactory::CreateLevelSequence(*TmlTimeline.Name);
924 Вызывает SequenceElement->SetFrameRate(TmlTimeline.Framerate)
926 Объявляет — TArray<TSharedRef<IDatasmithTransformAnimationElement>> InitialAnimations;
927 Перебор — for (const FDeltaGenTmlDataTimelineAnimation& Animation : TmlTimeline.Animations)
929   Объявляет — FString TargetNodeName = Animation.TargetNode.ToString();
932   Объявляет — TSharedRef<IDatasmithTransformAnimationElement> TransformAnimation = FDatasmithSceneFactory::CreateTransformAnimation(*TargetNodeName);
933   Вызывает TransformAnimation->SetEnabledTransformChannels(EDatasmithTransformChannels::None)
935   Перебор — for (const FDeltaGenTmlDataAnimationTrack& Track : Animation.Tracks)
937     Вызывает DeltaGenImporterImpl::PopulateTransformAnimation(TransformAnimation.Get(), Track, TmlTimeline.Framerate, Animation.DelayMs)
940   Если (TransformAnimation->GetFramesCount(EDatasmithTransformType::Translation) > 0 || TransformAnimation->GetFramesCount(EDatasmithTransformType::Rotation) > 0 || TransformAnimation->GetFramesCount(EDatasmithTransformType::Scale) > 0)
944     Вызывает InitialAnimations.Add(TransformAnimation)
952 Объявляет — TMap<FString, TArray<TSharedRef<IDatasmithTransformAnimationElement>>> AnimationsPerActor;
954 Перебор — for (const TSharedRef<IDatasmithTransformAnimationElement>& Animation : InitialAnimations)
956   Вызывает AnimationsPerActor.FindOrAdd(Animation->GetName()).Add(Animation)
959 Перебор — for (const TPair<FString, TArray<TSharedRef<IDatasmithTransformAnimationElement>>>& Pair : AnimationsPerActor)
961   Объявляет — const FString& ActorName = Pair.Key;
962   Объявляет — const TArray<TSharedRef<IDatasmithTransformAnimationElement>>& Animations = Pair.Value;
964   Если (Animations.Num() == 1)
966     Вызывает SequenceElement->AddAnimation(Animations[0])
968   Иначе
970     Объявляет — TSharedRef<IDatasmithTransformAnimationElement> CombinedAnimation = FDatasmithSceneFactory::CreateTransformAnimation(*ActorName);
971     Вызывает DeltaGenImporterImpl::CombineAnimations(Animations, CombinedAnimation)
973     Вызывает SequenceElement->AddAnimation(CombinedAnimation)
978 Возвращает SequenceElement
```

<a id="sym-193691"></a>

## FNameDuplicateFinder::MakeUniqueName

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.cpp, строка 990 · function

```
void FNameDuplicateFinder::MakeUniqueName(FString & Name,TMap<FString,int32> & NameList)
```

AST · строки 990–1015

```
994 Объявляет — FString LowercaseName = Name.ToLower();
995 Объявляет — int32* LastValue = NameList.Find(LowercaseName);
996 Если (LastValue == nullptr)
999   Вызывает NameList.Add(LowercaseName, 0)
1000   Завершает вызов без значения
1004 Объявляет — int32 NameIndex = *LastValue + 1;
1005 Объявляет — FString NewName;
1006 Тело цикла — do
1008   Записывает в NewName значение FString::Printf(TEXT("%s%s%d"), *Name, UNIQUE_NAME_SUFFIX, NameIndex)
1006 Условие продолжения — (NameList.Contains(NewName))
1012 Записывает в *LastValue значение NameIndex
1013 Вызывает NameList.Add(NewName.ToLower())
1014 Записывает в Name значение NewName
```

<a id="sym-193692"></a>

## FNameDuplicateFinder::ResolveDuplicatedObjectNamesRecursive

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.cpp, строка 1017 · function

```
void FNameDuplicateFinder::ResolveDuplicatedObjectNamesRecursive(TSharedPtr<FDatasmithFBXSceneNode> & Node)
```

AST · строки 1017–1053

```
1020 Вызывает MakeUniqueName(Node->Name, NodeNames)
1023 Объявляет — TSharedPtr<FDatasmithFBXSceneMesh>& Mesh = Node->Mesh;
1024 Если (Mesh.IsValid() && !ProcessedMeshes.Contains(Mesh))
1026   Если (Mesh->Name.Len() > MAX_MESH_NAME_LENGTH)
1029     Объявляет — FString NewName = Mesh->Name.Left(MAX_MESH_NAME_LENGTH - 3) + TEXT("_tr");
1030     Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Warning, "Mesh name '%ls' is too long, renaming to '%ls'", *Mesh->Name, *NewName)
1031     Записывает в Mesh->Name значение NewName
1034   Вызывает MakeUniqueName(Mesh->Name, MeshNames)
1035   Вызывает ProcessedMeshes.Add(Mesh)
1039 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < Node->Materials.Num(); MaterialIndex++)
1041   Объявляет — TSharedPtr<FDatasmithFBXSceneMaterial>& Material = Node->Materials[MaterialIndex];
1042   Если (Material.IsValid() && !ProcessedMaterials.Contains(Material))
1044     Вызывает MakeUniqueName(Material->Name, MaterialNames)
1045     Вызывает ProcessedMaterials.Add(Material)
1049 Цикл — for (int32 ChildIndex = 0; ChildIndex < Node->Children.Num(); ChildIndex++)
1051   Вызывает ResolveDuplicatedObjectNamesRecursive(Node->Children[ChildIndex])
```

<a id="sym-193693"></a>

## FDatasmithDeltaGenImporter::SendSceneToDatasmith

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.cpp, строка 1056 · function

```
bool FDatasmithDeltaGenImporter::SendSceneToDatasmith()
```

AST · строки 1056–1115

```
1058 Если (!IntermediateScene->RootNode.IsValid())
1060   Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Error, "FBX Scene root is invalid!")
1061   Возвращает false
1064 Объявляет — FNameDuplicateFinder NameDupContext;
1065 Вызывает NameDupContext.ResolveDuplicatedObjectNamesRecursive(IntermediateScene->RootNode)
1068 Объявляет — TSharedPtr<IDatasmithActorElement> NodeActor = ConvertNode(IntermediateScene->RootNode);
1070 Если (NodeActor.IsValid())
1073   Вызывает DatasmithScene->AddActor(NodeActor)
1076   Перебор — for(const TSharedPtr<FDatasmithFBXSceneMaterial>& Material: IntermediateScene->Materials)
1078     Объявляет — TSharedPtr<IDatasmithBaseMaterialElement> ConvertedMat = ConvertMaterial(Material);
1079     Вызывает DatasmithScene->AddMaterial(ConvertedMat)
1087   Перебор — for (FDeltaGenTmlDataTimeline& Timeline : TmlTimelines)
1089     Объявляет — TSharedPtr<IDatasmithLevelSequenceElement> ConvertedSequence = ConvertAnimationTimeline(Timeline);
1090     Если (ConvertedSequence.IsValid())
1092       Вызывает DatasmithScene->AddLevelSequence(ConvertedSequence.ToSharedRef())
1096   Объявляет — TMap<FName, TArray<TSharedPtr<IDatasmithActorElement>>> ImportedActorsByOriginalName;
1097   Объявляет — TMap<FName, TSharedPtr<IDatasmithBaseMaterialElement>> ImportedMaterialsByName;
1098   Вызывает BuildAssetMaps(DatasmithScene, ImportedActorsByOriginalName, ImportedMaterialsByName)
1100   Если (ImportOptions->bImportVar)
1102     Объявляет — TSharedPtr<IDatasmithLevelVariantSetsElement> LevelVariantSets = FDeltaGenVariantConverter::ConvertVariants(VariantSwitches, PosStates, ImportedActorsByOriginalName, ImportedMaterialsByName);
1103     Если (LevelVariantSets.IsValid())
1105       Вызывает DatasmithScene->AddLevelVariantSets(LevelVariantSets.ToSharedRef())
1109 Иначе
1111   Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Error, "Root node '%ls' failed to convert!", *IntermediateScene->RootNode->Name)
1112   Возвращает false
1114 Возвращает true
```

<a id="sym-193694"></a>

## FDatasmithDeltaGenImporter::FDatasmithDeltaGenImporter

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.h, строка 22 · prototype

```
FDatasmithDeltaGenImporter::FDatasmithDeltaGenImporter(TSharedRef<IDatasmithScene> & OutScene,UDatasmithDeltaGenImportOptions * InOptions)
```

[Разбор связанной реализации](symbols-0194.md#sym-193669)

<a id="sym-193695"></a>

## FDatasmithDeltaGenImporter::~FDatasmithDeltaGenImporter

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.h, строка 23 · prototype

```
FDatasmithDeltaGenImporter::~FDatasmithDeltaGenImporter()
```

[Разбор связанной реализации](symbols-0194.md#sym-193670)

<a id="sym-193696"></a>

## FDatasmithDeltaGenImporter::SetImportOptions

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.h, строка 26 · prototype

```
void FDatasmithDeltaGenImporter::SetImportOptions(UDatasmithDeltaGenImportOptions * InOptions)
```

[Разбор связанной реализации](symbols-0194.md#sym-193671)

Комментарий исходника

```
Updates the used import options to InOptions
```

<a id="sym-193697"></a>

## FDatasmithDeltaGenImporter::OpenFile

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.h, строка 29 · prototype

```
bool FDatasmithDeltaGenImporter::OpenFile(const FString & FilePath)
```

[Разбор связанной реализации](symbols-0194.md#sym-193672)

Комментарий исходника

```
Open and load a scene file.
```

<a id="sym-193698"></a>

## FDatasmithDeltaGenImporter::SendSceneToDatasmith

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.h, строка 32 · prototype

```
bool FDatasmithDeltaGenImporter::SendSceneToDatasmith()
```

[Разбор связанной реализации](symbols-0194.md#sym-193693)

Комментарий исходника

```
Finalize import of the DeltaGen scene into the engine
```

<a id="sym-193699"></a>

## FDatasmithDeltaGenImporter::UnloadScene

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.h, строка 35 · prototype

```
void FDatasmithDeltaGenImporter::UnloadScene()
```

[Разбор связанной реализации](symbols-0194.md#sym-193674)

Комментарий исходника

```
Clean up any unused memory or data.
```

<a id="sym-193700"></a>

## FDatasmithDeltaGenImporter::ParseFbxFile

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.h, строка 39 · prototype

```
bool FDatasmithDeltaGenImporter::ParseFbxFile(const FString & FBXPath)
```

[Разбор связанной реализации](symbols-0194.md#sym-193673)

Комментарий исходника

```
Open and load a DeltaGen .fbx scene file, placing its data in the context
```

<a id="sym-193701"></a>

## FDatasmithDeltaGenImporter::ParseAuxFiles

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.h, строка 42 · prototype

```
void FDatasmithDeltaGenImporter::ParseAuxFiles(const FString & FBXPath)
```

[Разбор связанной реализации](symbols-0194.md#sym-193675)

Комментарий исходника

```
Open auxilliary .lights, .clips and/or .var files exported from VRED into the context
```

<a id="sym-193702"></a>

## FDatasmithDeltaGenImporter::ProcessScene

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.h, строка 45 · prototype

```
bool FDatasmithDeltaGenImporter::ProcessScene()
```

[Разбор связанной реализации](symbols-0194.md#sym-193676)

Комментарий исходника

```
Perform processing of internal scene data for better performance after import
```

<a id="sym-193703"></a>

## FDatasmithDeltaGenImporter::CheckNodeType

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.h, строка 48 · prototype

```
bool FDatasmithDeltaGenImporter::CheckNodeType(const TSharedPtr<FDatasmithFBXSceneNode> & Node)
```

[Разбор связанной реализации](symbols-0194.md#sym-193677)

Комментарий исходника

```
Checks if the NodeType flag has a combination supported for this plugin
```

<a id="sym-193704"></a>

## FDatasmithDeltaGenImporter::ConvertNode

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.h, строка 50 · prototype

```
TSharedPtr<IDatasmithActorElement> FDatasmithDeltaGenImporter::ConvertNode(const TSharedPtr<FDatasmithFBXSceneNode> & Node)
```

[Разбор связанной реализации](symbols-0194.md#sym-193678)

<a id="sym-193705"></a>

## FDatasmithDeltaGenImporter::ConvertMaterial

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.h, строка 52 · prototype

```
TSharedPtr<IDatasmithBaseMaterialElement> FDatasmithDeltaGenImporter::ConvertMaterial(const TSharedPtr<FDatasmithFBXSceneMaterial> & Material)
```

[Разбор связанной реализации](symbols-0194.md#sym-193686)

<a id="sym-193706"></a>

## FDatasmithDeltaGenImporter::ConvertAnimationTimeline

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporter.h, строка 54 · prototype

```
TSharedPtr<IDatasmithLevelSequenceElement> FDatasmithDeltaGenImporter::ConvertAnimationTimeline(const FDeltaGenTmlDataTimeline & TmlTimeline)
```

[Разбор связанной реализации](symbols-0194.md#sym-193690)

<a id="sym-193707"></a>

## DeltaGenAuxFiles::FXmlNodeChildren::Iterator::Iterator

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterAuxFiles.cpp, строка 26 · function

```
DeltaGenAuxFiles::FXmlNodeChildren::Iterator::Iterator(const FXmlNode * Node)
```

AST · строки 26–26

```
26 Инициализирует — : Node(Node)
26 Пустое тело функции.
```

<a id="sym-193708"></a>

## DeltaGenAuxFiles::FXmlNodeChildren::Iterator::operator ++

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterAuxFiles.cpp, строка 28 · function

```
const Iterator & DeltaGenAuxFiles::FXmlNodeChildren::Iterator::operator ++()
```

Границы Ctags · строки 28–32

```
30 Записывает в Node значение Node->GetNextNode()
31 Возвращает *this
```

<a id="sym-193709"></a>

## DeltaGenAuxFiles::FXmlNodeChildren::Iterator::operator !=

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterAuxFiles.cpp, строка 34 · function

```
bool DeltaGenAuxFiles::FXmlNodeChildren::Iterator::operator !=(const Iterator & other)
```

Результат определяет оператор != для левого операнда Node и правого операнда other.Node.

AST · строки 34–37

```
36 Возвращает Node != other.Node
```

<a id="sym-193710"></a>

## DeltaGenAuxFiles::FXmlNodeChildren::Iterator::operator *

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterAuxFiles.cpp, строка 39 · function

```
const FXmlNode * DeltaGenAuxFiles::FXmlNodeChildren::Iterator::operator *()
```

AST · строки 39–42

```
41 Возвращает Node
```

<a id="sym-193711"></a>

## DeltaGenAuxFiles::FXmlNodeChildren::FXmlNodeChildren

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterAuxFiles.cpp, строка 45 · function

```
DeltaGenAuxFiles::FXmlNodeChildren::FXmlNodeChildren(const FXmlNode * Node)
```

AST · строки 45–45

```
45 Инициализирует — : Node(Node)
45 Пустое тело функции.
```

<a id="sym-193712"></a>

## DeltaGenAuxFiles::FXmlNodeChildren::begin

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterAuxFiles.cpp, строка 47 · function

```
const Iterator DeltaGenAuxFiles::FXmlNodeChildren::begin()
```

AST · строки 47–49

```
48 Возвращает Iterator(Node->GetFirstChildNode())
```

<a id="sym-193713"></a>

## DeltaGenAuxFiles::FXmlNodeChildren::end

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterAuxFiles.cpp, строка 50 · function

```
const Iterator DeltaGenAuxFiles::FXmlNodeChildren::end()
```

Возвращает результат Iterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–52

```
51 Возвращает Iterator(nullptr)
```

<a id="sym-193714"></a>

## DeltaGenAuxFiles::ConvertDeltaGenEulerToRotator

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterAuxFiles.cpp, строка 56 · function

```
FRotator DeltaGenAuxFiles::ConvertDeltaGenEulerToRotator(float X,float Y,float Z)
```

AST · строки 56–61

```
59 Объявляет — FRotator Rotator = (FQuat(FVector(1, 0, 0), X)*FQuat(FVector(0, 1, 0), Y)*FQuat(FVector(0, 0, 1), Z)).Rotator();
60 Возвращает FRotator(Rotator.Pitch, -Rotator.Yaw, -Rotator.Roll)
```

<a id="sym-193715"></a>

## DeltaGenAuxFiles::GetTargetID

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterAuxFiles.cpp, строка 93 · function

```
int32 DeltaGenAuxFiles::GetTargetID(const FXmlNode * Parent)
```

AST · строки 93–101

```
95 Объявляет — const FXmlNode* TargetIdNode = Parent->FindChildNode(TEXT("TargetID"));
96 Если (!TargetIdNode)
98   Возвращает -1
100 Возвращает FCString::Atoi(*TargetIdNode->GetContent())
```

<a id="sym-193716"></a>

## DeltaGenAuxFiles::PropertyIDEnum

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterAuxFiles.cpp, строка 103 · function

```
EDGProperty DeltaGenAuxFiles::PropertyIDEnum(const FString & PropertyID)
```

AST · строки 103–116

```
105 Операция — static_assert(UE_ARRAY_COUNT(DGPropertyNames) == EDG_Count, "Incomplete DGPropertyNames values");
107 Цикл — for (int32 Index = 0; Index < EDG_Count; Index++)
109   Если (PropertyID == DGPropertyNames[Index])
111     Возвращает (EDGProperty) Index
115 Возвращает EDG_Unknown
```

<a id="sym-193717"></a>

## DeltaGenAuxFiles::DatasmitDeltaGenSanitizeObjectName

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterAuxFiles.cpp, строка 118 · function

```
FString DeltaGenAuxFiles::DatasmitDeltaGenSanitizeObjectName(FString InString)
```

AST · строки 118–123

```
120 Объявляет — const FString Invalid = TEXT("+*\\<>?-");
122 Возвращает FDatasmithUtils::SanitizeObjectName(ObjectTools::SanitizeInvalidChars(InString, Invalid))
```

<a id="sym-193718"></a>

## DeltaGenAuxFiles::FixDeltaGenXml

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterAuxFiles.cpp, строка 126 · function

```
void DeltaGenAuxFiles::FixDeltaGenXml(TArray<FString> & FileContentLines)
```

AST · строки 126–176

```
128 Перебор — for (auto& Line : FileContentLines)
131   Вызывает Line.ReplaceInline(TEXT("&lt;"), TEXT("<"))
132   Вызывает Line.ReplaceInline(TEXT("DAF::"), TEXT("DAF_"))
139   Объявляет — const FString InvalidChars = TEXT("<>&' ");
141   Объявляет — FString NameTagOpen = "<Name>";
142   Объявляет — FString NameTagClose = "</Name>";
143   Если (Line.TrimStart().StartsWith(NameTagOpen, ESearchCase::IgnoreCase))
145     Объявляет — int32 NameTagOpenIndex = Line.Find(NameTagOpen, ESearchCase::IgnoreCase);
147     Объявляет — int32 NameTagCloseIndex = Line.Find(NameTagClose, ESearchCase::IgnoreCase, ESearchDir::FromEnd);
149     Если (NameTagOpenIndex >= 0 && NameTagOpenIndex < NameTagCloseIndex)
151       Объявляет — int32 NameTagOpenEndIndex = NameTagOpenIndex + NameTagOpen.Len();
152       Объявляет — FString NameTextContent = Line.Mid(NameTagOpenEndIndex, NameTagCloseIndex - NameTagOpenEndIndex);
153       Записывает в Line значение Line.Mid(0, NameTagOpenEndIndex) + ObjectTools::SanitizeInvalidChars(NameTextContent, InvalidChars) + Line.Mid(NameTagCloseIndex)
160   Объявляет — FString ValueDecl = TEXT("value=\"");
161   Если (Line.Contains(TEXT("metaDataQuery")) && Line.Contains(ValueDecl))
163     Объявляет — int32 ValueIndex = Line.Find(ValueDecl);
164     Объявляет — int32 NameStart = ValueIndex + ValueDecl.Len();
165     Объявляет — int32 NameClosingQuoteIndex = Line.Find(TEXT("\""), ESearchCase::IgnoreCase, ESearchDir::FromStart, NameStart);
167     Если (NameClosingQuoteIndex > ValueIndex)
169       Объявляет — FString NameTextContent = Line.Mid(NameStart, NameClosingQuoteIndex - NameStart);
170       Записывает в Line значение Line.Mid(0, NameStart) + ObjectTools::SanitizeInvalidChars(NameTextContent, InvalidChars) + Line.Mid(NameClosingQuoteIndex)
```

<a id="sym-193719"></a>

## DeltaGenAuxFiles::LoadVARFile

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterAuxFiles.cpp, строка 178 · function

```
bool DeltaGenAuxFiles::LoadVARFile(const TCHAR * InFilePath,FDatasmithDeltaGenImportVariantsResult & OutResult)
```

AST · строки 178–740

```
180 Объявляет — FXmlFile VarFile;
182 Объявляет — TArray<FString> FileContentLines;
183 Если (!FFileHelper::LoadFileToStringArray(FileContentLines, InFilePath))
185   Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Error, "Couldn't read VAR file: %ls", InFilePath)
188 Вызывает FixDeltaGenXml(FileContentLines)
191 Объявляет — FString FileContent = FString::Join(FileContentLines, TEXT("\n"));
193 Если (!VarFile.LoadFile(FileContent, EConstructMethod::ConstructFromBuffer))
195   Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Error, "Couldn't open VAR file: %ls", *VarFile.GetLastError())
196   Возвращает false
199 Объявляет — const FXmlNode* RootNode = VarFile.GetRootNode();
200 Объявляет — const FXmlNode* ProductAspectsNode = RootNode->FindChildNode("ProductAspects");
201 Если (!ProductAspectsNode)
203   Возвращает false
206 Объявляет — const FXmlNode* AspectContainerNode = ProductAspectsNode->FindChildNode("AspectContainer");
207 Если (!AspectContainerNode)
209   Возвращает false
212 Объявляет — const FXmlNode* VariantSwitchAspectNode = nullptr;
213 Перебор — for(const FXmlNode* Node: FXmlNodeChildren(AspectContainerNode))
215   Если ("Aspect" == Node->GetTag() && "VariantSwitch" == Node->GetAttribute("Type"))
217     Записывает в VariantSwitchAspectNode значение Node
218     Выходит из ближайшего цикла или switch — break;
222 Если (!VariantSwitchAspectNode)
224   Возвращает false
227 Перебор — for(const FXmlNode* Node: FXmlNodeChildren(VariantSwitchAspectNode))
229   Если ("VariantSwitch" != Node->GetTag())
231     Переходит к следующей итерации — continue;
234   Объявляет — const FXmlNode* VariantSwitchNode = Node;
236   Объявляет — FDeltaGenVarDataVariantSwitch* VariantSwitch = new(OutResult.VariantSwitches) FDeltaGenVarDataVariantSwitch;
238   Объявляет — const FXmlNode* PrototypeNode = VariantSwitchNode->FindChildNode("PrototypeID");
239   Если (!PrototypeNode)
241     Переходит к следующей итерации — continue;
243   Объявляет — const FString& Prototype = PrototypeNode->GetContent();
245   Объявляет — const FXmlNode* NameNode = VariantSwitchNode->FindChildNode("Name");
246   Если (NameNode)
248     Записывает в VariantSwitch->Name значение NameNode->GetContent()
251   Объявляет — EDeltaGenVarDataVariantSwitchType VariantSetType = EDeltaGenVarDataVariantSwitchType::Unsupported;
253   Если (Prototype == TEXT("GEOMETRY_VARIANT"))
255     Записывает в VariantSetType значение EDeltaGenVarDataVariantSwitchType::Geometry
257   Иначе
257     Если (Prototype == TEXT("INDIVIDUAL_SCENE_OBJECT_VARIANT_ID"))
259       Записывает в VariantSetType значение EDeltaGenVarDataVariantSwitchType::ObjectSet
261     Иначе
261       Если (Prototype == TEXT("CAMERA_VARIANT_ID"))
263         Записывает в VariantSetType значение EDeltaGenVarDataVariantSwitchType::Camera
265       Иначе
265         Если (Prototype == TEXT("PACKAGE_VARIANT"))
267           Записывает в VariantSetType значение EDeltaGenVarDataVariantSwitchType::Package
269         Иначе
269           Если (Prototype == TEXT("LINKED_SWITCH_OBJECT_VARIANT_ID"))
271             Записывает в VariantSetType значение EDeltaGenVarDataVariantSwitchType::SwitchObject
274   Записывает в VariantSwitch->Type значение VariantSetType
276   Объявляет — const FXmlNode* TargetLists = VariantSwitchNode->FindChildNode("TargetLists");
277   Если (!TargetLists)
279     Переходит к следующей итерации — continue;
282   Объявляет — TMap<int32, FName> TargetIDToSanitizedName;
283   Объявляет — TMap<int32, FString> TargetIDToName;
284   Объявляет — TMap<FString, int32> TargetNameToID;
286   Перебор — for (const FXmlNode* TargetDescNode: FXmlNodeChildren(TargetLists))
288     Если ("TargetDescription" != TargetDescNode->GetTag())
290       Переходит к следующей итерации — continue;
293     Объявляет — const FXmlNode* PrototypeIdNode = TargetDescNode->FindChildNode("prototypeId");
294     Если (!PrototypeIdNode)
296       Переходит к следующей итерации — continue;
299     Объявляет — const FString& TargetPrototype = PrototypeIdNode->GetContent();
301     Объявляет — const FXmlNode* TargetNameNode = TargetDescNode->FindChildNode("name");
302     Если (!TargetNameNode)
304       Переходит к следующей итерации — continue;
306     Объявляет — const FString& Name = TargetNameNode->GetContent();
308     Объявляет — int32 TargetID = GetTargetID(TargetDescNode);
309     Если (TargetID < 0)
311       Переходит к следующей итерации — continue;
316     Вызывает TargetIDToSanitizedName.Add(TargetID, FName(*DatasmitDeltaGenSanitizeObjectName(Name)))
317     Вызывает TargetIDToName.Add(TargetID, Name)
318     Вызывает TargetNameToID.Add(Name, TargetID)
321   Объявляет — int32 PropertyIndex = -1;
322   Операция — struct FPropertyMap { int32 PropertyIndex; int32 TargetID; EDGProperty PropertyID; }
328   Объявляет — TArray<FPropertyMap> PropertyMap;
330   Перебор — for (const FXmlNode* TargetListNode: FXmlNodeChildren(TargetLists))
332     Если ("TargetList" != TargetListNode->GetTag())
334       Переходит к следующей итерации — continue;
336     Операция — PropertyIndex++
338     Объявляет — const FXmlNode* TargetNode = TargetListNode->FindChildNode("Target");
339     Если (!TargetNode)
341       Переходит к следующей итерации — continue;
343     Объявляет — const FXmlNode* PropertyIDNode = TargetNode->FindChildNode("PropertyID");
344     Если (!PropertyIDNode)
346       Переходит к следующей итерации — continue;
348     Объявляет — int32 TargetID = GetTargetID(TargetNode);
349     Если (TargetID < 0)
351       Переходит к следующей итерации — continue;
354     Объявляет — EDGProperty PropertyID = PropertyIDEnum(PropertyIDNode->GetContent());
356     Если (TargetIDToName.Find(TargetID) == nullptr)
358       Переходит к следующей итерации — continue;
362     Если (PropertyID != EDG_Unknown)
364       Объявляет — FPropertyMap* PropMap = new(PropertyMap) FPropertyMap;
365       Записывает в PropMap->PropertyIndex значение PropertyIndex
366       Записывает в PropMap->TargetID значение TargetID
367       Записывает в PropMap->PropertyID значение PropertyID
371   Объявляет — int32 PropertyCount = PropertyIndex+1;
374   Объявляет — const FXmlNode* VariantList = VariantSwitchNode->FindChildNode(TEXT("VariantList"));
375   Если (VariantList)
377     Записывает в VariantList значение VariantList->FindChildNode(TEXT("Variants"))
380   Если (!VariantList)
382     Переходит к следующей итерации — continue;
385   Объявляет — TArray<FName> TargetNodeNameForProperties;
387   Выбор ветви — switch(VariantSetType)
389     Ветка EDeltaGenVarDataVariantSwitchType::Geometry
391       Вызывает VariantSwitch->Geometry.TargetNodes.AddZeroed(PropertyCount)
392       Перебор — for (auto& prop: PropertyMap) //-V1078
395         Записывает в VariantSwitch->Geometry.TargetNodes[prop.PropertyIndex] значение TargetIDToSanitizedName[prop.TargetID]
398       Выходит из ближайшего цикла или switch — break;
399     Ветка EDeltaGenVarDataVariantSwitchType::ObjectSet
401       Вызывает TargetNodeNameForProperties.SetNumZeroed(PropertyCount)
402       Перебор — for (auto& prop: PropertyMap) //-V1078
404         Записывает в TargetNodeNameForProperties[prop.PropertyIndex] значение TargetIDToSanitizedName[prop.TargetID]
407       Выходит из ближайшего цикла или switch — break;
408     Ветка EDeltaGenVarDataVariantSwitchType::Camera
409       Выходит из ближайшего цикла или switch — break;
410     Ветка EDeltaGenVarDataVariantSwitchType::Package
412       Вызывает VariantSwitch->Package.TargetVariantSets.AddZeroed(PropertyCount)
413       Перебор — for (auto& prop: PropertyMap) //-V1078
416         Записывает в VariantSwitch->Package.TargetVariantSets[prop.PropertyIndex] значение TargetIDToName[prop.TargetID]
419       Выходит из ближайшего цикла или switch — break;
420     Ветка EDeltaGenVarDataVariantSwitchType::SwitchObject
422       Перебор — for (auto& prop: PropertyMap) //-V1078
424         Если (prop.PropertyID == EDG_ActiveChild)
426           Записывает в VariantSwitch->SwitchObject.TargetSwitchObject значение TargetIDToSanitizedName[prop.TargetID]
430       Выходит из ближайшего цикла или switch — break;
433   Объявляет — int32 VariantIndex = -1;
434   Перебор — for (const FXmlNode* VariantNode: FXmlNodeChildren(VariantList))
436     Если (VariantNode->GetTag() != TEXT("Variant"))
438       Переходит к следующей итерации — continue;
441     Операция — VariantIndex++
443     Объявляет — FString VariantName;
444     Объявляет — const FXmlNode* VariantNameNode = VariantNode->FindChildNode(TEXT("Name"));
445     Если (VariantNameNode)
447       Записывает в VariantName значение VariantNameNode->GetContent()
450     Объявляет — int32 VariantID = -1;
451     Объявляет — const FXmlNode* VariantIDNode = VariantNode->FindChildNode("VariantID");
452     Если (VariantIDNode)
454       Записывает в VariantID значение FCString::Atoi(*VariantIDNode->GetContent())
457     Вызывает VariantSwitch->VariantIDToVariantIndex.Add(VariantID, VariantIndex)
458     Вызывает VariantSwitch->VariantIDToVariantName.Add(VariantID, VariantName)
460     Объявляет — FDeltaGenVarDataGeometryVariant* MeshVariant = nullptr;
461     Объявляет — FDeltaGenVarDataCameraVariant* CameraVariant = nullptr;
462     Объявляет — FDeltaGenVarDataPackageVariant* PackageVariant = nullptr;
463     Объявляет — FDeltaGenVarDataSwitchObjectVariant* SwitchObjectVariant = nullptr;
464     Объявляет — FDeltaGenVarDataObjectSetVariant* ObjectSetVariant = nullptr;
465     Выбор ветви — switch(VariantSetType)
467       Ветка EDeltaGenVarDataVariantSwitchType::Geometry
469         Записывает в MeshVariant значение new(VariantSwitch->Geometry.Variants) FDeltaGenVarDataGeometryVariant
470         Записывает в MeshVariant->Name значение VariantName
472         Выходит из ближайшего цикла или switch — break;
473       Ветка EDeltaGenVarDataVariantSwitchType::ObjectSet
475         Записывает в ObjectSetVariant значение new(VariantSwitch->ObjectSet.Variants) FDeltaGenVarDataObjectSetVariant
476         Записывает в ObjectSetVariant->Name значение VariantName
478         Выходит из ближайшего цикла или switch — break;
479       Ветка EDeltaGenVarDataVariantSwitchType::Camera
481         Записывает в CameraVariant значение new(VariantSwitch->Camera.Variants) FDeltaGenVarDataCameraVariant
482         Записывает в CameraVariant->Name значение VariantName
484         Выходит из ближайшего цикла или switch — break;
485       Ветка EDeltaGenVarDataVariantSwitchType::Package
487         Записывает в PackageVariant значение new(VariantSwitch->Package.Variants) FDeltaGenVarDataPackageVariant
488         Записывает в PackageVariant->Name значение VariantName
490         Выходит из ближайшего цикла или switch — break;
491       Ветка EDeltaGenVarDataVariantSwitchType::SwitchObject
493         Записывает в SwitchObjectVariant значение new(VariantSwitch->SwitchObject.Variants) FDeltaGenVarDataSwitchObjectVariant
494         Записывает в SwitchObjectVariant->Name значение VariantName
496         Выходит из ближайшего цикла или switch — break;
502     Если (const FXmlNode* ValuesNode = VariantNode->FindChildNode(TEXT("Values")))
504       Записывает в PropertyIndex значение -1
505       Перебор — for (const FXmlNode* ValueNode: FXmlNodeChildren(ValuesNode))
507         Если (ValueNode->GetTag() != TEXT("Value"))
509           Переходит к следующей итерации — continue;
511         Операция — PropertyIndex++
513         Объявляет — FPropertyMap* Prop = PropertyMap.FindByPredicate([PropertyIndex](const FPropertyMap& P) { return P.PropertyIndex == PropertyIndex; });
518         Если (!Prop)
521           Переходит к следующей итерации — continue;
524         Объявляет — const FXmlNode* DataNode = ValueNode->FindChildNode(TEXT("Data"));
525         Если (CameraVariant && DataNode)
527           Если (Prop->PropertyID == EDG_ModelTranslation)
529             Объявляет — float X = FCString::Atof(*DataNode->FindChildNode(TEXT("x"))->GetContent());
530             Объявляет — float Y = FCString::Atof(*DataNode->FindChildNode(TEXT("y"))->GetContent());
531             Объявляет — float Z = FCString::Atof(*DataNode->FindChildNode(TEXT("z"))->GetContent());
532             Объявляет — FVector Location = FVector(X, -Y, Z);
533             Записывает в CameraVariant->Location значение Location
535           Если (Prop->PropertyID == EDG_ModelRotation)
539             Объявляет — const FXmlNode* Euler = DataNode->FindChildNode(TEXT("Euler"));
540             Объявляет — float X = FCString::Atof(*Euler->FindChildNode(TEXT("x"))->GetContent());
541             Объявляет — float Y = FCString::Atof(*Euler->FindChildNode(TEXT("y"))->GetContent());
542             Объявляет — float Z = FCString::Atof(*Euler->FindChildNode(TEXT("z"))->GetContent());
546             Записывает в CameraVariant->Rotation значение ConvertDeltaGenEulerToRotator(X, Y, Z)
551             Ветка препроцессора — #if (0)
553               Объявляет — const FXmlNode* AxisNode = DataNode->FindChildNode(TEXT("Axis"));
554               Объявляет — float X = FCString::Atof(*AxisNode->FindChildNode(TEXT("x"))->GetContent());
555               Объявляет — float Y = FCString::Atof(*AxisNode->FindChildNode(TEXT("y"))->GetContent());
556               Объявляет — float Z = FCString::Atof(*AxisNode->FindChildNode(TEXT("z"))->GetContent());
558               Объявляет — FVector Axis(X, -Y, Z);
561               Объявляет — const FXmlNode* AngleNode = DataNode->FindChildNode(TEXT("Angle"));
562               Объявляет — float Angle = -FCString::Atof(*AngleNode->GetContent());
565               Объявляет — FVector SafeAxis = Axis.GetSafeNormal();
572         Если (MeshVariant && DataNode && (Prop->PropertyID == EDG_Visibility))
574           Объявляет — const FString& DataStr = DataNode->GetContent();
578           Объявляет — bool bVisible = FCString::Atoi(*DataStr) != 0;
579           Если (bVisible)
581             Вызывает MeshVariant->VisibleMeshes.AddUnique(TargetIDToSanitizedName[Prop->TargetID])
583           Иначе
585             Вызывает MeshVariant->HiddenMeshes.AddUnique(TargetIDToSanitizedName[Prop->TargetID])
589         Если (PackageVariant && (Prop->PropertyID == EDG_VariantID))
591           Объявляет — int SelectedVariantID = -1;
592           Если (DataNode)
594             Записывает в SelectedVariantID значение FCString::Atoi(*DataNode->GetContent())
596           Вызывает PackageVariant->SelectedVariants.Add(SelectedVariantID)
599         Если (SwitchObjectVariant && (Prop->PropertyID == EDG_ActiveChild))
601           Объявляет — int Selection = 0;
602           Если (DataNode)
604             Записывает в Selection значение FCString::Atoi(*DataNode->GetContent())
606           Записывает в SwitchObjectVariant->Selection значение Selection
609         Если (ObjectSetVariant && DataNode)
613           Если (const FXmlNode* EnabledNode = ValueNode->FindChildNode(TEXT("Enabled")))
615             Объявляет — const FString& EnabledValue = EnabledNode->GetContent();
616             Если (EnabledValue == TEXT("0"))
618               Переходит к следующей итерации — continue;
622           Объявляет — FDeltaGenVarDataObjectSetVariantValue* NewValue = new (ObjectSetVariant->Values) FDeltaGenVarDataObjectSetVariantValue;
623           Записывает в NewValue->TargetNodeNameSanitized значение TargetNodeNameForProperties[PropertyIndex]
625           Выбор ветви — switch(Prop->PropertyID)
627             Ветка EDG_Translation
629               Объявляет — float X = FCString::Atof(*DataNode->FindChildNode(TEXT("x"))->GetContent());
630               Объявляет — float Y = FCString::Atof(*DataNode->FindChildNode(TEXT("y"))->GetContent());
631               Объявляет — float Z = FCString::Atof(*DataNode->FindChildNode(TEXT("z"))->GetContent());
632               Объявляет — FVector Location = FVector(X, -Y, Z);
634               Записывает в NewValue->DataType значение EObjectSetDataType::Translation
635               Вызывает NewValue->Data.SetNum(sizeof(FVector))
636               Вызывает FMemory::Memcpy(NewValue->Data.GetData(), &Location, sizeof(FVector))
637               Выходит из ближайшего цикла или switch — break;
639             Ветка EDG_Rotation
641               Объявляет — const FXmlNode* Euler = DataNode->FindChildNode(TEXT("Euler"));
642               Объявляет — float X = FCString::Atof(*Euler->FindChildNode(TEXT("x"))->GetContent());
643               Объявляет — float Y = FCString::Atof(*Euler->FindChildNode(TEXT("y"))->GetContent());
644               Объявляет — float Z = FCString::Atof(*Euler->FindChildNode(TEXT("z"))->GetContent());
647               Объявляет — FRotator Rotation = FRotator(FMath::RadiansToDegrees(Y), FMath::RadiansToDegrees(Z), FMath::RadiansToDegrees(X));
649               Записывает в NewValue->DataType значение EObjectSetDataType::Rotation
650               Вызывает NewValue->Data.SetNum(sizeof(FRotator))
651               Вызывает FMemory::Memcpy(NewValue->Data.GetData(), &Rotation, sizeof(FRotator))
652               Выходит из ближайшего цикла или switch — break;
654             Ветка EDG_Scaling
656               Объявляет — float X = FCString::Atof(*DataNode->FindChildNode(TEXT("x"))->GetContent());
657               Объявляет — float Y = FCString::Atof(*DataNode->FindChildNode(TEXT("y"))->GetContent());
658               Объявляет — float Z = FCString::Atof(*DataNode->FindChildNode(TEXT("z"))->GetContent());
659               Объявляет — FVector Scaling = FVector(X, Y, Z);
661               Записывает в NewValue->DataType значение EObjectSetDataType::Scaling
662               Вызывает NewValue->Data.SetNum(sizeof(FVector))
663               Вызывает FMemory::Memcpy(NewValue->Data.GetData(), &Scaling, sizeof(FVector))
664               Выходит из ближайшего цикла или switch — break;
666             Ветка EDG_Visibility
668               Объявляет — const FString& DataStr = DataNode->GetContent();
669               Объявляет — bool bVisible = FCString::Atoi(*DataStr) != 0;
671               Записывает в NewValue->DataType значение EObjectSetDataType::Visibility
672               Вызывает NewValue->Data.SetNum(sizeof(bool))
673               Вызывает FMemory::Memcpy(NewValue->Data.GetData(), &bVisible, sizeof(bool))
674               Выходит из ближайшего цикла или switch — break;
676             Ветка EDG_Center
678               Объявляет — float X = FCString::Atof(*DataNode->FindChildNode(TEXT("x"))->GetContent());
679               Объявляет — float Y = FCString::Atof(*DataNode->FindChildNode(TEXT("y"))->GetContent());
680               Объявляет — float Z = FCString::Atof(*DataNode->FindChildNode(TEXT("z"))->GetContent());
681               Объявляет — FVector Center = FVector(X, -Y, Z);
683               Записывает в NewValue->DataType значение EObjectSetDataType::Center
684               Вызывает NewValue->Data.SetNum(sizeof(FVector))
685               Вызывает FMemory::Memcpy(NewValue->Data.GetData(), &Center, sizeof(FVector))
686               Выходит из ближайшего цикла или switch — break;
688             Ветка default
689               Выходит из ближайшего цикла или switch — break;
696     Если (const FXmlNode* VariantTargetsNode = VariantNode->FindChildNode(TEXT("Targets")))
698       Объявляет — TSet<FString> VisibleMeshes;
700       Перебор — for (const FXmlNode* TargetNode: FXmlNodeChildren(VariantTargetsNode))
702         Если (TargetNode->GetTag() != TEXT("Target"))
704           Переходит к следующей итерации — continue;
707         Объявляет — const FXmlNode* TargetNameNode = TargetNode->FindChildNode(TEXT("Name"));
708         Если (!TargetNameNode)
710           Переходит к следующей итерации — continue;
713         Объявляет — const FString& Name = TargetNameNode->GetContent();
715         Если (MeshVariant)
717           Вызывает VisibleMeshes.Add(Name)
721       Если (MeshVariant)
723         Перебор — for(auto NameID: TargetNameToID)
725           Если (VisibleMeshes.Contains(NameID.Key))
727             Вызывает MeshVariant->VisibleMeshes.Add(TargetIDToSanitizedName[NameID.Value])
729           Иначе
731             Вызывает MeshVariant->HiddenMeshes.Add(TargetIDToSanitizedName[NameID.Value])
739 Возвращает true
```

<a id="sym-193720"></a>

## DeltaGenAuxFiles::LoadVARFile::__anon971dcf930102

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterAuxFiles.cpp, строка 514 · function

```
DeltaGenAuxFiles::LoadVARFile::__anon971dcf930102(const FPropertyMap& P)
```

Лямбда AST · строки 514–516

```
513 Захват лямбды — [PropertyIndex]
515 Возвращает P.PropertyIndex == PropertyIndex
```

<a id="sym-193721"></a>

## DeltaGenAuxFiles::LoadPOSFile

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterAuxFiles.cpp, строка 742 · function

```
bool DeltaGenAuxFiles::LoadPOSFile(const TCHAR * InFilePath,FDatasmithDeltaGenImportPosResult & OutResult)
```

AST · строки 742–823

```
744 Объявляет — FXmlFile PosFile;
746 Если (!PosFile.LoadFile(InFilePath))
748   Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Error, "Couldn't open POS file: %ls", *PosFile.GetLastError())
749   Возвращает false
752 Объявляет — const FXmlNode* RootNode = PosFile.GetRootNode();
753 Если ("stateMachine" != RootNode->GetTag())
755   Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Error, "Expected stateMachine root node.")
756   Возвращает false
758 Объявляет — const FXmlNode* StateMachineNode = RootNode;
760 Перебор — for(const FXmlNode* StateNode: FXmlNodeChildren(StateMachineNode))
762   Если ("stateEngine" != StateNode->GetTag())
764     Переходит к следующей итерации — continue;
767   Объявляет — FDeltaGenPosDataState* State = new(OutResult.PosStates) FDeltaGenPosDataState;
769   Перебор — for(const FXmlNode* ActionListNode: FXmlNodeChildren(StateNode))
771     Если ("actionList" != ActionListNode->GetTag())
773       Переходит к следующей итерации — continue;
776     Записывает в State->Name значение ActionListNode->GetAttribute("name")
778     Объявляет — TMap<FString, bool>& ActionListStates = State->States;
779     Объявляет — TMap<FName, int32>& ActionListGeometries = State->Switches;
780     Объявляет — TMap<FString, FString>& ActionListMaterials = State->Materials;
782     Перебор — for(const FXmlNode* ActionNode: FXmlNodeChildren(ActionListNode))
784       Если ("action" != ActionNode->GetTag())
786         Переходит к следующей итерации — continue;
789       Объявляет — auto ActionType = ActionNode->GetAttribute("type");
791       Объявляет — const FXmlNode* ActorNode = ActionNode->FindChildNode("actor");
792       Если (!ActorNode)
794         Переходит к следующей итерации — continue;
797       Объявляет — const FXmlNode* ValueNode = ActionNode->FindChildNode("value");
798       Если (!ValueNode)
800         Переходит к следующей итерации — continue;
803       Если ("stateObject" == ActionType)
805         Вызывает ActionListStates.Add(ActorNode->GetContent(), ValueNode->GetContent() == "on")
807       Иначе
807         Если ("appearance" == ActionType)
809           Вызывает ActionListMaterials.Add(ActorNode->GetContent(), ValueNode->GetContent())
811         Иначе
811           Если ("switch" == ActionType)
813             Вызывает ActionListGeometries.Add(FName(*ActorNode->GetContent()), FCString::Atoi(*ValueNode->GetContent()))
815           Иначе
817             Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Warning, "Unexpected action type %ls.", *ActionType)
822 Возвращает true
```

<a id="sym-193722"></a>

## DeltaGenAuxFiles::ParsePointsText

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterAuxFiles.cpp, строка 825 · function

```
void DeltaGenAuxFiles::ParsePointsText(const FString & ValuesNodeContent,TArray<FVector4> & OutValues)
```

AST · строки 825–849

```
827 Объявляет — TArray<FString> ValuesStrings;
830 Если (ValuesNodeContent.ParseIntoArray(ValuesStrings, TEXT(";")) < 2)
832   Завершает вызов без значения
835 Вызывает OutValues.Reserve(ValuesStrings.Num())
836 Перебор — for(const FString& ValueString: ValuesStrings)
838   Объявляет — TArray<FString> ValueTokens;
839   Вызывает ValueString.ParseIntoArrayWS(ValueTokens)
841   Объявляет — FVector4 ValueResult(0, 0, 0, 0);
842   Цикл — for (int32 Index = 0; Index < FMath::Min(ValueTokens.Num(), 4); ++Index)
844     Записывает в ValueResult[Index] значение FCString::Atof(*ValueTokens[Index])
847   Вызывает OutValues.Add(ValueResult)
```

<a id="sym-193723"></a>

## DeltaGenAuxFiles::ParseInterpolationCurveNode

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterAuxFiles.cpp, строка 851 · function

```
void DeltaGenAuxFiles::ParseInterpolationCurveNode(const FXmlNode * InInterpolationCurveNode,TArray<FVector4> & OutValues)
```

AST · строки 851–867

```
853 Объявляет — const FXmlNode* ControlVerticesNode = InInterpolationCurveNode->FindChildNode(TEXT("ControlVertices"));
854 Если (!ControlVerticesNode)
856   Завершает вызов без значения
859 Объявляет — const FXmlNode* PositionsNode = ControlVerticesNode->FindChildNode(TEXT("Positions"));
860 Если (!PositionsNode)
862   Завершает вызов без значения
865 Объявляет — const FString& PositionsText = PositionsNode->GetContent();
866 Вызывает ParsePointsText(PositionsText, OutValues)
```

<a id="sym-193724"></a>

## DeltaGenAuxFiles::LineHorizontalIntersection

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterAuxFiles.cpp, строка 871 · function

```
FVector4 DeltaGenAuxFiles::LineHorizontalIntersection(const FVector4 & LineA,const FVector4 & LineB,const FVector4 & P)
```

AST · строки 871–895

```
873 Объявляет — FVector4 R(0, 0, 0, 0);
874 Если (FMath::IsNearlyEqual(LineA.Y, LineB.Y))
876   Записывает в R значение P
878 Иначе
878   Если (FMath::IsNearlyEqual(LineA.X, LineB.X))
880     Записывает в R.X значение LineA.X
881     Записывает в R.Y значение P.Y
883   Иначе
885     Записывает в R.Y значение P.Y
891     Объявляет — float M = (LineB.Y - LineA.Y) / (LineB.X - LineA.X);
892     Записывает в R.X значение (P.Y - LineA.Y) / M + LineA.X
894 Возвращает R
```

<a id="sym-193725"></a>

## DeltaGenAuxFiles::ConvertEaseInToCubic

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterAuxFiles.cpp, строка 898 · function

```
bool DeltaGenAuxFiles::ConvertEaseInToCubic(TArray<FVector4> & Values)
```

AST · строки 898–930

```
901 Если (Values.Num() != 4)
903   Возвращает false
923 Объявляет — const FVector4& P0 = Values[0];
924 Объявляет — const FVector4& P4 = Values[1];
925 Объявляет — const FVector4& P5 = Values[2];
926 Объявляет — FVector4 P1 = LineHorizontalIntersection(P4, P5, P0);
928 Вызывает Values.Insert({P1, (P1 + P4) * 0.5f, P4}, 1)
929 Возвращает true
```

<a id="sym-193726"></a>

## DeltaGenAuxFiles::ConvertEaseOutToCubic

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterAuxFiles.cpp, строка 933 · function

```
bool DeltaGenAuxFiles::ConvertEaseOutToCubic(TArray<FVector4> & Values)
```

AST · строки 933–965

```
936 Если (Values.Num() != 4)
938   Возвращает false
958 Объявляет — const FVector4& P0 = Values[0];
959 Объявляет — const FVector4& P2 = Values[2];
960 Объявляет — const FVector4& P6 = Values[3];
961 Объявляет — FVector4 P5 = LineHorizontalIntersection(P0, P2, P6);
963 Вызывает Values.Insert({P2, (P2 + P5) * 0.5f, P5}, 3)
964 Возвращает true
```

<a id="sym-193727"></a>

## DeltaGenAuxFiles::ConvertEaseInAndEaseOutToCubic

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterAuxFiles.cpp, строка 968 · function

```
bool DeltaGenAuxFiles::ConvertEaseInAndEaseOutToCubic(TArray<FVector4> & Values)
```

AST · строки 968–1008

```
971 Если (Values.Num() != 4)
973   Возвращает false
995 Объявляет — const FVector4& P0 = Values[0];
996 Объявляет — const FVector4& P4 = Values[1];
997 Объявляет — const FVector4& P5 = Values[2];
998 Объявляет — const FVector4& P9 = Values[3];
1000 Объявляет — FVector4 P1 = LineHorizontalIntersection(P4, P5, P0);
1001 Объявляет — FVector4 P8 = LineHorizontalIntersection(P4, P5, P9);
1003 Вызывает Values.Reserve(10)
1004 Вызывает Values.Insert({P1, (P1 + P4) * 0.5f, P4}, 1)
1005 Вызывает Values.Insert({P5, (P5 + P8) * 0.5f, P8}, 6)
1007 Возвращает true
```

<a id="sym-193728"></a>

## DeltaGenAuxFiles::ParseInterpolatorNode

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterAuxFiles.cpp, строка 1010 · function

```
bool DeltaGenAuxFiles::ParseInterpolatorNode(const FXmlNode * InInterpolatorNode,EDeltaGenAnimationInterpolation & OutInterpolation,TArray<FVector4> & OutValues)
```

AST · строки 1010–1094

```
1012 Объявляет — TArray<const FXmlNode*> InterpolationCurveNodes;
1013 Перебор — for (const FXmlNode* InterpolationCurveNode : FXmlNodeChildren(InInterpolatorNode))
1015   Если (TEXT("InterpolationCurve") == InterpolationCurveNode->GetTag())
1017     Вызывает InterpolationCurveNodes.Add(InterpolationCurveNode)
1023 Объявляет — int32 InterpolationCurvesCount = InterpolationCurveNodes.Num();
1024 Если (InterpolationCurvesCount == 1)
1026   Вызывает ParseInterpolationCurveNode(InterpolationCurveNodes[0], OutValues)
1028 Иначе
1028   Если (InterpolationCurvesCount == 3)
1030     Объявляет — TArray<FVector4> XValues;
1031     Объявляет — TArray<FVector4> YValues;
1032     Объявляет — TArray<FVector4> ZValues;
1033     Вызывает ParseInterpolationCurveNode(InterpolationCurveNodes[0], XValues)
1034     Вызывает ParseInterpolationCurveNode(InterpolationCurveNodes[1], YValues)
1035     Вызывает ParseInterpolationCurveNode(InterpolationCurveNodes[2], ZValues)
1037     Объявляет — int32 NumValues = XValues.Num();
1038     Вызывает ensure(NumValues == YValues.Num() && NumValues == ZValues.Num())
1040     Вызывает OutValues.SetNumUninitialized(NumValues)
1041     Цикл — for (int32 Index = 0; Index < NumValues; ++Index)
1044       Записывает в OutValues[Index] значение FVector4(XValues[Index].Y, YValues[Index].Y, ZValues[Index].Y, 0.0f)
1050   Иначе
1053     Возвращает false
1056 Объявляет — bool bSuccess = true;
1058 Объявляет — FString TypeAttribute = InInterpolatorNode->GetAttribute(TEXT("Type"));
1059 Если (TEXT("Linear") == TypeAttribute)
1061   Записывает в OutInterpolation значение EDeltaGenAnimationInterpolation::Linear
1063 Иначе
1063   Если (TEXT("Smooth") == TypeAttribute)
1065     Записывает в OutInterpolation значение EDeltaGenAnimationInterpolation::Cubic
1067   Иначе
1067     Если (TEXT("Constant") == TypeAttribute)
1069       Записывает в OutInterpolation значение EDeltaGenAnimationInterpolation::Constant
1071     Иначе
1071       Если (TEXT("EaseIn") == TypeAttribute)
1073         Записывает в OutInterpolation значение EDeltaGenAnimationInterpolation::Cubic
1074         Записывает в bSuccess значение ConvertEaseInToCubic(OutValues)
1076       Иначе
1076         Если (TEXT("EaseOut") == TypeAttribute)
1078           Записывает в OutInterpolation значение EDeltaGenAnimationInterpolation::Cubic
1079           Записывает в bSuccess значение ConvertEaseOutToCubic(OutValues)
1081         Иначе
1081           Если (TEXT("EaseInAndEaseOut") == TypeAttribute)
1083             Записывает в OutInterpolation значение EDeltaGenAnimationInterpolation::Cubic
1084             Записывает в bSuccess значение ConvertEaseInAndEaseOutToCubic(OutValues)
1086           Иначе
1088             Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Warning, "Unsupported DeltaGen interpolation type '%ls'", *TypeAttribute)
1089             Записывает в OutInterpolation значение EDeltaGenAnimationInterpolation::Unsupported
1090             Записывает в bSuccess значение false
1093 Возвращает bSuccess
```

<a id="sym-193729"></a>

## DeltaGenAuxFiles::ExtractEncodedFramerateMultiplier

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterAuxFiles.cpp, строка 1099 · function

```
float DeltaGenAuxFiles::ExtractEncodedFramerateMultiplier(TArray<FVector4> & ControlPoints)
```

AST · строки 1099–1118

```
1101 Объявляет — float Multiplier = 1.0f;
1103 Если (ControlPoints.Num() > 0)
1105   Объявляет — const FVector4& LastPoint = ControlPoints.Last();
1106   Если (!FMath::IsNearlyZero(LastPoint.Y))
1108     Записывает в Multiplier значение LastPoint.X / LastPoint.Y
1110     Перебор — for (FVector4& ControlPoint : ControlPoints)
1112       Обновляет ControlPoint.X операцией /= с Multiplier
1117 Возвращает Multiplier
```

<a id="sym-193730"></a>

## DeltaGenAuxFiles::LoadTMLFile

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterAuxFiles.cpp, строка 1120 · function

```
bool DeltaGenAuxFiles::LoadTMLFile(const TCHAR * InFilePath,FDatasmithDeltaGenImportTmlResult & OutResult)
```

AST · строки 1120–1427

```
1122 Объявляет — FXmlFile TmlFile;
1124 Объявляет — TArray<FString> FileContentLines;
1125 Если (!FFileHelper::LoadFileToStringArray(FileContentLines, InFilePath))
1127   Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Error, "Couldn't read VAR file: %ls", InFilePath)
1130 Вызывает FixDeltaGenXml(FileContentLines)
1133 Объявляет — FString FileContent = FString::Join(FileContentLines, TEXT("\n"));
1135 Если (!TmlFile.LoadFile(FileContent, EConstructMethod::ConstructFromBuffer))
1137   Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Error, "Couldn't open TML file: %ls", *TmlFile.GetLastError())
1138   Возвращает false
1141 Объявляет — const FXmlNode* RootNode = TmlFile.GetRootNode();
1142 Объявляет — const FXmlNode* ProductAspectsNode = RootNode->FindChildNode(TEXT("ProductAspects"));
1143 Если (!ProductAspectsNode)
1145   Возвращает false
1148 Объявляет — const FXmlNode* AspectContainerNode = ProductAspectsNode->FindChildNode(TEXT("AspectContainer"));
1149 Если (!AspectContainerNode)
1151   Возвращает false
1154 Объявляет — const FXmlNode* AnimationsNode = nullptr;
1155 Перебор — for(const FXmlNode* Node: FXmlNodeChildren(AspectContainerNode))
1157   Если (TEXT("Aspect") != Node->GetTag())
1159     Переходит к следующей итерации — continue;
1161   Если (TEXT("Animations") != Node->GetAttribute(TEXT("Type")))
1163     Переходит к следующей итерации — continue;
1165   Записывает в AnimationsNode значение Node
1166   Выходит из ближайшего цикла или switch — break;
1169 Если (!AnimationsNode)
1171   Возвращает false
1175 Объявляет — float FileFramerate = 30.0f;
1177 Перебор — for(const FXmlNode* Node: FXmlNodeChildren(AnimationsNode))
1179   Если (TEXT("FPS") == Node->GetTag())
1181     Объявляет — float Framerate = FCString::Atof(*Node->GetContent());
1182     Если (!FMath::IsNearlyZero(Framerate))
1184       Записывает в FileFramerate значение Framerate
1188   Если (TEXT("Timeline") != Node->GetTag())
1190     Переходит к следующей итерации — continue;
1193   Объявляет — auto AnimationGroupNode = Node;
1195   Объявляет — FString TimelineName = AnimationGroupNode->GetAttribute(TEXT("Name"));
1197   Объявляет — FDeltaGenTmlDataTimeline& Timeline = *(new(OutResult.Timelines) FDeltaGenTmlDataTimeline);
1199   Записывает в Timeline.Name значение TimelineName
1204   Объявляет — TArray<float> FramerateMultipliers;
1206   Перебор — for(const FXmlNode* AnimationNode: FXmlNodeChildren(AnimationGroupNode))
1208     Если (TEXT("Animation") != AnimationNode->GetTag())
1210       Переходит к следующей итерации — continue;
1214     Если (TEXT("SceneObjectAxisAngleAnimationContainer") != AnimationNode->GetAttribute(TEXT("Type")) && TEXT("SceneObjectAnimationContainer") != AnimationNode->GetAttribute(TEXT("Type")))
1217       Переходит к следующей итерации — continue;
1220     Объявляет — FDeltaGenTmlDataTimelineAnimation& TimelineAnimation = *(new(Timeline.Animations) FDeltaGenTmlDataTimelineAnimation);
1223     Объявляет — const FXmlNode* SceneObjectAnimationContainerNode = AnimationNode;
1225     Объявляет — const FXmlNode* TargetResolverNode = SceneObjectAnimationContainerNode->FindChildNode(TEXT("TargetResolver"));
1227     Если (!TargetResolverNode)
1229       Переходит к следующей итерации — continue;
1232     Записывает в TimelineAnimation.DelayMs значение FCString::Atof(*SceneObjectAnimationContainerNode->GetAttribute(TEXT("Delay")))
1234     Объявляет — FString TargetName;
1236     Если (const FXmlNode* TargetNode = TargetResolverNode->FindChildNode(TEXT("Target")))
1238       Если (const FXmlNode* DatasNode = TargetNode->FindChildNode(TEXT("datas")))
1240         Если (const FXmlNode* DataNode = DatasNode->FindChildNode(TEXT("data")))
1242           Если (const FXmlNode* ValueNode = DataNode->FindChildNode(TEXT("value")))
1244             Если (const FXmlNode* MetaDataQueryNode = ValueNode->FindChildNode(TEXT("metaDataQuery")))
1246               Объявляет — const FXmlNode* ConstraintNode = MetaDataQueryNode;
1249               Если (const FXmlNode* ConstraintGroupNode = ConstraintNode->FindChildNode(TEXT("constraintGroup")))
1251                 Записывает в ConstraintNode значение ConstraintGroupNode
1254               Если (const FXmlNode* ObjectNameConstraintNode = ConstraintNode->FindChildNode(TEXT("objectNameConstraint")))
1256                 Записывает в TargetName значение ObjectNameConstraintNode->GetAttribute(TEXT("value"))
1263       Если (TargetName.IsEmpty())
1265         Если (const FXmlNode* NameNode = TargetNode->FindChildNode(TEXT("name")))
1267           Записывает в TargetName значение NameNode->GetContent()
1273     Записывает в TimelineAnimation.TargetNode значение FName(*DatasmitDeltaGenSanitizeObjectName(TargetName))
1275     Перебор — for(const FXmlNode* ObjectAnimationNode: FXmlNodeChildren(SceneObjectAnimationContainerNode))
1277       Если (TEXT("Animation") != ObjectAnimationNode->GetTag())
1279         Переходит к следующей итерации — continue;
1282       Объявляет — EDeltaGenTmlDataAnimationTrackType AnimationType = EDeltaGenTmlDataAnimationTrackType::Unsupported;
1283       Если (TEXT("SceneObjectTranslationAnimation") == ObjectAnimationNode->GetAttribute(TEXT("Type")))
1285         Записывает в AnimationType значение EDeltaGenTmlDataAnimationTrackType::Translation
1287       Иначе
1287         Если (TEXT("SceneObjectRotationAnimation") == ObjectAnimationNode->GetAttribute(TEXT("Type")))
1289           Записывает в AnimationType значение EDeltaGenTmlDataAnimationTrackType::Rotation
1291         Иначе
1291           Если (TEXT("SceneObjectEulerAnimation") == ObjectAnimationNode->GetAttribute(TEXT("Type")))
1293             Записывает в AnimationType значение EDeltaGenTmlDataAnimationTrackType::RotationDeltaGenEuler
1295           Иначе
1295             Если (TEXT("SceneObjectScaleAnimation") == ObjectAnimationNode->GetAttribute(TEXT("Type")))
1297               Записывает в AnimationType значение EDeltaGenTmlDataAnimationTrackType::Scale
1299             Иначе
1299               Если (TEXT("SceneObjectCenterAnimation") == ObjectAnimationNode->GetAttribute(TEXT("Type")))
1301                 Записывает в AnimationType значение EDeltaGenTmlDataAnimationTrackType::Center
1304       Объявляет — FDeltaGenTmlDataAnimationTrack& AnimationTrack = *(new(TimelineAnimation.Tracks) FDeltaGenTmlDataAnimationTrack);
1305       Записывает в AnimationTrack.Type значение AnimationType
1306       Записывает в AnimationTrack.DelayMs значение FCString::Atof(*ObjectAnimationNode->GetAttribute(TEXT("Delay")))
1308       Объявляет — TArray<FVector4> Values;
1309       Объявляет — TArray<FVector4> ValueControlPoints;
1310       Объявляет — TArray<FVector4> KeyControlPoints;
1312       Объявляет — bool bSuccess = true;
1314       Объявляет — const FXmlNode* AnimationFunctionNodes = ObjectAnimationNode->FindChildNode(TEXT("AnimationFunction"));
1315       Перебор — for (const FXmlNode* AnimationFunctionNode: FXmlNodeChildren(AnimationFunctionNodes))
1317         Если (TEXT("Interpolator") == AnimationFunctionNode->GetTag())
1320           Если (TEXT("Base") == AnimationFunctionNode->GetAttribute(TEXT("Role")))
1322             Обновляет bSuccess операцией &= с ParseInterpolatorNode(AnimationFunctionNode, AnimationTrack.ValueInterpolation, ValueControlPoints)
1325           Если (TEXT("TimeAdjustment") == AnimationFunctionNode->GetAttribute(TEXT("Role")))
1327             Обновляет bSuccess операцией &= с ParseInterpolatorNode(AnimationFunctionNode, AnimationTrack.KeyInterpolation, KeyControlPoints)
1328             Если (bSuccess)
1330               Вызывает FramerateMultipliers.Add(ExtractEncodedFramerateMultiplier(KeyControlPoints))
1334         Иначе
1334           Если (TEXT("Sequence") == AnimationFunctionNode->GetTag())
1336             Если (TEXT("Base") == AnimationFunctionNode->GetAttribute(TEXT("Role")))
1338               Объявляет — const FXmlNode* KeyframesNode = AnimationFunctionNode->FindChildNode(TEXT("Keyframes"));
1339               Если (!KeyframesNode)
1341                 Переходит к следующей итерации — continue;
1344               Объявляет — const FXmlNode* KeysNode = KeyframesNode->FindChildNode(TEXT("Keys"));
1345               Если (!KeysNode)
1347                 Переходит к следующей итерации — continue;
1350               Объявляет — const FXmlNode* ValuesNode = KeyframesNode->FindChildNode(TEXT("Values"));
1351               Если (!ValuesNode)
1353                 Переходит к следующей итерации — continue;
1357               Объявляет — const FString& KeysText = KeysNode->GetContent();
1358               Объявляет — TArray<FString> KeysStrings;
1359               Вызывает AnimationTrack.Keys.Empty()
1360               Если (1 < KeysText.ParseIntoArray(KeysStrings, TEXT(";")))
1362                 Перебор — for(const FString& KeyString: KeysStrings)
1364                   Вызывает AnimationTrack.Keys.Add(FCString::Atof(*KeyString))
1369               Объявляет — const FString& ValuesText = ValuesNode->GetContent();
1370               Вызывает ParsePointsText(ValuesText, Values)
1375       Если (!bSuccess)
1377         Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Warning, "Invalid animation for node '%ls' within timeline '%ls'!", *TargetName, *TimelineName)
1384       Если (AnimationType == EDeltaGenTmlDataAnimationTrackType::Rotation)
1386         Перебор — for (FVector4& Value : Values)
1388           Объявляет — FVector Euler = FQuat(Value[0], -Value[1], Value[2], -Value[3]).Euler();
1389           Записывает в Value значение FVector4(Euler, 0.0f)
1395       Вызывает AnimationTrack.Values.Append(Values)
1396       Вызывает AnimationTrack.ValueControlPoints.Append(ValueControlPoints)
1397       Вызывает AnimationTrack.KeyControlPoints.Append(KeyControlPoints)
1414   Объявляет — float ConsistentMultiplier = FramerateMultipliers.Num() > 0 ? FramerateMultipliers[0] : 1.0f;
1415   Перебор — for (float Multiplier : FramerateMultipliers)
1417     Если (!FMath::IsNearlyEqual(Multiplier, ConsistentMultiplier))
1419       Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Warning, "Inconsistent framerate for timeline '%ls'", *TimelineName)
1420       Выходит из ближайшего цикла или switch — break;
1424   Записывает в Timeline.Framerate значение FileFramerate * ConsistentMultiplier
1426 Возвращает true
```

<a id="sym-193731"></a>

## FDatasmithDeltaGenAuxFiles::ParseVarFile

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterAuxFiles.cpp, строка 1430 · function

```
FDatasmithDeltaGenImportVariantsResult FDatasmithDeltaGenAuxFiles::ParseVarFile(const FString & InFilePath)
```

AST · строки 1430–1475

```
1432 Объявляет — FDatasmithDeltaGenImportVariantsResult Result;
1433 Если (InFilePath.IsEmpty())
1435   Возвращает Result
1438 Если (FPaths::FileExists(InFilePath) && FPaths::GetExtension(InFilePath, false) == TEXT("var"))
1440   Вызывает DeltaGenAuxFiles::LoadVARFile(*InFilePath, Result)
1442   Перебор — for (const FDeltaGenVarDataVariantSwitch& Switch : Result.VariantSwitches)
1444     Выбор ветви — switch (Switch.Type)
1446       Ветка EDeltaGenVarDataVariantSwitchType::SwitchObject
1447         Вызывает Result.SwitchObjects.Add(Switch.SwitchObject.TargetSwitchObject)
1448         Выходит из ближайшего цикла или switch — break;
1449       Ветка EDeltaGenVarDataVariantSwitchType::Geometry
1450         Вызывает Result.ToggleObjects.Append(Switch.Geometry.TargetNodes)
1451         Выходит из ближайшего цикла или switch — break;
1452       Ветка EDeltaGenVarDataVariantSwitchType::ObjectSet
1453         Перебор — for (const FDeltaGenVarDataObjectSetVariant& Var : Switch.ObjectSet.Variants)
1455           Перебор — for (const FDeltaGenVarDataObjectSetVariantValue& Value : Var.Values)
1457             Вызывает Result.ObjectSetObjects.Add(Value.TargetNodeNameSanitized)
1459           Вызывает Result.ObjectSetObjects.Remove((FName)NAME_None)
1461         Выходит из ближайшего цикла или switch — break;
1462       Ветка default
1463         Выходит из ближайшего цикла или switch — break;
1467   Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Verbose, "Imported %d variants/variant sets", Result.VariantSwitches.Num())
1469 Иначе
1471   Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Warning, "Variants file '%ls' doesn't exist or is not a .var file!", *InFilePath)
1474 Возвращает Result
```

<a id="sym-193732"></a>

## FDatasmithDeltaGenAuxFiles::ParsePosFile

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterAuxFiles.cpp, строка 1477 · function

```
FDatasmithDeltaGenImportPosResult FDatasmithDeltaGenAuxFiles::ParsePosFile(const FString & InFilePath)
```

AST · строки 1477–1515

```
1479 Объявляет — FDatasmithDeltaGenImportPosResult Result;
1480 Если (InFilePath.IsEmpty())
1482   Возвращает Result
1485 Если (FPaths::FileExists(InFilePath) && FPaths::GetExtension(InFilePath, false) == TEXT("pos"))
1487   Вызывает DeltaGenAuxFiles::LoadPOSFile(*InFilePath, Result)
1489   Перебор — for (const FDeltaGenPosDataState& State : Result.PosStates)
1491     Перебор — for (const auto& StatePair : State.States)
1493       Вызывает Result.StateObjects.Add(FName(*StatePair.Key))
1496     Перебор — for (const auto& SwitchPair : State.Switches)
1498       Вызывает Result.SwitchObjects.Add(SwitchPair.Key)
1501     Перебор — for (const auto& MaterialPair : State.Materials)
1503       Вызывает Result.SwitchMaterialObjects.Add(FName(*MaterialPair.Key))
1507   Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Verbose, "Imported %d POS states", Result.PosStates.Num())
1509 Иначе
1511   Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Warning, "POS file '%ls' doesn't exist or is not a .pos file!", *InFilePath)
1514 Возвращает Result
```

<a id="sym-193733"></a>

## FDatasmithDeltaGenAuxFiles::ParseTmlFile

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterAuxFiles.cpp, строка 1517 · function

```
FDatasmithDeltaGenImportTmlResult FDatasmithDeltaGenAuxFiles::ParseTmlFile(const FString & InFilePath)
```

AST · строки 1517–1545

```
1519 Объявляет — FDatasmithDeltaGenImportTmlResult Result;
1520 Если (InFilePath.IsEmpty())
1522   Возвращает Result
1525 Если (FPaths::FileExists(InFilePath) && FPaths::GetExtension(InFilePath, false) == TEXT("tml"))
1527   Вызывает DeltaGenAuxFiles::LoadTMLFile(*InFilePath, Result)
1529   Перебор — for (const FDeltaGenTmlDataTimeline& Timeline: Result.Timelines)
1531     Перебор — for (const FDeltaGenTmlDataTimelineAnimation& Animation : Timeline.Animations)
1533       Вызывает Result.AnimatedObjects.Add(Animation.TargetNode)
1537   Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Verbose, "Imported animations of %d nodes", Result.AnimatedObjects.Num())
1539 Иначе
1541   Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Warning, "TML file '%ls' doesn't exist or is not a .tml file!", *InFilePath)
1544 Возвращает Result
```

<a id="sym-193734"></a>

## FDatasmithDeltaGenAuxFiles::ParseVarFile

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterAuxFiles.h, строка 41 · prototype

```
FDatasmithDeltaGenImportVariantsResult FDatasmithDeltaGenAuxFiles::ParseVarFile(const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0194.md#sym-193731)

<a id="sym-193735"></a>

## FDatasmithDeltaGenAuxFiles::ParsePosFile

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterAuxFiles.h, строка 42 · prototype

```
FDatasmithDeltaGenImportPosResult FDatasmithDeltaGenAuxFiles::ParsePosFile(const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0194.md#sym-193732)

<a id="sym-193736"></a>

## FDatasmithDeltaGenAuxFiles::ParseTmlFile

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterAuxFiles.h, строка 43 · prototype

```
FDatasmithDeltaGenImportTmlResult FDatasmithDeltaGenAuxFiles::ParseTmlFile(const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0194.md#sym-193733)

<a id="sym-193737"></a>

## FDatasmithDeltaGenImporterMaterialSelector::FDatasmithDeltaGenImporterMaterialSelector

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterMaterialSelector.cpp, строка 8 · function

```
FDatasmithDeltaGenImporterMaterialSelector::FDatasmithDeltaGenImporterMaterialSelector()
```

AST · строки 8–15

```
11 Вызывает ReferenceMaterial.FromSoftObjectPath( FSoftObjectPath("/DatasmithContent/Materials/FBXImporter/DeltaGenReference.DeltaGenReference") )
14 Вызывает ReferenceMaterialTransparent.FromSoftObjectPath( FSoftObjectPath("/DatasmithContent/Materials/FBXImporter/DeltaGenReferenceTransparent.DeltaGenReferenceTransparent") )
```

<a id="sym-193738"></a>

## FDatasmithDeltaGenImporterMaterialSelector::IsValid

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterMaterialSelector.cpp, строка 17 · function

```
bool FDatasmithDeltaGenImporterMaterialSelector::IsValid() const
```

AST · строки 17–20

```
19 Возвращает ReferenceMaterial.IsValid() && ReferenceMaterialTransparent.IsValid()
```

<a id="sym-193739"></a>

## FDatasmithDeltaGenImporterMaterialSelector::GetReferenceMaterial

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterMaterialSelector.cpp, строка 22 · function

```
const FDatasmithReferenceMaterial & FDatasmithDeltaGenImporterMaterialSelector::GetReferenceMaterial(const TSharedPtr<IDatasmithMaterialInstanceElement> & InDatasmithMaterial) const
```

Границы Ctags · строки 22–37

```
25 Объявляет — const TSharedPtr< IDatasmithKeyValueProperty > OpacityProperty = InDatasmithMaterial->GetPropertyByName(TEXT("Opacity"));
27 Объявляет — float OpacityValue;
29 Если ( OpacityProperty.IsValid() && GetFloat( OpacityProperty, OpacityValue ) && OpacityValue < 1.f )
33   Возвращает ReferenceMaterialTransparent
36 Возвращает ReferenceMaterial
```

<a id="sym-193740"></a>

## FDatasmithDeltaGenImporterMaterialSelector::IsValidMaterialType

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterMaterialSelector.cpp, строка 39 · function

```
bool FDatasmithDeltaGenImporterMaterialSelector::IsValidMaterialType(EDatasmithReferenceMaterialType InType) const
```

AST · строки 39–42

```
41 Возвращает InType == EDatasmithReferenceMaterialType::Auto || InType == EDatasmithReferenceMaterialType::Opaque || InType == EDatasmithReferenceMaterialType::Transparent
```

<a id="sym-193741"></a>

## FDatasmithDeltaGenImporterMaterialSelector::FDatasmithDeltaGenImporterMaterialSelector

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterMaterialSelector.h, строка 15 · prototype

```
FDatasmithDeltaGenImporterMaterialSelector::FDatasmithDeltaGenImporterMaterialSelector()
```

[Разбор связанной реализации](symbols-0194.md#sym-193737)

<a id="sym-193742"></a>

## FDatasmithDeltaGenImporterMaterialSelector::IsValid

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterMaterialSelector.h, строка 17 · prototype

```
bool FDatasmithDeltaGenImporterMaterialSelector::IsValid() const
```

[Разбор связанной реализации](symbols-0194.md#sym-193738)

<a id="sym-193743"></a>

## FDatasmithDeltaGenImporterMaterialSelector::GetReferenceMaterial

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterMaterialSelector.h, строка 18 · prototype

```
const FDatasmithReferenceMaterial & FDatasmithDeltaGenImporterMaterialSelector::GetReferenceMaterial(const TSharedPtr<IDatasmithMaterialInstanceElement> & InDatasmithMaterial) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193739)

<a id="sym-193744"></a>

## FDatasmithDeltaGenImporterMaterialSelector::IsValidMaterialType

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenImporterMaterialSelector.h, строка 21 · prototype

```
bool FDatasmithDeltaGenImporterMaterialSelector::IsValidMaterialType(EDatasmithReferenceMaterialType InType) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193740)

<a id="sym-193745"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDatasmithDeltaGenImport,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-193746"></a>

## DeltaGenProcessorImpl::MoveTracksToDummyAnimation

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenSceneProcessor.cpp, строка 17 · function

```
void DeltaGenProcessorImpl::MoveTracksToDummyAnimation(TSharedPtr<FDatasmithFBXSceneNode> & Dummy,EDeltaGenTmlDataAnimationTrackType TrackTypes,const FVector & TransOffset,TimelineToAnimations * FoundAnimations,TMap<FDeltaGenTmlDataTimeline *,TArray<FDeltaGenTmlDataTimelineAnimation>> & NewAnimationsPerTimeline)
```

AST · строки 17–63

```
23 Перебор — for (TPair<FDeltaGenTmlDataTimeline*, FDeltaGenTmlDataTimelineAnimation*>& AnimationInTimeline : *FoundAnimations)
25   Объявляет — FDeltaGenTmlDataTimeline* Timeline = AnimationInTimeline.Key;
26   Объявляет — FDeltaGenTmlDataTimelineAnimation* Animation = AnimationInTimeline.Value;
28   Объявляет — TArray<FDeltaGenTmlDataAnimationTrack>& Tracks = Animation->Tracks;
29   Объявляет — TArray<FDeltaGenTmlDataAnimationTrack> NewTracks;
30   Вызывает NewTracks.Reserve(Tracks.Num())
32   Цикл — for (int32 TrackIndex = Tracks.Num() - 1; TrackIndex >= 0; --TrackIndex)
34     Объявляет — FDeltaGenTmlDataAnimationTrack& ThisTrack = Tracks[TrackIndex];
36     Если (EnumHasAnyFlags(ThisTrack.Type, TrackTypes))
38       Если (EnumHasAnyFlags(ThisTrack.Type, EDeltaGenTmlDataAnimationTrackType::Translation))
40         Перебор — for (FVector& Value : ThisTrack.Values)
42           Обновляет Value операцией += с TransOffset
46       Вызывает NewTracks.Add(ThisTrack)
47       Вызывает Tracks.RemoveAt(TrackIndex)
52   Если (NewTracks.Num() > 0)
54     Объявляет — TArray<FDeltaGenTmlDataTimelineAnimation>& NewAnimations = NewAnimationsPerTimeline.FindOrAdd(Timeline);
56     Объявляет — FDeltaGenTmlDataTimelineAnimation* NewAnimation = new(NewAnimations) FDeltaGenTmlDataTimelineAnimation;
57     Записывает в NewAnimation->TargetNode значение *Dummy->Name
58     Записывает в NewAnimation->Tracks значение MoveTemp(NewTracks)
60     Вызывает Dummy->KeepNode()
```

<a id="sym-193747"></a>

## DeltaGenProcessorImpl::DecomposeRotationPivotsForNode

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenSceneProcessor.cpp, строка 65 · function

```
void DeltaGenProcessorImpl::DecomposeRotationPivotsForNode(TSharedPtr<FDatasmithFBXSceneNode> Node,TMap<FString,TimelineToAnimations> & NodeNamesToAnimations,TMap<FDeltaGenTmlDataTimeline *,TArray<FDeltaGenTmlDataTimelineAnimation>> & NewAnimationsPerTimeline)
```

AST · строки 65–110

```
69 Если (!Node.IsValid() || Node->RotationPivot.IsNearlyZero())
71   Завершает вызов без значения
74 Объявляет — TSharedPtr<FDatasmithFBXSceneNode> NodeParent = Node->Parent.Pin();
75 Если (!NodeParent.IsValid())
77   Завершает вызов без значения
80 Объявляет — FVector RotPivot = Node->RotationPivot;
81 Объявляет — FVector NodeLocation = Node->LocalTransform.GetTranslation();
82 Объявляет — FQuat NodeRotation = Node->LocalTransform.GetRotation();
84 Вызывает Node->RotationPivot.Set(0.0f, 0.0f, 0.0f)
85 Вызывает Node->LocalTransform.SetTranslation(-RotPivot)
86 Вызывает Node->LocalTransform.SetRotation(FQuat::Identity)
88 Объявляет — TSharedPtr<FDatasmithFBXSceneNode> Dummy = MakeShared<FDatasmithFBXSceneNode>();
89 Записывает в Dummy->Name значение Node->Name + TEXT("_RotationPivot")
90 Записывает в Dummy->OriginalName значение Dummy->Name
91 Записывает в Dummy->SplitNodeID значение Node->SplitNodeID
92 Вызывает Dummy->LocalTransform.SetTranslation(NodeLocation + RotPivot)
93 Вызывает Dummy->LocalTransform.SetRotation(NodeRotation)
95 Объявляет — const FVector TransOffset = RotPivot + Node->RotationOffset + Node->ScalingOffset;
97 Если (TimelineToAnimations* FoundAnimations = NodeNamesToAnimations.Find(Node->OriginalName))
99   Вызывает MoveTracksToDummyAnimation(Dummy, EDeltaGenTmlDataAnimationTrackType::Rotation | EDeltaGenTmlDataAnimationTrackType::RotationDeltaGenEuler | EDeltaGenTmlDataAnimationTrackType::Translation, TransOffset, FoundAnimations, NewAnimationsPerTimeline)
107 Вызывает Dummy->AddChild(Node)
108 Вызывает NodeParent->Children.Remove(Node)
109 Вызывает NodeParent->AddChild(Dummy)
```

<a id="sym-193748"></a>

## DeltaGenProcessorImpl::DecomposeScalingPivotsForNode

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenSceneProcessor.cpp, строка 112 · function

```
void DeltaGenProcessorImpl::DecomposeScalingPivotsForNode(TSharedPtr<FDatasmithFBXSceneNode> Node,TMap<FString,TimelineToAnimations> & NodeNamesToAnimations,TMap<FDeltaGenTmlDataTimeline *,TArray<FDeltaGenTmlDataTimelineAnimation>> & NewAnimationsPerTimeline)
```

AST · строки 112–157

```
116 Если (!Node.IsValid() || Node->ScalingPivot.IsNearlyZero())
118   Завершает вызов без значения
121 Объявляет — TSharedPtr<FDatasmithFBXSceneNode> NodeParent = Node->Parent.Pin();
122 Если (!NodeParent.IsValid())
124   Завершает вызов без значения
127 Объявляет — FVector ScalingPivot = Node->ScalingPivot;
128 Объявляет — FVector NodeLocation = Node->LocalTransform.GetTranslation();
129 Объявляет — FVector NodeScaling = Node->LocalTransform.GetScale3D();
131 Вызывает Node->ScalingPivot.Set(0.0f, 0.0f, 0.0f)
132 Вызывает Node->LocalTransform.SetTranslation(-ScalingPivot)
133 Вызывает Node->LocalTransform.SetScale3D(FVector::OneVector)
135 Объявляет — TSharedPtr<FDatasmithFBXSceneNode> Dummy = MakeShared<FDatasmithFBXSceneNode>();
136 Записывает в Dummy->Name значение Node->Name + TEXT("_ScalingPivot")
137 Записывает в Dummy->OriginalName значение Dummy->Name
138 Записывает в Dummy->SplitNodeID значение Node->SplitNodeID
139 Вызывает Dummy->LocalTransform.SetTranslation(NodeLocation + ScalingPivot)
140 Вызывает Dummy->LocalTransform.SetScale3D(NodeScaling)
142 Объявляет — const FVector TransOffset = ScalingPivot + Node->RotationOffset + Node->ScalingOffset;
144 Если (TimelineToAnimations* FoundAnimations = NodeNamesToAnimations.Find(Node->OriginalName))
146   Вызывает MoveTracksToDummyAnimation(Dummy, EDeltaGenTmlDataAnimationTrackType::Scale | EDeltaGenTmlDataAnimationTrackType::Translation, TransOffset, FoundAnimations, NewAnimationsPerTimeline)
154 Вызывает Dummy->AddChild(Node)
155 Вызывает NodeParent->Children.Remove(Node)
156 Вызывает NodeParent->AddChild(Dummy)
```

<a id="sym-193749"></a>

## DeltaGenProcessorImpl::CloneMaterialForAOTexture

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenSceneProcessor.cpp, строка 160 · function

```
TSharedPtr<FDatasmithFBXSceneMaterial> DeltaGenProcessorImpl::CloneMaterialForAOTexture(const TSharedPtr<FDatasmithFBXSceneMaterial> & Original,const FString & AOPath)
```

AST · строки 160–191

```
162 Если (!Original.IsValid() || AOPath.IsEmpty())
164   Возвращает nullptr
168 Перебор — for (const TWeakPtr<FDatasmithFBXSceneMaterial>& Clone : Original->ClonedMaterials)
170   Если (!Clone.IsValid())
172     Переходит к следующей итерации — continue;
175   Объявляет — TSharedPtr<FDatasmithFBXSceneMaterial> PinnedClone = Clone.Pin();
176   Если (FDatasmithFBXSceneMaterial::FTextureParams* AOTexture = PinnedClone->TextureParams.Find(TEXT("TexAO")))
178     Если (AOTexture->Path == AOPath)
180       Возвращает PinnedClone
185 Объявляет — TSharedPtr<FDatasmithFBXSceneMaterial> Clone = MakeShared<FDatasmithFBXSceneMaterial>(*Original);
186 Записывает в Clone->TextureParams.FindOrAdd(TEXT("TexAO")).Path значение AOPath
188 Вызывает Original->ClonedMaterials.Add(Clone)
190 Возвращает Clone
```

<a id="sym-193750"></a>

## DeltaGenProcessorImpl::FetchAOTexture

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenSceneProcessor.cpp, строка 197 · function

```
TSharedPtr<FDatasmithFBXSceneMaterial> DeltaGenProcessorImpl::FetchAOTexture(const FString & MeshName,TSharedPtr<FDatasmithFBXSceneMaterial> & Material,const TArray<FDirectoryPath> & TextureFolders)
```

AST · строки 197–250

```
199 Объявляет — UTextureFactory* TextureFactory = UTextureFactory::StaticClass()->GetDefaultObject<UTextureFactory>();
200 Если (TextureFolders.Num() == 0 || !TextureFactory)
202   Возвращает nullptr
206 Объявляет — TArray<FString> PotentialTextures;
207 Перебор — for (const FDirectoryPath& Dir : TextureFolders)
209   Объявляет — TArray<FString> Textures;
210   Вызывает IFileManager::Get().FindFiles(Textures, *Dir.Path, TEXT(""))
212   Перебор — for (const FString& Texture : Textures)
214     Если (TextureFactory->FactoryCanImport(Texture) && Texture.Contains(MeshName))
216       Вызывает PotentialTextures.Add(Dir.Path / Texture)
221 Если (PotentialTextures.Num() == 0)
223   Возвращает nullptr
226 Объявляет — FString AOTexPath = PotentialTextures[0];
227 Если (PotentialTextures.Num() > 1)
229   Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Warning, "Found more than one candidate for an AO texture matching mesh name '%ls', so texture '%ls' will be used. Better matching between texture and mesh name would help.", *MeshName, *AOTexPath)
232 Объявляет — TSharedPtr<FDatasmithFBXSceneMaterial> ClonedMaterial = nullptr;
233 Если (FDatasmithFBXSceneMaterial::FTextureParams* ExistingAOTexture = Material->TextureParams.Find(TEXT("TexAO")))
237   Если (ExistingAOTexture->Path != AOTexPath)
239     Записывает в ClonedMaterial значение DeltaGenProcessorImpl::CloneMaterialForAOTexture(Material, AOTexPath)
243 Иначе
245   Объявляет — FDatasmithFBXSceneMaterial::FTextureParams& Tex = Material->TextureParams.FindOrAdd(TEXT("TexAO"));
246   Записывает в Tex.Path значение AOTexPath
249 Возвращает ClonedMaterial
```

<a id="sym-193751"></a>

## FDatasmithDeltaGenSceneProcessor::FDatasmithDeltaGenSceneProcessor

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenSceneProcessor.cpp, строка 253 · function

```
FDatasmithDeltaGenSceneProcessor::FDatasmithDeltaGenSceneProcessor(FDatasmithFBXScene * InScene)
```

AST · строки 253–256

```
254 Инициализирует — : FDatasmithFBXSceneProcessor(InScene)
255 Пустое тело функции.
```

<a id="sym-193752"></a>

## FDatasmithDeltaGenSceneProcessor::SetupAOTextures

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenSceneProcessor.cpp, строка 258 · function

```
void FDatasmithDeltaGenSceneProcessor::SetupAOTextures(const TArray<FDirectoryPath> & TextureFolders)
```

AST · строки 258–286

```
260 Объявляет — TSet<TSharedPtr<FDatasmithFBXSceneMaterial>> UniqueMaterials{ Scene->Materials };
262 Объявляет — FDatasmithUniqueNameProvider UniqueNameProvider;
263 Перебор — for (const TSharedPtr<FDatasmithFBXSceneMaterial>& UniqueMaterial : UniqueMaterials)
265   Вызывает UniqueNameProvider.AddExistingName(UniqueMaterial->Name)
268 Перебор — for (TSharedPtr<FDatasmithFBXSceneNode>& Node : Scene->GetAllNodes())
270   Цикл — for (int32 Index = 0; Index < Node->Materials.Num(); ++Index)
272     Объявляет — TSharedPtr<FDatasmithFBXSceneMaterial>& Material = Node->Materials[Index];
274     Объявляет — TSharedPtr<FDatasmithFBXSceneMaterial> ClonedMaterial = DeltaGenProcessorImpl::FetchAOTexture(Node->Mesh->Name, Material, TextureFolders);
275     Если (ClonedMaterial.IsValid())
277       Записывает в ClonedMaterial->Name значение UniqueNameProvider.GenerateUniqueName(ClonedMaterial->Name)
279       Вызывает UniqueMaterials.Add(ClonedMaterial)
280       Записывает в Node->Materials[Index] значение ClonedMaterial
285 Записывает в Scene->Materials значение UniqueMaterials.Array()
```

<a id="sym-193753"></a>

## FDatasmithDeltaGenSceneProcessor::DecomposePivots

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenSceneProcessor.cpp, строка 288 · function

```
void FDatasmithDeltaGenSceneProcessor::DecomposePivots(TArray<FDeltaGenTmlDataTimeline> & Timelines)
```

AST · строки 288–318

```
291 Объявляет — TMap<FString, TimelineToAnimations> NodeNamesToAnimations;
292 Перебор — for (FDeltaGenTmlDataTimeline& Timeline : Timelines)
294   Перебор — for (FDeltaGenTmlDataTimelineAnimation& Animation : Timeline.Animations)
296     Объявляет — TimelineToAnimations& Animations = NodeNamesToAnimations.FindOrAdd(Animation.TargetNode.ToString());
297     Вызывает Animations.Add(&Timeline, &Animation)
302 Объявляет — TMap<FDeltaGenTmlDataTimeline*, TArray<FDeltaGenTmlDataTimelineAnimation>> NewAnimationsPerTimeline;
303 Перебор — for (TSharedPtr<FDatasmithFBXSceneNode> Node : Scene->GetAllNodes())
305   Вызывает DeltaGenProcessorImpl::DecomposeRotationPivotsForNode(Node, NodeNamesToAnimations, NewAnimationsPerTimeline)
306   Вызывает DeltaGenProcessorImpl::DecomposeScalingPivotsForNode(Node, NodeNamesToAnimations, NewAnimationsPerTimeline)
311 Перебор — for (TTuple<FDeltaGenTmlDataTimeline*, TArray<FDeltaGenTmlDataTimelineAnimation>> Pair : NewAnimationsPerTimeline)
313   Объявляет — FDeltaGenTmlDataTimeline* Timeline = Pair.Key;
314   Объявляет — const TArray<FDeltaGenTmlDataTimelineAnimation>& NewAnimations = Pair.Value;
316   Вызывает Timeline->Animations.Append(NewAnimations)
```

<a id="sym-193754"></a>

## FDatasmithDeltaGenSceneProcessor::FDatasmithDeltaGenSceneProcessor

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenSceneProcessor.h, строка 15 · prototype

```
FDatasmithDeltaGenSceneProcessor::FDatasmithDeltaGenSceneProcessor(FDatasmithFBXScene * InScene)
```

[Разбор связанной реализации](symbols-0194.md#sym-193751)

<a id="sym-193755"></a>

## FDatasmithDeltaGenSceneProcessor::SetupAOTextures

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenSceneProcessor.h, строка 21 · prototype

```
void FDatasmithDeltaGenSceneProcessor::SetupAOTextures(const TArray<FDirectoryPath> & TextureFolders)
```

[Разбор связанной реализации](symbols-0194.md#sym-193752)

Комментарий исходника

```
Fetches AO textures matching corresponding mesh names, and assigns them to materials used for each node.
May create additional materials, as we may have to clone material instances to use different AO textures per mesh.
```

<a id="sym-193756"></a>

## FDatasmithDeltaGenSceneProcessor::DecomposePivots

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenSceneProcessor.h, строка 27 · prototype

```
void FDatasmithDeltaGenSceneProcessor::DecomposePivots(TArray<FDeltaGenTmlDataTimeline> & Timelines)
```

[Разбор связанной реализации](symbols-0194.md#sym-193753)

Комментарий исходника

```
Decompose all scene nodes with nonzero rotation and scaling pivots
using dummy actors, and handle their animations
```

<a id="sym-193757"></a>

## FDatasmithDeltaGenTranslator::Initialize

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenTranslator.cpp, строка 12 · function

```
void FDatasmithDeltaGenTranslator::Initialize(FDatasmithTranslatorCapabilities & OutCapabilities)
```

AST · строки 12–19

```
14 Записывает в OutCapabilities.bIsEnabled значение true
15 Записывает в OutCapabilities.bParallelLoadStaticMeshSupported значение true
17 Объявляет — TArray<FFileFormatInfo>& Formats = OutCapabilities.SupportedFileFormats;
18 Вызывает Formats.Emplace(TEXT("fbx"), TEXT("DeltaGen Fbx files"))
```

<a id="sym-193758"></a>

## FDatasmithDeltaGenTranslator::IsSourceSupported

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenTranslator.cpp, строка 21 · function

```
bool FDatasmithDeltaGenTranslator::IsSourceSupported(const FDatasmithSceneSource & Source)
```

AST с фрагментами · строки 21–74

```
23 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(FDatasmithDeltaGenTranslator::IsSourceSupported) const
25 Объявляет — FString& FilePath = Source.GetSourceFile();
26 Объявляет — const FString& Extension = Source.GetSourceFileExtension();
27 Если (!Extension.Equals(TEXT("fbx"), ESearchCase::IgnoreCase))
29   Возвращает false
32 Объявляет — FArchive* Reader = IFileManager::Get().CreateFileReader( *FilePath );
33 Если ( !Reader )
35   Возвращает false
38 Объявляет — ANSICHAR Header[64*1024] = { 0 };
39 Вызывает Reader->Serialize(Header, FMath::Min(Reader->TotalSize(), (int64)sizeof(Header) - 1))
40 Операция — delete Reader
43 Цикл — for (int32 Index = 0; Index < sizeof(Header) - 1; ++Index)
45   Если (Header[Index] == '\0')
47     Записывает в Header[Index] значение '.'
57 Объявляет — const ANSICHAR* TagName = FPlatformString::Strstr(Header, "Original|ApplicationName");
58 Если (TagName)
60   Объявляет — const ANSICHAR* TagType = FPlatformString::Strstr(TagName, "KString");
61   Если (TagType)
63     Объявляет — const ANSICHAR* TagData = FPlatformString::Strstr(TagType, "RTT_AG");
64     Если (TagData)
67       Возвращает (TagData - TagName) < 256
73 Возвращает false
```

<a id="sym-193759"></a>

## FDatasmithDeltaGenTranslator::LoadScene

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenTranslator.cpp, строка 76 · function

```
bool FDatasmithDeltaGenTranslator::LoadScene(TSharedRef<IDatasmithScene> OutScene)
```

AST с фрагментами · строки 76–98

```
78 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDatasmithDeltaGenTranslator::LoadScene) OutScene->SetHost(TEXT("DeltaGenTranslator"))
82 Записывает в Importer значение MakeShared<FDatasmithDeltaGenImporter>(OutScene, ImportOptions.Get())
84 Объявляет — const FString& FilePath = GetSource().GetSourceFile();
85 Если (!Importer->OpenFile(FilePath))
87   Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Log, "Failed to open file '%ls'!", *FilePath)
88   Возвращает false
91 Если (!Importer->SendSceneToDatasmith())
93   Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Log, "Failed to convert the DeltaGen FBX scene '%ls' to Datasmith!", OutScene->GetName())
94   Возвращает false
97 Возвращает true
```

<a id="sym-193760"></a>

## FDatasmithDeltaGenTranslator::UnloadScene

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenTranslator.cpp, строка 100 · function

```
void FDatasmithDeltaGenTranslator::UnloadScene()
```

AST · строки 100–106

```
102 Если (Importer)
104   Вызывает Importer->UnloadScene()
```

<a id="sym-193761"></a>

## FDatasmithDeltaGenTranslator::LoadStaticMesh

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenTranslator.cpp, строка 108 · function

```
bool FDatasmithDeltaGenTranslator::LoadStaticMesh(const TSharedRef<IDatasmithMeshElement> MeshElement,FDatasmithMeshElementPayload & OutMeshPayload)
```

AST · строки 108–122

```
110 Если (ensure(Importer.IsValid()))
112   Объявляет — TArray<FMeshDescription> MeshDescriptions;
113   Вызывает Importer->GetGeometriesForMeshElementAndRelease(MeshElement, MeshDescriptions)
114   Если (MeshDescriptions.Num() > 0)
116     Вызывает OutMeshPayload.LodMeshes.Add(MoveTemp(MeshDescriptions[0]))
117     Возвращает true
121 Возвращает false
```

<a id="sym-193762"></a>

## FDatasmithDeltaGenTranslator::LoadLevelSequence

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenTranslator.cpp, строка 124 · function

```
bool FDatasmithDeltaGenTranslator::LoadLevelSequence(const TSharedRef<IDatasmithLevelSequenceElement> LevelSequenceElement,FDatasmithLevelSequencePayload & OutLevelSequencePayload)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 124–138

```
137 Возвращает false
```

<a id="sym-193763"></a>

## FDatasmithDeltaGenTranslator::GetSceneImportOptions

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenTranslator.cpp, строка 140 · function

```
void FDatasmithDeltaGenTranslator::GetSceneImportOptions(TArray<TObjectPtr<UDatasmithOptionsBase>> & Options)
```

AST · строки 140–151

```
142 Если (!ImportOptions.IsValid())
144   Объявляет — const FString& FilePath = GetSource().GetSourceFile();
146   Записывает в ImportOptions значение Datasmith::MakeOptions<UDatasmithDeltaGenImportOptions>()
147   Вызывает ImportOptions->ResetPaths(FilePath, false)
150 Вызывает Options.Add(ImportOptions.Get())
```

<a id="sym-193764"></a>

## FDatasmithDeltaGenTranslator::SetSceneImportOptions

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenTranslator.cpp, строка 153 · function

```
void FDatasmithDeltaGenTranslator::SetSceneImportOptions(const TArray<TObjectPtr<UDatasmithOptionsBase>> & Options)
```

AST · строки 153–167

```
155 Перебор — for (const TObjectPtr<UDatasmithOptionsBase>& OptionPtr : Options)
157   Если (UDatasmithDeltaGenImportOptions* InImportOptions = Cast<UDatasmithDeltaGenImportOptions>(OptionPtr))
159     Вызывает ImportOptions.Reset(InImportOptions)
163 Если (Importer.IsValid())
165   Вызывает Importer->SetImportOptions(ImportOptions.Get())
```

<a id="sym-193765"></a>

## FDatasmithDeltaGenTranslator::GetFName

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenTranslator.h, строка 13 · function

```
FName FDatasmithDeltaGenTranslator::GetFName() const
```

AST · строки 13–13

```
13 Возвращает "DatasmithDeltaGenTranslator"
```

<a id="sym-193766"></a>

## FDatasmithDeltaGenTranslator::Initialize

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenTranslator.h, строка 15 · prototype

```
void FDatasmithDeltaGenTranslator::Initialize(FDatasmithTranslatorCapabilities & OutCapabilities)
```

[Разбор связанной реализации](symbols-0194.md#sym-193757)

<a id="sym-193767"></a>

## FDatasmithDeltaGenTranslator::IsSourceSupported

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenTranslator.h, строка 16 · prototype

```
bool FDatasmithDeltaGenTranslator::IsSourceSupported(const FDatasmithSceneSource & Source)
```

[Разбор связанной реализации](symbols-0194.md#sym-193758)

<a id="sym-193768"></a>

## FDatasmithDeltaGenTranslator::LoadScene

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenTranslator.h, строка 18 · prototype

```
bool FDatasmithDeltaGenTranslator::LoadScene(TSharedRef<IDatasmithScene> OutScene)
```

[Разбор связанной реализации](symbols-0194.md#sym-193759)

<a id="sym-193769"></a>

## FDatasmithDeltaGenTranslator::UnloadScene

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenTranslator.h, строка 19 · prototype

```
void FDatasmithDeltaGenTranslator::UnloadScene()
```

[Разбор связанной реализации](symbols-0194.md#sym-193760)

<a id="sym-193770"></a>

## FDatasmithDeltaGenTranslator::LoadStaticMesh

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenTranslator.h, строка 21 · prototype

```
bool FDatasmithDeltaGenTranslator::LoadStaticMesh(const TSharedRef<IDatasmithMeshElement> MeshElement,FDatasmithMeshElementPayload & OutMeshPayload)
```

[Разбор связанной реализации](symbols-0194.md#sym-193761)

<a id="sym-193771"></a>

## FDatasmithDeltaGenTranslator::LoadLevelSequence

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenTranslator.h, строка 22 · prototype

```
bool FDatasmithDeltaGenTranslator::LoadLevelSequence(const TSharedRef<IDatasmithLevelSequenceElement> LevelSequenceElement,FDatasmithLevelSequencePayload & OutLevelSequencePayload)
```

[Разбор связанной реализации](symbols-0194.md#sym-193762)

<a id="sym-193772"></a>

## FDatasmithDeltaGenTranslator::GetSceneImportOptions

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenTranslator.h, строка 24 · prototype

```
void FDatasmithDeltaGenTranslator::GetSceneImportOptions(TArray<TObjectPtr<UDatasmithOptionsBase>> & Options)
```

[Разбор связанной реализации](symbols-0194.md#sym-193763)

<a id="sym-193773"></a>

## FDatasmithDeltaGenTranslator::SetSceneImportOptions

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenTranslator.h, строка 25 · prototype

```
void FDatasmithDeltaGenTranslator::SetSceneImportOptions(const TArray<TObjectPtr<UDatasmithOptionsBase>> & Options)
```

[Разбор связанной реализации](symbols-0194.md#sym-193764)

<a id="sym-193774"></a>

## FDeltaGenTranslatorModule::StartupModule

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenTranslatorModule.cpp, строка 13 · function

```
void FDeltaGenTranslatorModule::StartupModule()
```

AST · строки 13–21

```
16 Вызывает FModuleManager::Get().LoadModule(TEXT("DatasmithTranslator"))
18 Вызывает FDatasmithReferenceMaterialManager::Get().RegisterSelector(TEXT("Deltagen"), MakeShared< FDatasmithDeltaGenImporterMaterialSelector >())
20 Вызывает Datasmith::RegisterTranslator<FDatasmithDeltaGenTranslator>()
```

<a id="sym-193775"></a>

## FDeltaGenTranslatorModule::ShutdownModule

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenTranslatorModule.cpp, строка 23 · function

```
void FDeltaGenTranslatorModule::ShutdownModule()
```

AST · строки 23–26

```
25 Вызывает Datasmith::UnregisterTranslator<FDatasmithDeltaGenTranslator>()
```

<a id="sym-193776"></a>

## IMPLEMENT_MODULE

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenTranslatorModule.cpp, строка 29 · prototype

```
IMPLEMENT_MODULE(FDeltaGenTranslatorModule,DatasmithDeltaGenTranslator)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-193777"></a>

## FDeltaGenVariantConverterImpl::MergeVariants

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenVariantConverter.cpp, строка 16 · function

```
void FDeltaGenVariantConverterImpl::MergeVariants(TSharedPtr<IDatasmithVariantElement> FromVariantA,TSharedPtr<IDatasmithVariantElement> IntoVariantB)
```

AST · строки 16–54

```
18 Объявляет — TMap<TWeakPtr<IDatasmithActorElement>, TSharedPtr<IDatasmithActorBindingElement>> BindingsInB;
19 Цикл — for (int32 BindingIndex = 0; BindingIndex < IntoVariantB->GetActorBindingsCount(); ++BindingIndex)
21   Объявляет — TSharedPtr<IDatasmithActorBindingElement> Binding = IntoVariantB->GetActorBinding(BindingIndex);
22   Объявляет — TWeakPtr<IDatasmithActorElement> Actor = Binding->GetActor();
23   Вызывает BindingsInB.Add(Actor, Binding)
26 Цикл — for (int32 BindingIndex = 0; BindingIndex < FromVariantA->GetActorBindingsCount(); ++BindingIndex)
28   Объявляет — TSharedPtr<IDatasmithActorBindingElement> BindingFromA = FromVariantA->GetActorBinding(BindingIndex);
29   Объявляет — TWeakPtr<IDatasmithActorElement> Actor = BindingFromA->GetActor();
33   Если (TSharedPtr<IDatasmithActorBindingElement>* FoundBindingInB = BindingsInB.Find(Actor))
36     Если (BindingFromA == *FoundBindingInB)
38       Переходит к следующей итерации — continue;
41     Цикл — for (int32 PropIndex = 0; PropIndex < BindingFromA->GetPropertyCapturesCount(); ++PropIndex)
43       Объявляет — TSharedPtr<IDatasmithBasePropertyCaptureElement> PropertyCapture = BindingFromA->GetPropertyCapture(PropIndex);
44       Вызывает (*FoundBindingInB)->AddPropertyCapture(PropertyCapture.ToSharedRef())
48   Иначе
50     Вызывает IntoVariantB->AddActorBinding(BindingFromA.ToSharedRef())
51     Вызывает BindingsInB.Add(Actor, BindingFromA)
```

<a id="sym-193778"></a>

## FDeltaGenVariantConverter::ConvertVariants

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenVariantConverter.cpp, строка 57 · function

```
TSharedPtr<IDatasmithLevelVariantSetsElement> FDeltaGenVariantConverter::ConvertVariants(TArray<FDeltaGenVarDataVariantSwitch> & Vars,TArray<FDeltaGenPosDataState> & PosStates,FActorMap & ActorsByOriginalName,FMaterialMap & MaterialsByName)
```

AST · строки 57–623

```
59 Если (Vars.Num() == 0 && PosStates.Num() == 0)
61   Возвращает nullptr
64 Объявляет — TSharedPtr<IDatasmithLevelVariantSetsElement> LVS = FDatasmithSceneFactory::CreateLevelVariantSets(TEXT("LevelVariantSets"));
67 Объявляет — TMap<TSharedPtr<IDatasmithVariantSetElement>, FString> CreatedVariantSetsToOriginalNames;
69 Объявляет — TMap<FString, FDeltaGenVarDataVariantSwitch*> NonPackageVariantsByName;
70 Объявляет — TArray<FDeltaGenVarDataVariantSwitch*> PackageVariants;
74 Объявляет — FDatasmithUniqueNameProvider UniqueNameProvider;
75 Перебор — for (TPair<FName, TArray<TSharedPtr<IDatasmithActorElement>>> Pair : ActorsByOriginalName)
77   Перебор — for (const TSharedPtr<IDatasmithActorElement>& Actor : Pair.Value)
79     Вызывает UniqueNameProvider.AddExistingName(Actor->GetName())
85 Объявляет — TMap<TSharedPtr<IDatasmithActorElement>, TSharedPtr<IDatasmithActorElement>> CreatedSwitchObjectNullActors;
89 Перебор — for (FDeltaGenVarDataVariantSwitch& Var : Vars)
91   Если (Var.Type == EDeltaGenVarDataVariantSwitchType::Package)
93     Вызывает PackageVariants.Add(&Var)
95   Иначе
97     Вызывает NonPackageVariantsByName.Add(Var.Name, &Var)
102 Объявляет — TSharedPtr<IDatasmithActorElement> CameraActor = nullptr;
103 Если (TArray<TSharedPtr<IDatasmithActorElement>>* FoundCameraActors = ActorsByOriginalName.Find(SCENECAMERA_NAME))
105   Если (FoundCameraActors)
107     Перебор — for (TSharedPtr<IDatasmithActorElement>& FoundCameraActor : *FoundCameraActors)
109       Объявляет — const FString CameraCode = TEXT("-1");
110       Если (FoundCameraActor.IsValid() && FoundCameraActor->GetTagsCount() >= 2 && CameraCode.Equals(FoundCameraActor->GetTag(1)))
112         Записывает в CameraActor значение FoundCameraActor
113         Выходит из ближайшего цикла или switch — break;
120 Перебор — for (const TPair<FString, FDeltaGenVarDataVariantSwitch*>& Pair : NonPackageVariantsByName)
122   Объявляет — FString VarName = Pair.Key;
123   Объявляет — FDeltaGenVarDataVariantSwitch* Var = Pair.Value;
125   Выбор ветви — switch (Var->Type)
127     Ветка EDeltaGenVarDataVariantSwitchType::Camera
129       Объявляет — TSharedPtr<IDatasmithVariantSetElement> NewVarSet = FDatasmithSceneFactory::CreateVariantSet(*VarName);
130       Вызывает LVS->AddVariantSet(NewVarSet.ToSharedRef())
131       Вызывает CreatedVariantSetsToOriginalNames.Add(NewVarSet, VarName)
133       Если (CameraActor.IsValid())
135         Перебор — for (const FDeltaGenVarDataCameraVariant& Option : Var->Camera.Variants)
137           Объявляет — TSharedPtr<IDatasmithVariantElement> NewVar = FDatasmithSceneFactory::CreateVariant(*Option.Name);
138           Вызывает NewVarSet->AddVariant(NewVar.ToSharedRef())
140           Объявляет — FVector Location = Option.Location;
141           Объявляет — FRotator Rotation = (Option.Rotation.Quaternion() * FRotator(-90.0f, 0, -90.0f).Quaternion()).Rotator();
142           Объявляет — FVector Scale = FVector(1.0f, 1.0f, 1.0f);
144           Объявляет — TSharedPtr<IDatasmithPropertyCaptureElement> LocationProperty = FDatasmithSceneFactory::CreatePropertyCapture();
145           Вызывает LocationProperty->SetCategory(EDatasmithPropertyCategory::RelativeLocation)
146           Вызывает LocationProperty->SetRecordedData((uint8*)&Location, sizeof(FVector))
148           Объявляет — TSharedPtr<IDatasmithPropertyCaptureElement> RotationProperty = FDatasmithSceneFactory::CreatePropertyCapture();
149           Вызывает RotationProperty->SetCategory(EDatasmithPropertyCategory::RelativeRotation)
150           Вызывает RotationProperty->SetRecordedData((uint8*)&Rotation, sizeof(FRotator))
152           Объявляет — TSharedPtr<IDatasmithPropertyCaptureElement> ScaleProperty = FDatasmithSceneFactory::CreatePropertyCapture();
153           Вызывает ScaleProperty->SetCategory(EDatasmithPropertyCategory::RelativeScale3D)
154           Вызывает ScaleProperty->SetRecordedData((uint8*)&Scale, sizeof(FVector))
156           Объявляет — TSharedPtr<IDatasmithActorBindingElement> Binding = FDatasmithSceneFactory::CreateActorBinding();
157           Вызывает Binding->SetActor(CameraActor)
158           Вызывает Binding->AddPropertyCapture(LocationProperty.ToSharedRef())
159           Вызывает Binding->AddPropertyCapture(RotationProperty.ToSharedRef())
160           Вызывает Binding->AddPropertyCapture(ScaleProperty.ToSharedRef())
162           Вызывает NewVar->AddActorBinding(Binding.ToSharedRef())
165       Иначе
167         Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Warning, "Did not spawn a camera actor, so camera variants were discarded!")
169       Выходит из ближайшего цикла или switch — break;
171     Ветка EDeltaGenVarDataVariantSwitchType::Geometry
173       Объявляет — TSharedPtr<IDatasmithVariantSetElement> NewVarSet = FDatasmithSceneFactory::CreateVariantSet(*VarName);
174       Вызывает LVS->AddVariantSet(NewVarSet.ToSharedRef())
175       Вызывает CreatedVariantSetsToOriginalNames.Add(NewVarSet, VarName)
177       Объявляет — TSet<TSharedPtr<IDatasmithActorElement>> NodeActors;
178       Перебор — for (const FName& NodeName : Var->Geometry.TargetNodes)
180         Объявляет — TArray<TSharedPtr<IDatasmithActorElement>>* FoundActors = ActorsByOriginalName.Find(NodeName);
181         Если (FoundActors)
183           Вызывает NodeActors.Append(*FoundActors)
185         Иначе
187           Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Warning, "Did not find actor '%ls' used by variant '%ls'", *NodeName.ToString(), *VarName)
190       Объявляет — TArray<TSharedPtr<IDatasmithActorElement>> NodeActorsArray = NodeActors.Array();
192       Перебор — for (const FDeltaGenVarDataGeometryVariant& Option : Var->Geometry.Variants)
194         Объявляет — TSharedPtr<IDatasmithVariantElement> NewVar = FDatasmithSceneFactory::CreateVariant(*Option.Name);
195         Вызывает NewVarSet->AddVariant(NewVar.ToSharedRef())
197         Объявляет — TSet<FName> VisibileNodes = TSet<FName>(Option.VisibleMeshes);
199         Перебор — for (const TSharedPtr<IDatasmithActorElement>& NodeActor : NodeActorsArray)
201           Объявляет — TSharedPtr<IDatasmithPropertyCaptureElement> PropertyCapture = FDatasmithSceneFactory::CreatePropertyCapture();
202           Вызывает PropertyCapture->SetCategory(EDatasmithPropertyCategory::Visibility)
204           Объявляет — FName OriginalName = NodeActor->GetTagsCount() > 0? FName(NodeActor->GetTag(0)) : NAME_None;
205           Объявляет — bool bVisible = VisibileNodes.Contains(OriginalName);
206           Вызывает PropertyCapture->SetRecordedData((uint8*)&bVisible, sizeof(bool))
208           Объявляет — TSharedPtr<IDatasmithActorBindingElement> Binding = FDatasmithSceneFactory::CreateActorBinding();
209           Вызывает Binding->SetActor(NodeActor)
210           Вызывает Binding->AddPropertyCapture(PropertyCapture.ToSharedRef())
212           Вызывает NewVar->AddActorBinding(Binding.ToSharedRef())
215       Выходит из ближайшего цикла или switch — break;
217     Ветка EDeltaGenVarDataVariantSwitchType::ObjectSet
219       Объявляет — TSharedPtr<IDatasmithVariantSetElement> NewVarSet = FDatasmithSceneFactory::CreateVariantSet(*VarName);
220       Вызывает LVS->AddVariantSet(NewVarSet.ToSharedRef())
221       Вызывает CreatedVariantSetsToOriginalNames.Add(NewVarSet, VarName)
223       Перебор — for (const FDeltaGenVarDataObjectSetVariant& Option : Var->ObjectSet.Variants)
225         Объявляет — TSharedPtr<IDatasmithVariantElement> NewVar = FDatasmithSceneFactory::CreateVariant(*Option.Name);
226         Вызывает NewVarSet->AddVariant(NewVar.ToSharedRef())
229         Объявляет — TMap<FName, TArray<int32>> ValueIndicesByTargetActor;
230         Цикл — for (int32 Index = 0; Index < Option.Values.Num(); ++Index)
232           Объявляет — TArray<int32>& Indices = ValueIndicesByTargetActor.FindOrAdd(Option.Values[Index].TargetNodeNameSanitized);
233           Вызывает Indices.Add(Index)
237         Перебор — for (TPair<FName, TArray<int32>>& ValuePair : ValueIndicesByTargetActor)
239           Объявляет — FName& TargetActor = ValuePair.Key;
240           Объявляет — TArray<int32>& Indices = ValuePair.Value;
242           Объявляет — TArray<TSharedPtr<IDatasmithActorElement>>* FoundActors = ActorsByOriginalName.Find(TargetActor);
243           Если (!FoundActors || FoundActors->Num() == 0)
245             Переходит к следующей итерации — continue;
247           Объявляет — TSharedPtr<IDatasmithActorElement> TargetActorElement = (*FoundActors)[0];
248           Объявляет — TSharedPtr<IDatasmithActorBindingElement> Binding = FDatasmithSceneFactory::CreateActorBinding();
249           Вызывает Binding->SetActor(TargetActorElement)
250           Вызывает NewVar->AddActorBinding(Binding.ToSharedRef())
253           Перебор — for (int32 ValueIndex : Indices)
255             Объявляет — const FDeltaGenVarDataObjectSetVariantValue& Value = Option.Values[ValueIndex];
257             Объявляет — TSharedPtr<IDatasmithPropertyCaptureElement> Prop = nullptr;
260             Выбор ветви — switch (Value.DataType)
262               Ветка EObjectSetDataType::Translation
264                 Объявляет — TSharedPtr<IDatasmithPropertyCaptureElement> LocationProperty = FDatasmithSceneFactory::CreatePropertyCapture();
265                 Вызывает LocationProperty->SetCategory(EDatasmithPropertyCategory::RelativeLocation)
266                 Вызывает LocationProperty->SetRecordedData((uint8*)Value.Data.GetData(), sizeof(FVector))
267                 Записывает в Prop значение LocationProperty
268                 Выходит из ближайшего цикла или switch — break;
270               Ветка EObjectSetDataType::Rotation
272                 Объявляет — TSharedPtr<IDatasmithPropertyCaptureElement> RotationProperty = FDatasmithSceneFactory::CreatePropertyCapture();
273                 Вызывает RotationProperty->SetCategory(EDatasmithPropertyCategory::RelativeRotation)
274                 Вызывает RotationProperty->SetRecordedData((uint8*)Value.Data.GetData(), sizeof(FRotator))
275                 Записывает в Prop значение RotationProperty
276                 Выходит из ближайшего цикла или switch — break;
278               Ветка EObjectSetDataType::Scaling
280                 Объявляет — TSharedPtr<IDatasmithPropertyCaptureElement> ScaleProperty = FDatasmithSceneFactory::CreatePropertyCapture();
281                 Вызывает ScaleProperty->SetCategory(EDatasmithPropertyCategory::RelativeScale3D)
282                 Вызывает ScaleProperty->SetRecordedData((uint8*)Value.Data.GetData(), sizeof(FVector))
283                 Записывает в Prop значение ScaleProperty
284                 Выходит из ближайшего цикла или switch — break;
286               Ветка EObjectSetDataType::Visibility
288                 Объявляет — TSharedPtr<IDatasmithPropertyCaptureElement> VisibilityProperty = FDatasmithSceneFactory::CreatePropertyCapture();
289                 Вызывает VisibilityProperty->SetCategory(EDatasmithPropertyCategory::Visibility)
290                 Вызывает VisibilityProperty->SetRecordedData((uint8*)Value.Data.GetData(), sizeof(bool))
291                 Записывает в Prop значение VisibilityProperty
292                 Выходит из ближайшего цикла или switch — break;
294               Ветка EObjectSetDataType::Center
295                 Выходит из ближайшего цикла или switch — break;
296               Ветка default
297                 Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Warning, "Unsupported object set data type captured for actor '%ls' used by variant '%ls'", *TargetActor.ToString(), *VarName)
298                 Переходит к следующей итерации — continue;
301             Если (Prop.IsValid())
303               Вызывает Binding->AddPropertyCapture(Prop.ToSharedRef())
308       Выходит из ближайшего цикла или switch — break;
310     Ветка EDeltaGenVarDataVariantSwitchType::SwitchObject
312       Объявляет — FName SwitchObjectName = Var->SwitchObject.TargetSwitchObject;
313       Объявляет — TArray<TSharedPtr<IDatasmithActorElement>>* FoundActors = ActorsByOriginalName.Find(SwitchObjectName);
314       Если (!FoundActors || FoundActors->Num() < 1)
316         Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Warning, "Did not find actor '%ls' used by switch object variant '%ls'", *SwitchObjectName.ToString(), *VarName)
317         Выходит из ближайшего цикла или switch — break;
319       Объявляет — TSharedPtr<IDatasmithActorElement> SwitchObjectElement = (*FoundActors)[0];
321       Объявляет — TSharedPtr<IDatasmithVariantSetElement> NewVarSet = FDatasmithSceneFactory::CreateVariantSet(*VarName);
322       Вызывает LVS->AddVariantSet(NewVarSet.ToSharedRef())
323       Вызывает CreatedVariantSetsToOriginalNames.Add(NewVarSet, VarName)
325       Объявляет — TSharedPtr<IDatasmithActorElement> DisabledActor = nullptr;
327       Перебор — for (const FDeltaGenVarDataSwitchObjectVariant& Option : Var->SwitchObject.Variants)
329         Объявляет — TSharedPtr<IDatasmithVariantElement> NewVar = FDatasmithSceneFactory::CreateVariant(*Option.Name);
330         Вызывает NewVarSet->AddVariant(NewVar.ToSharedRef())
335         Если (Option.Selection >= SwitchObjectElement->GetChildrenCount() && DisabledActor == nullptr)
337           Если (TSharedPtr<IDatasmithActorElement>* FoundDisabledActor = CreatedSwitchObjectNullActors.Find(SwitchObjectElement))
339             Записывает в DisabledActor значение *FoundDisabledActor
341           Иначе
343             Записывает в DisabledActor значение FDatasmithSceneFactory::CreateActor(*UniqueNameProvider.GenerateUniqueName(*(VarName + TEXT("_Disabled"))))
344             Вызывает DisabledActor->AddTag(TEXT("Disabled"))
345             Вызывает CreatedSwitchObjectNullActors.Add(SwitchObjectElement, DisabledActor)
346             Вызывает SwitchObjectElement->AddChild(DisabledActor)
350         Цикл — for (int32 ChildIndex = 0; ChildIndex < SwitchObjectElement->GetChildrenCount(); ++ChildIndex)
352           Объявляет — TSharedPtr<IDatasmithActorElement> ChildActor = SwitchObjectElement->GetChild(ChildIndex);
354           Объявляет — bool bIsVisible = false;
355           Если (ChildIndex == Option.Selection)
357             Записывает в bIsVisible значение true
362           Иначе
362             Если (Option.Selection >= SwitchObjectElement->GetChildrenCount() && ChildActor == DisabledActor)
364               Записывает в bIsVisible значение true
367           Объявляет — TSharedPtr<IDatasmithPropertyCaptureElement> VisibilityProperty = FDatasmithSceneFactory::CreatePropertyCapture();
368           Вызывает VisibilityProperty->SetCategory(EDatasmithPropertyCategory::Visibility)
369           Вызывает VisibilityProperty->SetRecordedData((uint8*)&bIsVisible, sizeof(bool))
371           Объявляет — TSharedPtr<IDatasmithActorBindingElement> Binding = FDatasmithSceneFactory::CreateActorBinding();
372           Вызывает Binding->SetActor(ChildActor)
373           Вызывает Binding->AddPropertyCapture(VisibilityProperty.ToSharedRef())
375           Вызывает NewVar->AddActorBinding(Binding.ToSharedRef())
378       Выходит из ближайшего цикла или switch — break;
380     Ветка default
381       Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Warning, "Unsupported variant type for variant '%ls'", *VarName)
382       Переходит к следующей итерации — continue;
393 Объявляет — TArray<FDeltaGenVarDataVariantSwitch*> PackageVariantsCopy = PackageVariants;
394 Объявляет — int32 NumAtLastReset = -1;
395 Объявляет — int32 PackageVarIndex = PackageVariantsCopy.Num() - 1;
396 Цикл с условием — while (PackageVariantsCopy.Num() > 0)
398   Объявляет — FDeltaGenVarDataVariantSwitch* PackageVarSwitch = PackageVariantsCopy[PackageVarIndex];
400   Объявляет — bool bCanBeParsedNow = true;
403   Объявляет — TArray<TSharedPtr<IDatasmithVariantSetElement>> TargetVarSets;
404   Объявляет — TArray<FDeltaGenVarDataVariantSwitch*> TargetDGVars;
405   Перебор — for (const FString& TargetVarSetName : PackageVarSwitch->Package.TargetVariantSets)
407     Объявляет — TSharedPtr<IDatasmithVariantSetElement> TargetVarSet = nullptr;
408     Перебор — for (const TPair<TSharedPtr<IDatasmithVariantSetElement>, FString>& VarSetPair : CreatedVariantSetsToOriginalNames)
410       Если (TargetVarSetName == VarSetPair.Value)
412         Записывает в TargetVarSet значение VarSetPair.Key
413         Выходит из ближайшего цикла или switch — break;
418     Объявляет — FDeltaGenVarDataVariantSwitch** TargetVarPtr = PackageVariants.FindByPredicate([&TargetVarSetName](const FDeltaGenVarDataVariantSwitch* Var) { return Var->Name == TargetVarSetName; });
424     Если (TargetVarPtr && !TargetVarSet)
426       Записывает в bCanBeParsedNow значение false
427       Выходит из ближайшего цикла или switch — break;
431     Если (!TargetVarPtr)
433       Записывает в TargetVarPtr значение NonPackageVariantsByName.Find(TargetVarSetName)
436     Если (!TargetVarPtr)
438       Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Warning, "Did not find the target DeltaGen variant '%ls' for parsed package variant '%ls'", *TargetVarSetName, *PackageVarSwitch->Name)
442     Если (!TargetVarSet)
444       Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Warning, "Did not find the target variant set '%ls' for parsed package variant '%ls'", *TargetVarSetName, *PackageVarSwitch->Name)
448     Вызывает TargetDGVars.Add(TargetVarPtr? *TargetVarPtr : nullptr)
449     Вызывает TargetVarSets.Add(TargetVarSet)
452   Если (bCanBeParsedNow)
454     Объявляет — TSharedPtr<IDatasmithVariantSetElement> NewVarSet = FDatasmithSceneFactory::CreateVariantSet(*PackageVarSwitch->Name);
455     Вызывает LVS->AddVariantSet(NewVarSet.ToSharedRef())
456     Вызывает CreatedVariantSetsToOriginalNames.Add(NewVarSet, PackageVarSwitch->Name)
458     Перебор — for (const FDeltaGenVarDataPackageVariant& Option : PackageVarSwitch->Package.Variants)
460       Объявляет — TSharedPtr<IDatasmithVariantElement> NewVar = FDatasmithSceneFactory::CreateVariant(*Option.Name);
461       Вызывает NewVarSet->AddVariant(NewVar.ToSharedRef())
463       Объявляет — int32 NumTargetVarSets = PackageVarSwitch->Package.TargetVariantSets.Num();
464       Цикл — for (int32 TargetIndex = 0; TargetIndex < NumTargetVarSets; TargetIndex++)
466         Объявляет — TSharedPtr<IDatasmithVariantSetElement> TargetVarSet = TargetVarSets[TargetIndex];
467         Объявляет — FDeltaGenVarDataVariantSwitch* TargetDGVar = TargetDGVars[TargetIndex];
468         Если (!TargetVarSet.IsValid() || !TargetDGVar || Option.SelectedVariants.Num() != NumTargetVarSets)
471           Переходит к следующей итерации — continue;
475         Объявляет — int32 TargetVariantID = Option.SelectedVariants[TargetIndex];
476         Если (int32* TargetDGVarIndex = TargetDGVar->VariantIDToVariantIndex.Find(TargetVariantID))
478           Объявляет — TSharedPtr<IDatasmithVariantElement> VMVariant = TargetVarSet->GetVariant(*TargetDGVarIndex);
479           Если (!VMVariant.IsValid())
481             Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Warning, "When parsing package variant '%ls', did not find variant with index %d for variant set '%ls'", *PackageVarSwitch->Name, Option.SelectedVariants[TargetIndex], TargetVarSet->GetName())
482             Переходит к следующей итерации — continue;
486           Вызывает FDeltaGenVariantConverterImpl::MergeVariants(VMVariant, NewVar)
491     Вызывает PackageVariantsCopy.RemoveAt(PackageVarIndex)
494   Объявляет — int32 RemainingPackageVariants = PackageVariantsCopy.Num();
496   Операция — PackageVarIndex--
497   Если (PackageVarIndex < 0 && RemainingPackageVariants > 0)
499     Записывает в PackageVarIndex значение RemainingPackageVariants - 1
501     Если (RemainingPackageVariants == NumAtLastReset)
503       Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Warning, "Failed to parse %d package variants due to too complex nested structure:", PackageVariantsCopy.Num())
504       Цикл — for (int32 Ind = 0; Ind < PackageVariantsCopy.Num(); Ind++)
506         Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Warning, "\t%ls", *PackageVariantsCopy[Ind]->Name)
508       Выходит из ближайшего цикла или switch — break;
510     Записывает в NumAtLastReset значение RemainingPackageVariants
515 Если (PosStates.Num() > 0)
517   Объявляет — TSharedPtr<IDatasmithVariantSetElement> NewVarSet = FDatasmithSceneFactory::CreateVariantSet(TEXT("POS Variants"));
518   Вызывает LVS->AddVariantSet(NewVarSet.ToSharedRef())
520   Перебор — for (const FDeltaGenPosDataState& State : PosStates)
523     Перебор — for (const TPair<FString, bool>& StatePair : State.States)
525       Объявляет — FString ActorName = StatePair.Key;
526       Объявляет — bool bOn = StatePair.Value;
528       Объявляет — TArray<TSharedPtr<IDatasmithActorElement>>* FoundActors = ActorsByOriginalName.Find(*ActorName);
529       Если (!FoundActors)
531         Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Error, "Did not find actor '%ls' for POS state '%ls'", *ActorName, *State.Name)
532         Переходит к следующей итерации — continue;
535       Перебор — for (TSharedPtr<IDatasmithActorElement> FoundActor : *FoundActors)
537         Объявляет — TSharedPtr<IDatasmithVariantElement> NewVar = FDatasmithSceneFactory::CreateVariant(*State.Name);
538         Вызывает NewVarSet->AddVariant(NewVar.ToSharedRef())
540         Объявляет — TSharedPtr<IDatasmithPropertyCaptureElement> PropertyCapture = FDatasmithSceneFactory::CreatePropertyCapture();
541         Вызывает PropertyCapture->SetCategory(EDatasmithPropertyCategory::Visibility)
542         Вызывает PropertyCapture->SetRecordedData((uint8*)&bOn, sizeof(bool))
544         Объявляет — TSharedPtr<IDatasmithActorBindingElement> Binding = FDatasmithSceneFactory::CreateActorBinding();
545         Вызывает Binding->SetActor(FoundActor)
546         Вызывает Binding->AddPropertyCapture(PropertyCapture.ToSharedRef())
548         Вызывает NewVar->AddActorBinding(Binding.ToSharedRef())
553     Перебор — for (const TPair<FName, int>& SwitchPair : State.Switches)
555       Объявляет — FString ActorName = SwitchPair.Key.ToString();
556       Объявляет — int Selection = SwitchPair.Value;
558       Объявляет — TArray<TSharedPtr<IDatasmithActorElement>>* FoundActors = ActorsByOriginalName.Find(FName(*ActorName));
559       Если (!FoundActors || FoundActors->Num() < 1)
561         Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Error, "Did not find actor '%ls' for POS state '%ls'", *ActorName, *State.Name)
562         Переходит к следующей итерации — continue;
564       Объявляет — TSharedPtr<IDatasmithActorElement> ActorElement = (*FoundActors)[0];
566       Объявляет — TSharedPtr<IDatasmithVariantElement> NewVar = FDatasmithSceneFactory::CreateVariant(*ActorName);
567       Вызывает NewVarSet->AddVariant(NewVar.ToSharedRef())
569       Цикл — for (int32 ChildIndex = 0; ChildIndex < ActorElement->GetChildrenCount(); ++ChildIndex)
571         Объявляет — bool bIsVisible = (ChildIndex == static_cast<int32>(Selection));
573         Объявляет — TSharedPtr<IDatasmithPropertyCaptureElement> VisibilityProperty = FDatasmithSceneFactory::CreatePropertyCapture();
574         Вызывает VisibilityProperty->SetCategory(EDatasmithPropertyCategory::Visibility)
575         Вызывает VisibilityProperty->SetRecordedData((uint8*)&bIsVisible, sizeof(bool))
577         Объявляет — TSharedPtr<IDatasmithActorBindingElement> Binding = FDatasmithSceneFactory::CreateActorBinding();
578         Вызывает Binding->SetActor(ActorElement->GetChild(ChildIndex))
579         Вызывает Binding->AddPropertyCapture(VisibilityProperty.ToSharedRef())
581         Вызывает NewVar->AddActorBinding(Binding.ToSharedRef())
586     Перебор — for (const TPair<FString, FString>& MaterialPair : State.Materials)
588       Объявляет — FString ActorName = MaterialPair.Key;
589       Объявляет — FString MaterialName = MaterialPair.Value;
591       Объявляет — TArray<TSharedPtr<IDatasmithActorElement>>* FoundActors = ActorsByOriginalName.Find(FName(*ActorName));
592       Если (!FoundActors || FoundActors->Num() < 1)
594         Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Error, "Did not find actor '%ls' for POS state '%ls'", *ActorName, *State.Name)
595         Переходит к следующей итерации — continue;
597       Объявляет — TSharedPtr<IDatasmithActorElement> ActorElement = (*FoundActors)[0];
599       Объявляет — TSharedPtr<IDatasmithVariantElement> NewVar = FDatasmithSceneFactory::CreateVariant(*State.Name);
600       Вызывает NewVarSet->AddVariant(NewVar.ToSharedRef())
602       Объявляет — TSharedPtr<IDatasmithBaseMaterialElement>* DatasmithMaterial = MaterialsByName.Find(FName(*MaterialName));
603       Если (!DatasmithMaterial || !DatasmithMaterial->IsValid())
605         Вызывает UE_LOGF(LogDatasmithDeltaGenImport, Warning, "Failed to find material '%ls' for variant set '%ls'", *MaterialName, NewVarSet->GetName())
606         Переходит к следующей итерации — continue;
609       Объявляет — TSharedPtr<IDatasmithObjectPropertyCaptureElement> PropertyCapture = FDatasmithSceneFactory::CreateObjectPropertyCapture();
610       Вызывает PropertyCapture->SetCategory(EDatasmithPropertyCategory::Material)
611       Вызывает PropertyCapture->SetRecordedObject(*DatasmithMaterial)
613       Объявляет — TSharedPtr<IDatasmithActorBindingElement> Binding = FDatasmithSceneFactory::CreateActorBinding();
614       Вызывает Binding->SetActor(ActorElement)
615       Вызывает Binding->AddPropertyCapture(PropertyCapture.ToSharedRef())
617       Вызывает NewVar->AddActorBinding(Binding.ToSharedRef())
622 Возвращает LVS
```

<a id="sym-193779"></a>

## FDeltaGenVariantConverter::ConvertVariants::__anon484a8bed0102

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenVariantConverter.cpp, строка 419 · function

```
FDeltaGenVariantConverter::ConvertVariants::__anon484a8bed0102(const FDeltaGenVarDataVariantSwitch* Var)
```

Лямбда AST · строки 419–421

```
418 Захват лямбды — [&TargetVarSetName]
420 Возвращает Var->Name == TargetVarSetName
```

<a id="sym-193780"></a>

## FDeltaGenVariantConverter::ConvertVariants

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Private/DatasmithDeltaGenVariantConverter.h, строка 23 · prototype

```
TSharedPtr<IDatasmithLevelVariantSetsElement> FDeltaGenVariantConverter::ConvertVariants(TArray<FDeltaGenVarDataVariantSwitch> & Vars,TArray<FDeltaGenPosDataState> & PosStates,FActorMap & ActorsByOriginalName,FMaterialMap & MaterialsByName)
```

[Разбор связанной реализации](symbols-0194.md#sym-193778)

<a id="sym-193781"></a>

## IDatasmithDeltaGenTranslatorModule::Get

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Public/DatasmithDeltaGenTranslatorModule.h, строка 13 · function

```
IDatasmithDeltaGenTranslatorModule & IDatasmithDeltaGenTranslatorModule::Get()
```

Границы Ctags · строки 13–16

```
15 Возвращает FModuleManager::LoadModuleChecked< IDatasmithDeltaGenTranslatorModule >(DELTAGENTRANSLATOR_MODULE_NAME)
```

<a id="sym-193782"></a>

## IDatasmithDeltaGenTranslatorModule::IsAvailable

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/Public/DatasmithDeltaGenTranslatorModule.h, строка 18 · function

```
bool IDatasmithDeltaGenTranslatorModule::IsAvailable()
```

AST · строки 18–21

```
20 Возвращает FModuleManager::Get().IsModuleLoaded(DELTAGENTRANSLATOR_MODULE_NAME)
```

<a id="sym-193783"></a>

## FBXFileImporterImpl::ConvertPos

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXFileImporter.cpp, строка 52 · function

```
FVector FBXFileImporterImpl::ConvertPos(FbxVector4 Vector)
```

AST · строки 52–60

```
54 Объявляет — FVector Out;
55 Записывает в Out[0] значение Vector[0]
57 Записывает в Out[1] значение -Vector[1]
58 Записывает в Out[2] значение Vector[2]
59 Возвращает Out
```

<a id="sym-193784"></a>

## FBXFileImporterImpl::ConvertDir

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXFileImporter.cpp, строка 62 · function

```
FVector FBXFileImporterImpl::ConvertDir(FbxVector4 Vector)
```

AST · строки 62–69

```
64 Объявляет — FVector Out;
65 Записывает в Out[0] значение Vector[0]
66 Записывает в Out[1] значение -Vector[1]
67 Записывает в Out[2] значение Vector[2]
68 Возвращает Out
```

<a id="sym-193785"></a>

## FBXFileImporterImpl::ConvertScale

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXFileImporter.cpp, строка 71 · function

```
FVector FBXFileImporterImpl::ConvertScale(FbxDouble3 Vector)
```

AST · строки 71–78

```
73 Объявляет — FVector Out;
74 Записывает в Out[0] значение Vector[0]
75 Записывает в Out[1] значение Vector[1]
76 Записывает в Out[2] значение Vector[2]
77 Возвращает Out
```

<a id="sym-193786"></a>

## FBXFileImporterImpl::ConvertScale

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXFileImporter.cpp, строка 81 · function

```
FVector FBXFileImporterImpl::ConvertScale(FbxVector4 Vector)
```

AST · строки 81–88

```
83 Объявляет — FVector Out;
84 Записывает в Out[0] значение Vector[0]
85 Записывает в Out[1] значение Vector[1]
86 Записывает в Out[2] значение Vector[2]
87 Возвращает Out
```

<a id="sym-193787"></a>

## FBXFileImporterImpl::ConvertRotToQuat

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXFileImporter.cpp, строка 90 · function

```
FQuat FBXFileImporterImpl::ConvertRotToQuat(FbxQuaternion Quaternion)
```

AST · строки 90–98

```
92 Объявляет — FQuat UnrealQuat;
93 Записывает в UnrealQuat.X значение Quaternion[0]
94 Записывает в UnrealQuat.Y значение -Quaternion[1]
95 Записывает в UnrealQuat.Z значение Quaternion[2]
96 Записывает в UnrealQuat.W значение -Quaternion[3]
97 Возвращает UnrealQuat
```

<a id="sym-193788"></a>

## FBXFileImporterImpl::GetFbxPropertyStringValue

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXFileImporter.cpp, строка 101 · function

```
FString FBXFileImporterImpl::GetFbxPropertyStringValue(const FbxProperty & Property)
```

AST · строки 101–196

```
103 Объявляет — FString ValueStr( TEXT( "Unsupported type" ) );
105 Объявляет — FbxDataType DataType = Property.GetPropertyDataType();
106 Выбор ветви — switch ( DataType.GetType() )
108   Ветка eFbxBool
110     Объявляет — FbxBool BoolValue = Property.Get<FbxBool>();
111     Записывает в ValueStr значение LexToString( BoolValue )
113     Выходит из ближайшего цикла или switch — break;
114   Ветка eFbxChar
116     Объявляет — FbxChar CharValue = Property.Get<FbxChar>();
117     Записывает в ValueStr значение LexToString( CharValue )
119     Выходит из ближайшего цикла или switch — break;
120   Ветка eFbxUChar
122     Объявляет — FbxUChar UCharValue = Property.Get<FbxUChar>();
123     Записывает в ValueStr значение LexToString( UCharValue )
125     Выходит из ближайшего цикла или switch — break;
126   Ветка eFbxShort
128     Объявляет — FbxShort ShortValue = Property.Get<FbxShort>();
129     Записывает в ValueStr значение LexToString( ShortValue )
131     Выходит из ближайшего цикла или switch — break;
132   Ветка eFbxUShort
134     Объявляет — FbxUShort UShortValue = Property.Get<FbxUShort>();
135     Записывает в ValueStr значение LexToString( UShortValue )
137     Выходит из ближайшего цикла или switch — break;
138   Ветка eFbxInt
140     Объявляет — FbxInt IntValue = Property.Get<FbxInt>();
141     Записывает в ValueStr значение LexToString( IntValue )
143     Выходит из ближайшего цикла или switch — break;
144   Ветка eFbxUInt
146     Объявляет — FbxUInt UIntValue = Property.Get<FbxUInt>();
147     Записывает в ValueStr значение LexToString( UIntValue )
149     Выходит из ближайшего цикла или switch — break;
150   Ветка eFbxEnum
152     Объявляет — FbxEnum EnumValue = Property.Get<FbxEnum>();
153     Записывает в ValueStr значение LexToString( EnumValue )
155     Выходит из ближайшего цикла или switch — break;
156   Ветка eFbxFloat
158     Объявляет — FbxFloat FloatValue = Property.Get<FbxFloat>();
159     Записывает в ValueStr значение LexToString( FloatValue )
161     Выходит из ближайшего цикла или switch — break;
162   Ветка eFbxDouble
164     Объявляет — FbxDouble DoubleValue = Property.Get<FbxDouble>();
165     Записывает в ValueStr значение LexToString( DoubleValue )
167     Выходит из ближайшего цикла или switch — break;
168   Ветка eFbxDouble2
170     Объявляет — FbxDouble2 Vec = Property.Get<FbxDouble2>();
171     Записывает в ValueStr значение FString::Printf( TEXT( "(%f, %f)" ), Vec[ 0 ], Vec[ 1 ] )
173     Выходит из ближайшего цикла или switch — break;
174   Ветка eFbxDouble3
176     Объявляет — FbxDouble3 Vec = Property.Get<FbxDouble3>();
177     Записывает в ValueStr значение FString::Printf( TEXT( "(%f, %f, %f)" ), Vec[ 0 ], Vec[ 1 ], Vec[ 2 ] )
179     Выходит из ближайшего цикла или switch — break;
180   Ветка eFbxDouble4
182     Объявляет — FbxDouble4 Vec = Property.Get<FbxDouble4>();
183     Записывает в ValueStr значение FString::Printf( TEXT( "(%f, %f, %f, %f)" ), Vec[ 0 ], Vec[ 1 ], Vec[ 2 ], Vec[ 3 ] )
185     Выходит из ближайшего цикла или switch — break;
186   Ветка eFbxString
188     Объявляет — FbxString StringValue = Property.Get<FbxString>();
189     Записывает в ValueStr значение UTF8_TO_TCHAR( StringValue.Buffer() )
191     Выходит из ближайшего цикла или switch — break;
192   Ветка default
193     Выходит из ближайшего цикла или switch — break;
195 Возвращает ValueStr
```

<a id="sym-193789"></a>

## FDatasmithFBXFileImporter::FDatasmithFBXFileImporter

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXFileImporter.cpp, строка 199 · function

```
FDatasmithFBXFileImporter::FDatasmithFBXFileImporter(FbxScene * InFbxScene,FDatasmithFBXScene * InScene,const UDatasmithFBXImportOptions * InOptions,const FDatasmithImportBaseOptions * InBaseOptions)
```

AST · строки 199–205

```
200 Инициализирует — : InScene(InFbxScene) , OutScene(InScene) , Options(InOptions) , BaseOptions(InBaseOptions)
204 Пустое тело функции.
```

<a id="sym-193790"></a>

## FDatasmithFBXFileImporter::ImportScene

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXFileImporter.cpp, строка 207 · function

```
void FDatasmithFBXFileImporter::ImportScene()
```

AST с фрагментами · строки 207–288

```
209 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDatasmithFBXFileImporter::ImportScene)
211 Вызывает ConvertCoordinateSystem()
215 Если (BaseOptions->bIncludeMaterial)
217   Объявляет — FbxArray<FbxSurfaceMaterial*> MaterialArray;
218   Вызывает InScene->FillMaterialArray(MaterialArray)
220   Объявляет — TArray<FString> MaterialNames;
221   Цикл — for(int MaterialIndex = 0; MaterialIndex < MaterialArray.Size(); ++MaterialIndex)
223     Объявляет — FbxSurfaceMaterial* Material = MaterialArray[MaterialIndex];
224     Вызывает ImportMaterial(Material)
227   Объявляет — TSet<TSharedPtr<FDatasmithFBXSceneMaterial>> UniqueMaterials;
228   Перебор — for(auto MaterialFbx: ImportedMaterials)
230     Вызывает UniqueMaterials.Add(MaterialFbx.Value)
233   Записывает в OutScene->Materials значение UniqueMaterials.Array()
240 Записывает в OutScene->RootNode значение TSharedPtr<FDatasmithFBXSceneNode>(new FDatasmithFBXSceneNode())
241 Записывает в OutScene->RootNode->Name значение ROOT_NODE_NAME
242 Записывает в OutScene->RootNode->OriginalName значение ROOT_NODE_NAME
243 Записывает в OutScene->RootNode->SplitNodeID значение 0
244 Вызывает OutScene->RootNode->LocalTransform.SetScale3D(FVector(OutScene->ScaleFactor))
245 Записывает в OutScene->RootNode->bShouldKeepThisNode значение true
247 Вызывает ImportedAnimationCurves.Reset()
248 Перебор — for (FDatasmithFBXSceneAnimNode& AnimNode : OutScene->AnimNodes)
250   Перебор — for (FDatasmithFBXSceneAnimBlock& Block : AnimNode.Blocks)
252     Перебор — for (FDatasmithFBXSceneAnimCurve& Curve : Block.Curves)
254       Объявляет — int32 DSID = Curve.DSID;
255       Вызывает ImportedAnimationCurves.FindOrAdd(DSID).Add(&Curve)
261 Вызывает TraverseHierarchyNodeRecursively(InScene->GetRootNode(), OutScene->RootNode)
263 Объявляет — TArray<TFuture<FbxMesh*>> Tasks;
264 Вызывает Tasks.Reserve(ImportedMeshes.Num())
267 Перебор — for (auto& It : ImportedMeshes)
269   Вызывает Tasks.Emplace( Async( EAsyncExecution::LargeThreadPool, [FbxMeshPtr = It.Key, DatasmithFBXSceneMeshPtr = It.Value.Get()]() { DoImportMesh(FbxMeshPtr, DatasmithFBXSceneMeshPtr); return FbxMeshPtr; } ) )
281 Перебор — for (TFuture<FbxMesh*>& Future : Tasks)
286   Вызывает Future.Get()->Destroy()
```

<a id="sym-193791"></a>

## FDatasmithFBXFileImporter::ImportScene::__anon7017d30a0102

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXFileImporter.cpp, строка 273 · function

```
FDatasmithFBXFileImporter::ImportScene::__anon7017d30a0102()
```

Лямбда AST · строки 273–276

```
272 Захват лямбды — [FbxMeshPtr = It.Key, DatasmithFBXSceneMeshPtr = It.Value.Get()]
274 Вызывает DoImportMesh(FbxMeshPtr, DatasmithFBXSceneMeshPtr)
275 Возвращает FbxMeshPtr
```

<a id="sym-193792"></a>

## FDatasmithFBXFileImporter::ConvertCoordinateSystem

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXFileImporter.cpp, строка 290 · function

```
void FDatasmithFBXFileImporter::ConvertCoordinateSystem()
```

AST · строки 290–311

```
293 Записывает в OutScene->ScaleFactor значение InScene->GetGlobalSettings().GetSystemUnit().GetScaleFactor()
299 Объявляет — FbxAxisSystem::ECoordSystem CoordSystem = FbxAxisSystem::eRightHanded;
300 Объявляет — FbxAxisSystem::EUpVector UpVector = FbxAxisSystem::eZAxis;
301 Объявляет — FbxAxisSystem::EFrontVector FrontVector = (FbxAxisSystem::EFrontVector) - FbxAxisSystem::eParityOdd;
303 Объявляет — FbxAxisSystem UnrealImportAxis(UpVector, FrontVector, CoordSystem);
304 Объявляет — FbxAxisSystem SourceSetup = InScene->GetGlobalSettings().GetAxisSystem();
306 Если (SourceSetup != UnrealImportAxis)
308   Вызывает FbxRootNodeUtility::RemoveAllFbxRoots(InScene)
309   Вызывает UnrealImportAxis.ConvertScene(InScene)
```

<a id="sym-193793"></a>

## FDatasmithFBXFileImporter::TraverseHierarchyNodeRecursively

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXFileImporter.cpp, строка 313 · function

```
void FDatasmithFBXFileImporter::TraverseHierarchyNodeRecursively(FbxNode * ParentNode,TSharedPtr<FDatasmithFBXSceneNode> & ParentInfo)
```

AST · строки 313–620

```
315 Объявляет — int32 NodeCount = ParentNode->GetChildCount();
316 Цикл — for (int32 NodeIndex = 0; NodeIndex < NodeCount; NodeIndex++)
322   Объявляет — FbxNode* ChildNode = ParentNode->GetChild(NodeIndex);
323   Объявляет — TSharedPtr<FDatasmithFBXSceneNode> ChildInfo(new FDatasmithFBXSceneNode());
326   Объявляет — FString NodeName = UTF8_TO_TCHAR(ChildNode->GetName());
328   Объявляет — int32 Pos = NodeName.Find(TEXT(NAMECLASH1_KEY));
329   Если (Pos != INDEX_NONE)
331     Записывает в NodeName значение NodeName.Left(Pos)
333   Записывает в ChildInfo->Name значение FDatasmithUtils::SanitizeObjectName(NodeName)
334   Записывает в ChildInfo->OriginalName значение NodeName
336   Если (ChildInfo->Name == TEXT("SceneRoot"))
339     Вызывает ChildInfo->Name.Append(TEXT("_1"))
342   Если (BaseOptions->bIncludeAnimation)
345     Вызывает ExtractAnimations(ChildNode)
347   Записывает в ChildInfo->Visibility значение ChildNode->Visibility.IsValid() ? ChildNode->Visibility.Get() : 1.0f
348   Записывает в ChildInfo->bVisibilityInheritance значение !ChildNode->VisibilityInheritance.IsValid() || ChildNode->VisibilityInheritance.Get()
353   Объявляет — FVector RotOffset = FBXFileImporterImpl::ConvertPos(ChildNode->GetRotationOffset(FbxNode::EPivotSet::eSourcePivot));
354   Объявляет — FVector ScaleOffset = FBXFileImporterImpl::ConvertPos(ChildNode->GetScalingOffset(FbxNode::EPivotSet::eSourcePivot));
355   Объявляет — FVector RotPivot = FBXFileImporterImpl::ConvertPos(ChildNode->GetRotationPivot(FbxNode::EPivotSet::eSourcePivot));
356   Объявляет — FVector ScalePivot = FBXFileImporterImpl::ConvertPos(ChildNode->GetScalingPivot(FbxNode::EPivotSet::eSourcePivot));
358   Объявляет — FbxVector4& LocalTrans = InScene->GetAnimationEvaluator()->GetNodeLocalTranslation(ChildNode);
359   Объявляет — FbxVector4& LocalScale = InScene->GetAnimationEvaluator()->GetNodeLocalScaling(ChildNode);
360   Объявляет — FbxVector4& LocalRot = InScene->GetAnimationEvaluator()->GetNodeLocalRotation(ChildNode);
362   Объявляет — FbxAMatrix Temp;
363   Вызывает Temp.SetIdentity()
364   Вызывает Temp.SetR(LocalRot)
365   Объявляет — FbxQuaternion LocalRotQuat = Temp.GetQ();
367   Объявляет — FVector4 Trans = FBXFileImporterImpl::ConvertPos(LocalTrans);
368   Объявляет — FVector4 Scale = FBXFileImporterImpl::ConvertScale(LocalScale);
369   Объявляет — FQuat Rotation = FBXFileImporterImpl::ConvertRotToQuat(LocalRotQuat);
371   Объявляет — FVector RotEuler = Rotation.Euler();
375   Если (FMath::IsNearlyEqual(abs(RotEuler.Y), (FVector::FReal)90.0f))
377     Обновляет Rotation.W операцией += с 1e-3
378     Вызывает Rotation.Normalize()
383   Если (abs(RotEuler.X) == 180.0f || abs(RotEuler.Y) == 180.0f || abs(RotEuler.Z) == 180.0f)
387     Обновляет Rotation.W операцией += с 1.e-7
388     Вызывает Rotation.Normalize()
391   Вызывает UE_LOGF(LogDatasmithFBXImport, VeryVerbose, "Node: %ls", *ChildInfo->Name)
392   Вызывает UE_LOGF(LogDatasmithFBXImport, VeryVerbose, "\tTranslation: [%f, %f, %f]", Trans.X, Trans.Y, Trans.Z)
393   Вызывает UE_LOGF(LogDatasmithFBXImport, VeryVerbose, "\tScale: [%f, %f, %f]", Scale.X, Scale.Y, Scale.Z)
394   Вызывает UE_LOGF(LogDatasmithFBXImport, VeryVerbose, "\tRotation: [%f, %f, %f, %f]", Rotation.X, Rotation.Y, Rotation.Z, Rotation.W)
395   Вызывает UE_LOGF(LogDatasmithFBXImport, VeryVerbose, "\tRotationPivot: [%f, %f, %f]", RotPivot.X, RotPivot.Y, RotPivot.Z)
396   Вызывает UE_LOGF(LogDatasmithFBXImport, VeryVerbose, "\tScalingPivot: [%f, %f, %f]", ScalePivot.X, ScalePivot.Y, ScalePivot.Z)
397   Вызывает UE_LOGF(LogDatasmithFBXImport, VeryVerbose, "\tRotationOffset: [%f, %f, %f]", RotOffset.X, RotOffset.Y, RotOffset.Z)
398   Вызывает UE_LOGF(LogDatasmithFBXImport, VeryVerbose, "\tScalingOffset: [%f, %f, %f]", ScaleOffset.X, ScaleOffset.Y, ScaleOffset.Z)
400   Записывает в ChildInfo->RotationOffset значение RotOffset
401   Записывает в ChildInfo->ScalingOffset значение ScaleOffset
402   Записывает в ChildInfo->RotationPivot значение RotPivot - ScaleOffset
403   Записывает в ChildInfo->ScalingPivot значение ScalePivot
405   Объявляет — FTransform NewTransform;
406   Вызывает NewTransform.SetTranslation(Trans + RotOffset + ScaleOffset)
407   Вызывает NewTransform.SetScale3D(Scale)
408   Вызывает NewTransform.SetRotation(Rotation)
409   Записывает в ChildInfo->LocalTransform значение NewTransform
410   Если ( !ChildInfo->LocalTransform.IsValid() )
412     Вызывает ChildInfo->LocalTransform.SetIdentity()
415   Объявляет — FbxNodeAttribute* FbxAttr = ChildNode->GetNodeAttribute();
416   Если (FbxAttr != nullptr)
418     Объявляет — FbxNodeAttribute::EType FbxAttrType = FbxAttr->GetAttributeType();
419     Если (FbxAttrType == FbxNodeAttribute::eCamera && BaseOptions->bIncludeCamera)
421       Объявляет — FbxCamera* Camera = static_cast<FbxCamera*>(FbxAttr);
422       Объявляет — TSharedPtr<FDatasmithFBXSceneCamera> SceneCamera = MakeShared<FDatasmithFBXSceneCamera>();
424       Объявляет — double ConversionFactor = InScene->GetGlobalSettings().GetSystemUnit().GetScaleFactor();
427       Записывает в SceneCamera->SensorWidth значение INCH_TO_MM(Camera->FilmWidth.Get())
428       Записывает в SceneCamera->SensorAspectRatio значение Camera->FilmWidth.Get() / Camera->FilmHeight.Get()
431       Записывает в SceneCamera->FocalLength значение Camera->FocalLength.Get()
432       Записывает в SceneCamera->FocusDistance значение Camera->FocusDistance.Get()
436       Записывает в SceneCamera->NearPlane значение Camera->NearPlane.Get() * ConversionFactor
437       Записывает в SceneCamera->FarPlane значение Camera->FarPlane.Get() * ConversionFactor
438       Записывает в SceneCamera->OrthoZoom значение Camera->OrthoZoom.Get() * ConversionFactor
440       Записывает в SceneCamera->Roll значение Camera->FilmRollValue.Get()
442       Если (Camera->ProjectionType.Get() == fbxsdk::FbxCamera::EProjectionType::eOrthogonal)
444         Записывает в SceneCamera->ProjectionType значение EProjectionType::Orghographic
446       Иначе
448         Записывает в SceneCamera->ProjectionType значение EProjectionType::Perspective
451       Записывает в ChildInfo->Camera значение SceneCamera
453     Иначе
453       Если (FbxAttrType == FbxNodeAttribute::eLight && BaseOptions->bIncludeLight)
455         Объявляет — FbxLight* Light = static_cast<FbxLight*>(FbxAttr);
456         Объявляет — TSharedPtr<FDatasmithFBXSceneLight> SceneLight = MakeShared<FDatasmithFBXSceneLight>();
458         Объявляет — FbxDouble3 lightColor = Light->Color.Get();
460         Записывает в SceneLight->Name значение NodeName
461         Записывает в SceneLight->DiffuseColor значение FLinearColor(lightColor[0], lightColor[1], lightColor[2])
462         Записывает в SceneLight->UseIESProfile значение false
466         Записывает в SceneLight->UseTemperature значение false
467         Записывает в SceneLight->Temperature значение 6500.0f
469         Записывает в SceneLight->Intensity значение Light->Intensity.Get()
470         Записывает в SceneLight->Enabled значение Light->CastLight.Get()
471         Записывает в SceneLight->ConeInnerAngle значение Light->InnerAngle.Get()
472         Записывает в SceneLight->ConeOuterAngle значение Light->OuterAngle.Get()
475         Выбор ветви — switch (Light->DecayType.Get())
477           Ветка FbxLight::EDecayType::eNone
478             Записывает в SceneLight->AttenuationType значение EAttenuationType::None
483             Обновляет SceneLight->Intensity операцией /= с 31.830988f
484             Выходит из ближайшего цикла или switch — break;
485           Ветка FbxLight::EDecayType::eLinear
486             Записывает в SceneLight->AttenuationType значение EAttenuationType::Linear
487             Обновляет SceneLight->Intensity операцией /= с 3183.098877f
488             Выходит из ближайшего цикла или switch — break;
489           Ветка FbxLight::EDecayType::eQuadratic
490           Ветка FbxLight::EDecayType::eCubic
491             Записывает в SceneLight->AttenuationType значение EAttenuationType::Realistic
492             Обновляет SceneLight->Intensity операцией /= с 318309.875f
493             Выходит из ближайшего цикла или switch — break;
499         Если (Light->LightType.Get() == FbxLight::EType::eArea)
501           Записывает в SceneLight->Intensity значение 1.0f
505         Выбор ветви — switch (Light->LightType.Get())
507           Ветка FbxLight::EType::ePoint
508             Записывает в SceneLight->LightType значение ELightType::Point
509             Выходит из ближайшего цикла или switch — break;
510           Ветка FbxLight::EType::eDirectional
511             Записывает в SceneLight->LightType значение ELightType::Directional
512             Выходит из ближайшего цикла или switch — break;
513           Ветка FbxLight::EType::eArea
515             Записывает в SceneLight->LightType значение ELightType::Area
519             Выбор ветви — switch (Light->AreaLightShape.Get())
521               Ветка fbxsdk::FbxLight::EAreaLightShape::eRectangle
522                 Записывает в SceneLight->AreaLightShape значение EDatasmithLightShape::Rectangle
523                 Выходит из ближайшего цикла или switch — break;
524               Ветка default
525                 Записывает в SceneLight->AreaLightShape значение EDatasmithLightShape::Sphere
526                 Выходит из ближайшего цикла или switch — break;
528             Выходит из ближайшего цикла или switch — break;
530           Ветка FbxLight::EType::eSpot
531             Записывает в SceneLight->LightType значение ELightType::Spot
532             Выходит из ближайшего цикла или switch — break;
535         Записывает в ChildInfo->Light значение SceneLight
537       Иначе
537         Если (FbxAttrType == FbxNodeAttribute::eMesh && BaseOptions->bIncludeGeometry)
540           Объявляет — FbxMesh* Mesh = static_cast<FbxMesh*>(FbxAttr);
541           Если (!Mesh->IsTriangleMesh())
544             Вызывает UE_LOGF(LogDatasmithFBXImport, Warning, "Triangulating static mesh %ls", *ChildInfo->Name)
545             Объявляет — const bool bReplace = true;
546             Объявляет — FbxNodeAttribute* ConvertedNode = UnFbx::FFbxImporter::GetInstance()->GetGeometryConverter()->Triangulate(Mesh, bReplace);
547             Если (ConvertedNode != nullptr && ConvertedNode->GetAttributeType() == FbxNodeAttribute::eMesh)
549               Записывает в Mesh значение static_cast<FbxMesh*>(ConvertedNode)
551             Иначе
553               Вызывает UE_LOGF(LogDatasmithFBXImport, Error, "Unable to triangulate mesh '%ls'", *ChildInfo->Name)
554               Записывает в Mesh значение nullptr
558           Если (Mesh != nullptr && Mesh->GetPolygonCount() != 0)
561             Объявляет — TSharedPtr<FDatasmithFBXSceneMesh> SceneMesh = ImportMesh(Mesh, ChildNode);
562             Записывает в ChildInfo->Mesh значение SceneMesh
570             Если (BaseOptions->bIncludeMaterial)
572               Объявляет — int32 NumMaterials = ChildNode->GetMaterialCount();
573               Если (!SceneMesh->ImportMaterialsNode.IsValid())
580                 Записывает в SceneMesh->ImportMaterialsNode значение ChildInfo
583               Если (NumMaterials != 0)
586                 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < NumMaterials; MaterialIndex++)
588                   Вызывает ChildInfo->Materials.Add(ImportMaterial(ChildNode->GetMaterial(MaterialIndex)))
591               Иначе
591                 Если (SceneMesh->ImportMaterialsNode.IsValid())
594                   Записывает в ChildInfo->Materials значение SceneMesh->ImportMaterialsNode.Pin()->Materials
602   Объявляет — FbxProperty CurrentProperty = ChildNode->GetFirstProperty();
603   Цикл с условием — while ( CurrentProperty.IsValid() )
605     Если ( CurrentProperty.GetFlag( FbxPropertyFlags::eUserDefined ) )
607       Объявляет — FString MetadataTag = UTF8_TO_TCHAR( CurrentProperty.GetName() );
608       Объявляет — FString MetadataValue = FBXFileImporterImpl::GetFbxPropertyStringValue( CurrentProperty );
610       Вызывает ChildInfo->Metadata.Add( MetadataTag, MetadataValue )
612     Записывает в CurrentProperty значение ChildNode->GetNextProperty( CurrentProperty )
616   Вызывает ParentInfo->Children.Add(ChildInfo)
617   Записывает в ChildInfo->Parent значение ParentInfo
618   Вызывает TraverseHierarchyNodeRecursively(ChildNode, ChildInfo)
```

<a id="sym-193794"></a>

## ProcessCurve

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXFileImporter.cpp, строка 622 · function

```
void ProcessCurve(FbxAnimCurve * InCurve,FDatasmithFBXSceneAnimCurve * OutCurve,EDatasmithFBXSceneAnimationCurveType InType,EDatasmithFBXSceneAnimationCurveComponent InComponent)
```

AST · строки 622–742

```
624 Если (InCurve == nullptr)
626   Вызывает UE_LOGF(LogDatasmithFBXImport, Warning, "InCurve was nullptr!")
627   Завершает вызов без значения
629 Если (OutCurve == nullptr)
631   Вызывает UE_LOGF(LogDatasmithFBXImport, Warning, "OutCurve was nullptr!")
632   Завершает вызов без значения
636 Объявляет — float Correction = 1.0f;
637 Если ((InType == EDatasmithFBXSceneAnimationCurveType::Translation && InComponent == EDatasmithFBXSceneAnimationCurveComponent::Y) || (InType == EDatasmithFBXSceneAnimationCurveType::Rotation && (InComponent == EDatasmithFBXSceneAnimationCurveComponent::Y || InComponent == EDatasmithFBXSceneAnimationCurveComponent::Z)))
640   Записывает в Correction значение -1.0f
643 Объявляет — int KeyCount = InCurve->KeyGetCount();
644 Вызывает OutCurve->Points.Reserve(KeyCount)
647 Цикл — for (int32 KeyIndex = 0; KeyIndex < KeyCount; KeyIndex++)
649   Объявляет — FbxAnimCurveKey Key = InCurve->KeyGet(KeyIndex);
650   Объявляет — float KeyTime = SAFE_FLT((float)Key.GetTime().GetSecondDouble());
652   Вызывает UE_LOGF(LogDatasmithFBXImport, VeryVerbose, "Time: %f, Value: %f", KeyTime, Key.GetValue())
654   Объявляет — float ArriveTangent = 0.0f;
655   Объявляет — float LeaveTangent = 0.0f;
659   Объявляет — float LeftTangent = InCurve->KeyGetLeftDerivative(KeyIndex);
660   Объявляет — float RightTangent = InCurve->KeyGetRightDerivative(KeyIndex);
662   Если (KeyIndex > 0)
664     Записывает в ArriveTangent значение LeftTangent * (Key.GetTime().GetSecondDouble() - InCurve->KeyGetTime(KeyIndex - 1).GetSecondDouble())
668   Если (KeyIndex < KeyCount - 1)
670     Записывает в LeaveTangent значение RightTangent * (InCurve->KeyGetTime(KeyIndex + 1).GetSecondDouble() - Key.GetTime().GetSecondDouble())
676   Если (ArriveTangent > MAX_FLT || ArriveTangent < -MAX_FLT)
678     Обновляет ArriveTangent операцией *= с -1
681   Если (FMath::Abs(ArriveTangent) > SAFE_TANGENT_THRESHOLD)
683     Вызывает UE_LOGF(LogDatasmithFBXImport, Warning, "Key %d of animation track type %d, component %d will have its ArriveTangent clamped to the value %f", KeyIndex, (int32)InType, (int32)InComponent, ArriveTangent > 0 ? SAFE_TANGENT_THRESHOLD : -SAFE_TANGENT_THRESHOLD)
686   Если (FMath::Abs(LeaveTangent) > SAFE_TANGENT_THRESHOLD)
688     Вызывает UE_LOGF(LogDatasmithFBXImport, Warning, "Key %d of animation track type %d, component %d will have its LeaveTangent clamped to the value %f", KeyIndex, (int32)InType, (int32)InComponent, LeaveTangent > 0 ? SAFE_TANGENT_THRESHOLD : -SAFE_TANGENT_THRESHOLD)
691   Объявляет — ERichCurveInterpMode InterpMode;
692   Выбор ветви — switch (Key.GetInterpolation())
694     Ветка FbxAnimCurveDef::eInterpolationConstant
695       Записывает в InterpMode значение ERichCurveInterpMode::RCIM_Constant
696       Выходит из ближайшего цикла или switch — break;
697     Ветка FbxAnimCurveDef::eInterpolationLinear
698       Записывает в InterpMode значение ERichCurveInterpMode::RCIM_Linear
699       Выходит из ближайшего цикла или switch — break;
700     Ветка FbxAnimCurveDef::eInterpolationCubic
701       Записывает в InterpMode значение ERichCurveInterpMode::RCIM_Cubic
702       Выходит из ближайшего цикла или switch — break;
703     Ветка default
704       Записывает в InterpMode значение ERichCurveInterpMode::RCIM_None
705       Выходит из ближайшего цикла или switch — break;
708   Объявляет — ERichCurveTangentMode TangentMode;
709   Выбор ветви — switch (Key.GetTangentMode(true))
711     Ветка FbxAnimCurveDef::eTangentUser
712     Ветка FbxAnimCurveDef::eTangentTCB
713     Ветка FbxAnimCurveDef::eTangentGenericClamp
714     Ветка FbxAnimCurveDef::eTangentGenericClampProgressive
715       Записывает в TangentMode значение ERichCurveTangentMode::RCTM_User
716       Выходит из ближайшего цикла или switch — break;
717     Ветка FbxAnimCurveDef::eTangentAuto
718       Записывает в TangentMode значение ERichCurveTangentMode::RCTM_Auto
719       Выходит из ближайшего цикла или switch — break;
720     Ветка FbxAnimCurveDef::eTangentGenericBreak
721     Ветка default
722       Записывает в TangentMode значение ERichCurveTangentMode::RCTM_Break
723       Выходит из ближайшего цикла или switch — break;
729   Если (!FMath::IsNearlyEqual(ArriveTangent, LeaveTangent))
731     Записывает в TangentMode значение ERichCurveTangentMode::RCTM_Break
734   Объявляет — FDatasmithFBXSceneAnimPoint* NewPoint = new(OutCurve->Points) FDatasmithFBXSceneAnimPoint;
735   Записывает в NewPoint->Time значение KeyTime
736   Записывает в NewPoint->Value значение SAFE_FLT(Key.GetValue() * Correction)
737   Записывает в NewPoint->ArriveTangent значение SAFE_TANGENT(ArriveTangent)
738   Записывает в NewPoint->LeaveTangent значение SAFE_TANGENT(LeaveTangent)
739   Записывает в NewPoint->InterpolationMode значение InterpMode
740   Записывает в NewPoint->TangentMode значение TangentMode
```

<a id="sym-193795"></a>

## FDatasmithFBXFileImporter::FillCurveFromClipsFile

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXFileImporter.cpp, строка 748 · function

```
void FDatasmithFBXFileImporter::FillCurveFromClipsFile(FbxAnimCurve * InCurve,EDatasmithFBXSceneAnimationCurveType InType,EDatasmithFBXSceneAnimationCurveComponent InComponent)
```

AST · строки 748–816

```
750 Если (InCurve == nullptr)
752   Вызывает UE_LOGF(LogDatasmithFBXImport, Warning, "InCurve was nullptr!")
753   Завершает вызов без значения
756 Объявляет — int32 DSID = -1.0f;
757 Объявляет — FDatasmithFBXSceneAnimCurve* Curve = nullptr;
759 Объявляет — bool bParsedTagTime = OutScene->TagTime != FLT_MAX;
760 Объявляет — int KeyCount = InCurve->KeyGetCount();
761 Если (KeyCount < 1)
763   Завершает вызов без значения
768 Объявляет — FbxAnimCurveKey FirstKey = InCurve->KeyGet(0);
769 Объявляет — float FirstKeyTime = SAFE_FLT((float)FirstKey.GetTime().GetSecondDouble());
772 Если (FirstKeyTime > OutScene->TagTime)
774   Вызывает UE_LOGF(LogDatasmithFBXImport, Warning, "Could not find AnimCurve for DSID '%d' parsed at '%f'", DSID, FirstKeyTime)
775   Завершает вызов без значения
778 Записывает в DSID значение FMath::RoundToInt((OutScene->TagTime - FirstKeyTime) * OutScene->BaseTime)
780 Если (TArray<FDatasmithFBXSceneAnimCurve*>* FoundCurves = ImportedAnimationCurves.Find(DSID))
782   Перебор — for (FDatasmithFBXSceneAnimCurve* FoundCurve : *FoundCurves)
784     Если (FoundCurve->Type == InType && FoundCurve->Component == InComponent)
786       Вызывает UE_LOGF(LogDatasmithFBXImport, Verbose, "Matched to curve with DSID %d", DSID)
787       Записывает в Curve значение FoundCurve
788       Выходит из ближайшего цикла или switch — break;
793 Если (Curve == nullptr)
795   Вызывает UE_LOGF(LogDatasmithFBXImport, Warning, "Failed to match AnimCurve of type %u and component %u to the imported data from .clips file", (uint8)InType, (uint8)InComponent)
796   Завершает вызов без значения
801 Объявляет — float RealStartSeconds = Curve->StartTimeSeconds;
802 Объявляет — int32 LastIndexToPrune = 0;
803 Цикл — for (int32 KeyIndex = 0; KeyIndex < KeyCount; KeyIndex++)
805   Объявляет — FbxAnimCurveKey Key = InCurve->KeyGet(KeyIndex);
806   Объявляет — float KeyTime = SAFE_FLT((float)Key.GetTime().GetSecondDouble());
808   Если (KeyTime < RealStartSeconds)
810     Записывает в LastIndexToPrune значение KeyIndex
813 Вызывает InCurve->KeyRemove(0, LastIndexToPrune)
815 Вызывает ProcessCurve(InCurve, Curve, InType, InComponent)
```

<a id="sym-193796"></a>

## FDatasmithFBXFileImporter::CreateNewCurve

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXFileImporter.cpp, строка 818 · function

```
FDatasmithFBXSceneAnimCurve FDatasmithFBXFileImporter::CreateNewCurve(FbxAnimCurve * InCurve,EDatasmithFBXSceneAnimationCurveType InType,EDatasmithFBXSceneAnimationCurveComponent InComponent)
```

AST · строки 818–846

```
820 Объявляет — FDatasmithFBXSceneAnimCurve Curve;
821 Записывает в Curve.Type значение InType
822 Записывает в Curve.Component значение InComponent
824 Объявляет — int KeyCount = InCurve->KeyGetCount();
825 Если (KeyCount == 1)
827   Объявляет — FbxAnimCurveKey FirstKey = InCurve->KeyGet(0);
828   Объявляет — float Val = FirstKey.GetValue();
829   Если (FMath::IsNearlyEqual(Val, 0.0f))
831     Вызывает InCurve->KeyRemove(0)
833     Если (!bDisplayedTwoKeysWarning)
835       Вызывает UE_LOGF(LogDatasmithFBXImport, Warning, "Discarding animation curves for having a single key with value zero, as they are likely artifacts of not having .clips data. You can provide two keys with value zero if you wish to prevent this behaviour.")
836       Записывает в bDisplayedTwoKeysWarning значение true
839     Возвращает Curve
843 Вызывает ProcessCurve(InCurve, &Curve, InType, InComponent)
845 Возвращает Curve
```

<a id="sym-193797"></a>

## FDatasmithFBXFileImporter::AddCurvesForProperty

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXFileImporter.cpp, строка 851 · function

```
void FDatasmithFBXFileImporter::AddCurvesForProperty(FbxProperty InProperty,FbxAnimLayer * InLayer,EDatasmithFBXSceneAnimationCurveType Type,TArray<FDatasmithFBXSceneAnimCurve> & OutCurves)
```

AST · строки 851–890

```
853 Если (InProperty.IsValid())
855   Объявляет — auto PropertyName = StringCast<ANSICHAR>(InProperty.GetNameAsCStr());
857   Объявляет — FbxAnimCurveNode* CurveNode = InProperty.GetCurveNode(InLayer);
859   Если (CurveNode != nullptr)
861     Объявляет — uint32 ChannelsCount = CurveNode->GetChannelsCount();
862     Цикл — for (uint8 Channel = 0; Channel < CurveNode->GetChannelsCount(); Channel++)
864       Объявляет — uint32 CurveCount = CurveNode->GetCurveCount(Channel);
865       Вызывает UE_LOGF(LogDatasmithFBXImport, Verbose, "\tFound %d curves for property %s, channel %d", CurveCount, PropertyName.Get(), Channel)
867       Цикл — for (uint32 CurveIndex = 0; CurveIndex < CurveCount; CurveIndex++)
869         Объявляет — FbxAnimCurve* FbxCurve = CurveNode->GetCurve(Channel, CurveIndex);
870         Если (FbxCurve != nullptr)
877           Если (FMath::IsNearlyEqual(OutScene->TagTime, FLT_MAX))
879             Вызывает OutCurves.Add(CreateNewCurve(FbxCurve, Type, (EDatasmithFBXSceneAnimationCurveComponent)Channel))
881           Иначе
883             Вызывает FillCurveFromClipsFile(FbxCurve, Type, (EDatasmithFBXSceneAnimationCurveComponent)Channel)
```

<a id="sym-193798"></a>

## FDatasmithFBXFileImporter::ExtractAnimations

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXFileImporter.cpp, строка 892 · function

```
void FDatasmithFBXFileImporter::ExtractAnimations(FbxNode * Node)
```

AST · строки 892–972

```
894 Объявляет — FDatasmithFBXSceneAnimNode* Animation = new(OutScene->AnimNodes) FDatasmithFBXSceneAnimNode;
895 Записывает в Animation->Name значение FString(ANSI_TO_TCHAR(Node->GetName()))
897 Объявляет — FDatasmithFBXSceneAnimBlock* AllCurves = new(Animation->Blocks) FDatasmithFBXSceneAnimBlock;
898 Записывает в AllCurves->Name значение Animation->Name + FString(TEXT("Block_0"))
900 Вызывает UE_LOGF(LogDatasmithFBXImport, Verbose, "Extracting animation curves for node %ls", UTF8_TO_TCHAR(Node->GetName()))
904 Объявляет — int32 AnimStackCount = InScene->GetSrcObjectCount<FbxAnimStack>();
905 Цикл — for (int32 AnimStackIndex = 0; AnimStackIndex < AnimStackCount; AnimStackIndex++)
907   Объявляет — FbxAnimStack* CurAnimStack = InScene->GetSrcObject<FbxAnimStack>(AnimStackIndex);
908   Объявляет — int32 AnimLayerCount = CurAnimStack->GetMemberCount();
909   Цикл — for (int32 AnimLayerIndex = 0; AnimLayerIndex < AnimLayerCount; AnimLayerIndex++)
911     Объявляет — FbxAnimLayer* CurAnimLayer = CurAnimStack->GetSrcObject<FbxAnimLayer>(AnimLayerIndex);
913     Вызывает AddCurvesForProperty(Node->LclTranslation, CurAnimLayer, EDatasmithFBXSceneAnimationCurveType::Translation, AllCurves->Curves)
914     Вызывает AddCurvesForProperty(Node->LclRotation, CurAnimLayer, EDatasmithFBXSceneAnimationCurveType::Rotation, AllCurves->Curves)
915     Вызывает AddCurvesForProperty(Node->LclScaling, CurAnimLayer, EDatasmithFBXSceneAnimationCurveType::Scale, AllCurves->Curves)
916     Вызывает AddCurvesForProperty(Node->Visibility, CurAnimLayer, EDatasmithFBXSceneAnimationCurveType::Visible, AllCurves->Curves)
921 Если (AllCurves->Curves.Num() == 0)
923   Вызывает OutScene->AnimNodes.Pop()
924   Завершает вызов без значения
928 Вызывает AllCurves->Curves.Sort()
931 Объявляет — TMap<uint16, TArray<const FDatasmithFBXSceneAnimCurve*>> TypeChannelToCurves;
932 Перебор — for (const FDatasmithFBXSceneAnimCurve& Curve : AllCurves->Curves)
934   Объявляет — auto& CurvesOfTypeAndChannel = TypeChannelToCurves.FindOrAdd((uint16)((uint8)Curve.Type << 8 | (uint8)Curve.Component));
935   Вызывает CurvesOfTypeAndChannel.Add(&Curve)
939 Объявляет — int32 NumNeededBlocks = 0;
940 Перебор — for (auto& Elem : TypeChannelToCurves)
942   Записывает в NumNeededBlocks значение FMath::Max(NumNeededBlocks, Elem.Value.Num())
947 Вызывает UE_LOGF(LogDatasmithFBXImport, Verbose, "Need %d animation blocks to fit %d curves", NumNeededBlocks, AllCurves->Curves.Num())
948 Если (NumNeededBlocks > 1)
952   Цикл — for (int32 NewBlockIndex = 0; NewBlockIndex < NumNeededBlocks; NewBlockIndex++)
954     Объявляет — FDatasmithFBXSceneAnimBlock* NewBlock = new(Animation->Blocks) FDatasmithFBXSceneAnimBlock;
955     Записывает в NewBlock->Name значение Animation->Name + FString(TEXT("Block_")) + FString::FromInt(NewBlockIndex)
957     Перебор — for (auto& Elem : TypeChannelToCurves)
959       Объявляет — auto& Curves = Elem.Value;
961       Если (Curves.Num() > 0)
963         Вызывает NewBlock->Curves.Add(*Curves[0])
965         Вызывает Curves.RemoveAt(0)
970   Вызывает Animation->Blocks.RemoveAt(0)
```

<a id="sym-193799"></a>

## FFbxUVInfo::operator <

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXFileImporter.cpp, строка 981 · function

```
bool FFbxUVInfo::operator <(const FFbxUVInfo & Other) const
```

Результат определяет оператор < для левого операнда Name и правого операнда Other.Name.

AST · строки 981–984

```
983 Возвращает Name < Other.Name
```

<a id="sym-193800"></a>

## FDatasmithFBXFileImporter::FindFbxUVChannels

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXFileImporter.cpp, строка 987 · function

```
void FDatasmithFBXFileImporter::FindFbxUVChannels(FbxMesh * Mesh,TArray<FFbxUVInfo> & FbxUVs)
```

AST · строки 987–1029

```
989 Объявляет — int32 NumLayers = Mesh->GetLayerCount();
990 Цикл — for (int32 LayerIndex = 0; LayerIndex < NumLayers; LayerIndex++)
992   Объявляет — const FbxLayer* Layer = Mesh->GetLayer(LayerIndex);
993   Объявляет — int NumUVLayers = Layer->GetUVSetCount();
994   Если (NumUVLayers)
996     Объявляет — FbxArray<const FbxLayerElementUV*> LayerUVs = Layer->GetUVSets();
997     Объявляет — FbxArray<FbxLayerElement::EType> LayerTypes = Layer->GetUVSetChannels();
999     Цикл — for (int32 LayerUVIndex = 0; LayerUVIndex < NumUVLayers; LayerUVIndex++)
1001       Объявляет — const FbxLayerElementUV* UvLayer = LayerUVs[LayerUVIndex];
1002       Объявляет — FString UvName = UvLayer->GetName();
1003       Объявляет — bool bAlreadyExists = false;
1004       Цикл — for (int32 i = 0; i < FbxUVs.Num(); i++)
1006         Если (FbxUVs[i].Name == UvName)
1008           Записывает в bAlreadyExists значение true
1009           Выходит из ближайшего цикла или switch — break;
1012       Если (!bAlreadyExists)
1014         Объявляет — FFbxUVInfo* UV = new(FbxUVs) FFbxUVInfo;
1015         Записывает в UV->Name значение UvName
1016         Записывает в UV->LayerElementUV значение UvLayer
1017         Записывает в UV->UVReferenceMode значение UvLayer->GetReferenceMode()
1018         Записывает в UV->UVMappingMode значение UvLayer->GetMappingMode()
1025 Если (FbxUVs.Num() > 1)
1027   Вызывает FbxUVs.Sort()
```

<a id="sym-193801"></a>

## FDatasmithFBXFileImporter::ImportMesh

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXFileImporter.cpp, строка 1031 · function

```
TSharedPtr<FDatasmithFBXSceneMesh> FDatasmithFBXFileImporter::ImportMesh(FbxMesh * InMesh,FbxNode * InNode)
```

AST · строки 1031–1060

```
1034 Объявляет — TSharedPtr<FDatasmithFBXSceneMesh>* ImportedMesh = ImportedMeshes.Find(InMesh);
1035 Если (ImportedMesh != nullptr)
1037   Возвращает *ImportedMesh
1041 Объявляет — TSharedPtr<FDatasmithFBXSceneMesh> Mesh(new FDatasmithFBXSceneMesh());
1042 Вызывает ImportedMeshes.Add(InMesh, Mesh)
1044 Записывает в Mesh->Name значение FDatasmithUtils::SanitizeObjectName(UTF8_TO_TCHAR(InMesh->GetName()))
1045 Если (Mesh->Name.IsEmpty())
1048   Записывает в Mesh->Name значение FDatasmithUtils::SanitizeObjectName(UTF8_TO_TCHAR(InNode->GetName()))
1051 Объявляет — int32 Pos = Mesh->Name.Find(TEXT(NAMECLASH1_KEY));
1052 Если (Pos != INDEX_NONE)
1054   Записывает в Mesh->Name значение Mesh->Name.Left(Pos)
1057 Записывает в Mesh->ImportMaterialCount значение InNode->GetMaterialCount()
1059 Возвращает Mesh
```

<a id="sym-193802"></a>

## FDatasmithFBXFileImporter::DoImportMesh

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXFileImporter.cpp, строка 1063 · function

```
void FDatasmithFBXFileImporter::DoImportMesh(FbxMesh * InMesh,FDatasmithFBXSceneMesh * Mesh)
```

AST с фрагментами · строки 1063–1382

```
1066 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDatasmithFBXFileImporter::DoImportMesh)
1068 Объявляет — int32 MaterialCount = FMath::Max(Mesh->ImportMaterialCount, 1);
1070 Объявляет — FbxLayer* BaseLayer = InMesh->GetLayer(0);
1071 Если (BaseLayer == nullptr)
1073   Вызывает UE_LOGF(LogDatasmithFBXImport, Error, "There is no geometry information in mesh '%ls'", *Mesh->Name)
1074   Завершает вызов без значения
1077 Объявляет — int32 PolygonCount = InMesh->GetPolygonCount();
1078 Объявляет — int32 VertexCount = InMesh->GetControlPointsCount();
1079 Если (PolygonCount == 0)
1081   Вызывает UE_LOGF(LogDatasmithFBXImport, Warning, "No Polygon in mesh '%ls'", *Mesh->Name)
1082   Завершает вызов без значения
1086 Объявляет — FbxLayerElementMaterial* LayerElementMaterial = BaseLayer->GetMaterials();
1087 Объявляет — FbxLayerElement::EMappingMode MaterialMappingMode = LayerElementMaterial ? LayerElementMaterial->GetMappingMode() : FbxLayerElement::EMappingMode::eNone;
1090 Объявляет — FbxLayerElementSmoothing* SmoothingInfo = BaseLayer->GetSmoothing();
1091 Объявляет — FbxLayerElement::EReferenceMode SmoothingReferenceMode = SmoothingInfo ? SmoothingInfo->GetReferenceMode() : FbxLayerElement::EReferenceMode::eDirect;
1092 Объявляет — FbxLayerElement::EMappingMode SmoothingMappingMode = SmoothingInfo ? SmoothingInfo->GetMappingMode() : FbxLayerElement::EMappingMode::eNone;
1094 Если (SmoothingMappingMode == FbxLayerElement::EMappingMode::eByPolygon)
1096   Объявляет — FbxGeometryConverter* GeometryConverter = UnFbx::FFbxImporter::GetInstance()->GetGeometryConverter();
1097   Если (ensure(GeometryConverter))
1099     Вызывает GeometryConverter->ComputeEdgeSmoothingFromPolygonSmoothing(InMesh)
1101     Записывает в SmoothingInfo значение BaseLayer->GetSmoothing()
1102     Записывает в SmoothingReferenceMode значение SmoothingInfo ? SmoothingInfo->GetReferenceMode() : FbxLayerElement::EReferenceMode::eDirect
1103     Записывает в SmoothingMappingMode значение SmoothingInfo ? SmoothingInfo->GetMappingMode() : FbxLayerElement::EMappingMode::eNone
1107 Если (SmoothingMappingMode != FbxLayerElement::EMappingMode::eByEdge && SmoothingMappingMode != FbxLayerElement::EMappingMode::eNone)
1109   Вызывает UE_LOGF(LogDatasmithFBXImport, Warning, "Unsupported Smoothing group mapping mode on mesh '%ls'", *Mesh->Name)
1113 Объявляет — FbxLayerElementVertexColor* LayerElementVertexColor = BaseLayer->GetVertexColors();
1114 Объявляет — FbxLayerElement::EReferenceMode VertexColorReferenceMode(FbxLayerElement::eDirect);
1115 Объявляет — FbxLayerElement::EMappingMode VertexColorMappingMode(FbxLayerElement::eByControlPoint);
1116 Если (LayerElementVertexColor)
1118   Записывает в VertexColorReferenceMode значение LayerElementVertexColor->GetReferenceMode()
1119   Записывает в VertexColorMappingMode значение LayerElementVertexColor->GetMappingMode()
1123 Объявляет — FbxLayerElementNormal* LayerElementNormal = BaseLayer->GetNormals();
1124 Объявляет — FbxLayerElementTangent* LayerElementTangent = BaseLayer->GetTangents();
1125 Объявляет — FbxLayerElementBinormal* LayerElementBinormal = BaseLayer->GetBinormals();
1128 Объявляет — bool bHasNTBInformation = LayerElementNormal && LayerElementTangent && LayerElementBinormal;
1130 Объявляет — FbxLayerElement::EReferenceMode NormalReferenceMode(FbxLayerElement::eDirect);
1131 Объявляет — FbxLayerElement::EMappingMode NormalMappingMode(FbxLayerElement::eByControlPoint);
1132 Если (LayerElementNormal)
1134   Записывает в NormalReferenceMode значение LayerElementNormal->GetReferenceMode()
1135   Записывает в NormalMappingMode значение LayerElementNormal->GetMappingMode()
1138 Объявляет — FbxLayerElement::EReferenceMode TangentReferenceMode(FbxLayerElement::eDirect);
1139 Объявляет — FbxLayerElement::EMappingMode TangentMappingMode(FbxLayerElement::eByControlPoint);
1140 Если (LayerElementTangent)
1142   Записывает в TangentReferenceMode значение LayerElementTangent->GetReferenceMode()
1143   Записывает в TangentMappingMode значение LayerElementTangent->GetMappingMode()
1146 Объявляет — FbxLayerElement::EReferenceMode BinormalReferenceMode(FbxLayerElement::eDirect);
1147 Объявляет — FbxLayerElement::EMappingMode BinormalMappingMode(FbxLayerElement::eByControlPoint);
1148 Если (LayerElementBinormal)
1150   Записывает в BinormalReferenceMode значение LayerElementBinormal->GetReferenceMode()
1151   Записывает в BinormalMappingMode значение LayerElementBinormal->GetMappingMode()
1154 Объявляет — bool OddNegativeScale = false;
1156 Объявляет — int32 VertexOffset = 0;
1157 Объявляет — int32 VertexInstanceOffset = 0;
1158 Объявляет — int32 PolygonOffset = 0;
1160 Объявляет — FMeshDescription MeshDescription;
1162 Объявляет — FStaticMeshAttributes StaticMeshAttributes{ MeshDescription };
1163 Вызывает StaticMeshAttributes.Register()
1165 Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = StaticMeshAttributes.GetVertexPositions();
1166 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceNormals = StaticMeshAttributes.GetVertexInstanceNormals();
1167 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceTangents = StaticMeshAttributes.GetVertexInstanceTangents();
1168 Объявляет — TVertexInstanceAttributesRef<float> VertexInstanceBinormalSigns = StaticMeshAttributes.GetVertexInstanceBinormalSigns();
1169 Объявляет — TVertexInstanceAttributesRef<FVector4f> VertexInstanceColors = StaticMeshAttributes.GetVertexInstanceColors();
1170 Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = StaticMeshAttributes.GetVertexInstanceUVs();
1171 Объявляет — TEdgeAttributesRef<bool> EdgeHardnesses = StaticMeshAttributes.GetEdgeHardnesses();
1172 Объявляет — TPolygonGroupAttributesRef<FName> PolygonGroupImportedMaterialSlotNames = StaticMeshAttributes.GetPolygonGroupMaterialSlotNames();
1175 Вызывает MeshDescription.ReserveNewVertices(VertexCount)
1176 Вызывает MeshDescription.ReserveNewVertexInstances(InMesh->GetPolygonVertexCount())
1177 Вызывает MeshDescription.ReserveNewEdges(InMesh->GetMeshEdgeCount())
1178 Вызывает MeshDescription.ReserveNewPolygons(PolygonCount)
1179 Вызывает MeshDescription.ReserveNewPolygonGroups(MaterialCount)
1181 Объявляет — TArray<FFbxUVInfo> FBXUVs;
1182 Вызывает FindFbxUVChannels(InMesh, FBXUVs)
1183 Объявляет — int32 FbxUVCount = FBXUVs.Num();
1186 Объявляет — int32 MeshDescUVCount = FMath::Max(1, FbxUVCount);
1187 Вызывает VertexInstanceUVs.SetNumChannels(MeshDescUVCount)
1190 Цикл — for (int32 VertexIndex = 0; VertexIndex < VertexCount; ++VertexIndex)
1192   Объявляет — FVertexID AddedVertexId = MeshDescription.CreateVertex();
1193   Вызывает check(AddedVertexId.GetValue() == VertexIndex)
1195   Объявляет — FbxVector4 FbxPosition = InMesh->GetControlPoints()[VertexIndex];
1196   Объявляет — const FVector VertexPosition = FBXFileImporterImpl::ConvertPos(FbxPosition);
1197   Записывает в VertexPositions[AddedVertexId] значение (FVector3f)VertexPosition
1200 Объявляет — TArray<int32> ValidFbxUVLayerIndices;
1201 Вызывает ValidFbxUVLayerIndices.Reserve(MeshDescUVCount)
1202 Цикл — for (int32 UVLayerIndex = 0; UVLayerIndex < MeshDescUVCount; UVLayerIndex++)
1204   Если (FBXUVs.IsValidIndex(UVLayerIndex) && FBXUVs[UVLayerIndex].LayerElementUV != nullptr)
1206     Вызывает ValidFbxUVLayerIndices.Add(UVLayerIndex)
1210 Объявляет — TMap<int32, FPolygonGroupID> PolygonGroupMapping;
1211 Объявляет — auto GetOrCreatePolygonGroupId = [&](int32 MaterialIndex) { FPolygonGroupID& PolyGroupId = PolygonGroupMapping.FindOrAdd(MaterialIndex); if (PolyGroupId == INDEX_NONE) { PolyGroupId = MeshDescription.CreatePolygonGroup(); FName ImportedSlotName = DatasmithMeshHelper::DefaultSlotName(MaterialIndex); PolygonGroupImportedMaterialSlotNames[PolyGroupId] = ImportedSlotName; } return PolyGroupId; };
1224 Объявляет — TArray<FVector> CornerPositions;
1225 Объявляет — TArray<FVertexInstanceID> CornerVertexInstanceIDs;
1226 Объявляет — TArray<FVertexID> CornerVertexIDs;
1227 Объявляет — int32 FirstFbxInstanceIndexForPoly = 0;
1228 Объявляет — int32 NextPolyFbxInstanceIndex = 0;
1229 Цикл — for (int32 PolygonIndex = 0; PolygonIndex < PolygonCount; PolygonIndex++)
1232   Объявляет — int32 CornerCount = InMesh->GetPolygonSize(PolygonIndex);
1233   Записывает в FirstFbxInstanceIndexForPoly значение NextPolyFbxInstanceIndex
1234   Обновляет NextPolyFbxInstanceIndex операцией += с CornerCount
1235   Если (! ensure(CornerCount >= 3))
1237     Переходит к следующей итерации — continue;
1240   Вызывает CornerPositions.SetNumUninitialized(CornerCount, EAllowShrinking::No)
1241   Вызывает CornerVertexIDs.SetNumUninitialized(CornerCount, EAllowShrinking::No)
1242   Цикл — for (int32 CornerIndex = 0; CornerIndex < CornerCount; CornerIndex++)
1244     Объявляет — const int32 ControlPointIndex = InMesh->GetPolygonVertex(PolygonIndex, CornerIndex);
1245     Записывает в CornerVertexIDs[CornerIndex] значение FVertexID(ControlPointIndex)
1246     Записывает в CornerPositions[CornerIndex] значение (FVector)VertexPositions[CornerVertexIDs[CornerIndex]]
1257   Вызывает CornerVertexInstanceIDs.SetNumUninitialized(CornerCount, EAllowShrinking::No)
1258   Цикл — for (int32 CornerIndex = 0; CornerIndex < CornerCount; CornerIndex++)
1260     Записывает в CornerVertexInstanceIDs[CornerIndex] значение MeshDescription.CreateVertexInstance(CornerVertexIDs[CornerIndex])
1264   Цикл — for (int32 CornerIndex = 0; CornerIndex < CornerCount; CornerIndex++)
1266     Перебор — for (int32 UVLayerIndex : ValidFbxUVLayerIndices)
1268       Объявляет — int32 UVMapIndex = (FBXUVs[UVLayerIndex].UVMappingMode == FbxLayerElement::eByControlPoint) ? CornerVertexIDs[CornerIndex].GetValue() : FirstFbxInstanceIndexForPoly + CornerIndex;
1269       Объявляет — int32 UVIndex = (FBXUVs[UVLayerIndex].UVReferenceMode == FbxLayerElement::eDirect) ? UVMapIndex : FBXUVs[UVLayerIndex].LayerElementUV->GetIndexArray().GetAt(UVMapIndex);
1270       Объявляет — FbxVector2 UVVector = FBXUVs[UVLayerIndex].LayerElementUV->GetDirectArray().GetAt(UVIndex);
1271       Объявляет — FVector2f FinalUVVector(static_cast<float>(UVVector[0]), 1.f - static_cast<float>(UVVector[1]));
1272       Если (!FinalUVVector.ContainsNaN())
1274         Вызывает VertexInstanceUVs.Set(CornerVertexInstanceIDs[CornerIndex], UVLayerIndex, FinalUVVector)
1280   Если (LayerElementVertexColor)
1282     Цикл — for (int32 CornerIndex = 0; CornerIndex < CornerCount; CornerIndex++)
1285       Объявляет — int32 VertexColorMappingIndex = (VertexColorMappingMode == FbxLayerElement::eByControlPoint) ? CornerVertexIDs[CornerIndex].GetValue() : FirstFbxInstanceIndexForPoly + CornerIndex;
1286       Объявляет — int32 VectorColorIndex = (VertexColorReferenceMode == FbxLayerElement::eDirect) ? VertexColorMappingIndex : LayerElementVertexColor->GetIndexArray().GetAt(VertexColorMappingIndex);
1287       Объявляет — FbxColor VertexColor = LayerElementVertexColor->GetDirectArray().GetAt(VectorColorIndex);
1289       Объявляет — FVector4f RawColor(float(VertexColor.mRed), float(VertexColor.mGreen), float(VertexColor.mBlue), float(VertexColor.mAlpha));
1290       Записывает в VertexInstanceColors[CornerVertexInstanceIDs[CornerIndex]] значение RawColor
1295   Если (LayerElementNormal)
1297     Цикл — for (int32 CornerIndex = 0; CornerIndex < CornerCount; CornerIndex++)
1299       Объявляет — FVertexInstanceID InstanceID = CornerVertexInstanceIDs[CornerIndex];
1300       Объявляет — int32 FbxInstanceIndex = FirstFbxInstanceIndexForPoly + CornerIndex;
1301       Объявляет — int32 VertexIndex = CornerVertexIDs[CornerIndex].GetValue();
1304       Объявляет — int NormalMapIndex = (NormalMappingMode == FbxLayerElement::eByControlPoint) ? VertexIndex : FbxInstanceIndex;
1305       Объявляет — int NormalValueIndex = (NormalReferenceMode == FbxLayerElement::eDirect) ? NormalMapIndex : LayerElementNormal->GetIndexArray().GetAt(NormalMapIndex);
1306       Объявляет — FbxVector4 FbxTangentZ = LayerElementNormal->GetDirectArray().GetAt(NormalValueIndex);
1307       Объявляет — const FVector TangentZ = FBXFileImporterImpl::ConvertDir(FbxTangentZ);
1308       Записывает в VertexInstanceNormals[InstanceID] значение (FVector3f)TangentZ.GetSafeNormal()
1311       Если (bHasNTBInformation)
1313         Объявляет — int TangentMapIndex = (TangentMappingMode == FbxLayerElement::eByControlPoint) ? VertexIndex : FbxInstanceIndex;
1314         Объявляет — int TangentValueIndex = (TangentReferenceMode == FbxLayerElement::eDirect) ? TangentMapIndex : LayerElementTangent->GetIndexArray().GetAt(TangentMapIndex);
1315         Объявляет — FbxVector4 FbxTangentX = LayerElementTangent->GetDirectArray().GetAt(TangentValueIndex);
1316         Объявляет — FVector TangentX = FBXFileImporterImpl::ConvertDir(FbxTangentX);
1317         Записывает в VertexInstanceTangents[InstanceID] значение (FVector3f)TangentX.GetSafeNormal()
1319         Объявляет — int BinormalMapIndex = (BinormalMappingMode == FbxLayerElement::eByControlPoint) ? VertexIndex : FbxInstanceIndex;
1320         Объявляет — int BinormalValueIndex = (BinormalReferenceMode == FbxLayerElement::eDirect) ? BinormalMapIndex : LayerElementBinormal->GetIndexArray().GetAt(BinormalMapIndex);
1321         Объявляет — FbxVector4 FbxTangentY = LayerElementBinormal->GetDirectArray().GetAt(BinormalValueIndex);
1322         Объявляет — FVector TangentY = -FBXFileImporterImpl::ConvertDir(FbxTangentY);
1324         Объявляет — float BinormalSign = ((TangentZ ^ TangentX) | TangentY) < 0 ? -1.0f : 1.0f;
1325         Вызывает check(BinormalSign == GetBasisDeterminantSign(TangentX.GetSafeNormal(), TangentY.GetSafeNormal(), TangentZ.GetSafeNormal()))
1326         Записывает в VertexInstanceBinormalSigns[InstanceID] значение BinormalSign
1332   Объявляет — int32 MaterialIndex = 0;
1333   Если (MaterialCount > 0 && LayerElementMaterial != nullptr)
1335     Выбор ветви — switch (MaterialMappingMode)
1338       Ветка FbxLayerElement::eAllSame
1340         Записывает в MaterialIndex значение LayerElementMaterial->GetIndexArray().GetAt(0)
1341         Выходит из ближайшего цикла или switch — break;
1343       Ветка FbxLayerElement::eByPolygon
1345         Записывает в MaterialIndex значение LayerElementMaterial->GetIndexArray().GetAt(PolygonIndex)
1346         Выходит из ближайшего цикла или switch — break;
1352   Цикл — for (int32 CornerIndex = 0; CornerIndex < CornerCount; ++CornerIndex)
1354     Объявляет — uint32 NextCornerIndex = (CornerIndex + 1) % CornerCount;
1357     Объявляет — FEdgeID EdgeId = MeshDescription.GetVertexPairEdge(CornerVertexIDs[CornerIndex], CornerVertexIDs[NextCornerIndex]);
1358     Если (EdgeId == INDEX_NONE)
1360       Записывает в EdgeId значение MeshDescription.CreateEdge(CornerVertexIDs[CornerIndex], CornerVertexIDs[NextCornerIndex])
1363       Объявляет — int32 FbxEdgeIndex = InMesh->GetMeshEdgeIndexForPolygon(PolygonIndex, CornerIndex);
1366       Объявляет — bool Hardness = true;
1367       Если (SmoothingMappingMode == FbxLayerElement::eByEdge)
1369         Объявляет — int32 lSmoothingIndex = (SmoothingReferenceMode == FbxLayerElement::eDirect) ? FbxEdgeIndex : SmoothingInfo->GetIndexArray().GetAt(FbxEdgeIndex);
1370         Записывает в Hardness значение (SmoothingInfo->GetDirectArray().GetAt(lSmoothingIndex) == 0)
1372       Записывает в EdgeHardnesses[EdgeId] значение Hardness
1377   Объявляет — const FPolygonGroupID PolygonGroupID = GetOrCreatePolygonGroupId(MaterialIndex);
1378   Объявляет — const FPolygonID NewPolygonID = MeshDescription.CreatePolygon(PolygonGroupID, CornerVertexInstanceIDs);
1381 Записывает в Mesh->MeshDescription значение MoveTemp(MeshDescription)
```

<a id="sym-193803"></a>

## FDatasmithFBXFileImporter::DoImportMesh::__anon7017d30a0202

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXFileImporter.cpp, строка 1212 · function

```
FDatasmithFBXFileImporter::DoImportMesh::__anon7017d30a0202(int32 MaterialIndex)
```

Лямбда AST · строки 1212–1221

```
1211 Захват лямбды — [&]
1213 Объявляет — FPolygonGroupID& PolyGroupId = PolygonGroupMapping.FindOrAdd(MaterialIndex);
1214 Если (PolyGroupId == INDEX_NONE)
1216   Записывает в PolyGroupId значение MeshDescription.CreatePolygonGroup()
1217   Объявляет — FName ImportedSlotName = DatasmithMeshHelper::DefaultSlotName(MaterialIndex);
1218   Записывает в PolygonGroupImportedMaterialSlotNames[PolyGroupId] значение ImportedSlotName
1220 Возвращает PolyGroupId
```

<a id="sym-193804"></a>

## FetchFbxProperty

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXFileImporter.cpp, строка 1384 · function

```
void FetchFbxProperty(FbxSurfaceMaterial * InMaterial,const FString & FbxPropertyName,FDatasmithFBXSceneMaterial & InOutMat)
```

AST · строки 1384–1424

```
1386 Объявляет — FbxProperty Prop = InMaterial->FindProperty(TCHAR_TO_UTF8(*FbxPropertyName));
1387 Выбор ветви — switch (Prop.GetPropertyDataType().GetType())
1389   Ветка eFbxFloat
1391     Объявляет — float& Value = InOutMat.ScalarParams.FindOrAdd(FbxPropertyName);
1392     Записывает в Value значение Prop.Get<FbxFloat>()
1393     Выходит из ближайшего цикла или switch — break;
1395   Ветка eFbxDouble
1397     Объявляет — float& Value = InOutMat.ScalarParams.FindOrAdd(FbxPropertyName);
1398     Записывает в Value значение Prop.Get<FbxDouble>()
1399     Выходит из ближайшего цикла или switch — break;
1401   Ветка eFbxDouble3
1403     Объявляет — FVector4& Value = InOutMat.VectorParams.FindOrAdd(FbxPropertyName);
1404     Объявляет — FbxVector4 v = Prop.Get<FbxVector4>();
1405     Записывает в Value.X значение v.mData[0]
1406     Записывает в Value.Y значение v.mData[1]
1407     Записывает в Value.Z значение v.mData[2]
1408     Записывает в Value.W значение 1.0f
1409     Выходит из ближайшего цикла или switch — break;
1411   Ветка eFbxDouble4
1413     Объявляет — FVector4& Value = InOutMat.VectorParams.FindOrAdd(FbxPropertyName);
1414     Объявляет — FbxVector4 v = Prop.Get<FbxVector4>();
1415     Записывает в Value.X значение v.mData[0]
1416     Записывает в Value.Y значение v.mData[1]
1417     Записывает в Value.Z значение v.mData[2]
1418     Записывает в Value.W значение v.mData[3]
1419     Выходит из ближайшего цикла или switch — break;
1421   Ветка default
1422     Завершает вызов без значения
```

<a id="sym-193805"></a>

## FetchFbxTexture

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXFileImporter.cpp, строка 1426 · function

```
void FetchFbxTexture(FbxSurfaceMaterial * InMaterial,const FString & InFbxPropertyName,FDatasmithFBXSceneMaterial & InOutMat,const FString & TextureDir)
```

AST · строки 1426–1469

```
1428 Объявляет — FbxProperty Prop = InMaterial->FindProperty(TCHAR_TO_UTF8(*InFbxPropertyName));
1429 Если (Prop.GetSrcObjectCount<FbxTexture>() > 0)
1431   Объявляет — FbxTexture* FbxTex = FbxCast<FbxTexture>(Prop.GetSrcObject<FbxTexture>(0));
1432   Объявляет — FString Path = UTF8_TO_TCHAR(FbxTex->GetName());
1433   Если (Path.IsEmpty())
1435     Завершает вызов без значения
1438   Записывает в Path значение FPaths::GetCleanFilename(Path)
1439   Записывает в Path значение FPaths::Combine(TextureDir, Path)
1441   Если (!FPaths::FileExists(Path))
1443     Завершает вызов без значения
1446   Объявляет — FString TextureName = InFbxPropertyName;
1447   Вызывает TextureName.RemoveFromEnd(TEXT("Color"))
1448   Вызывает TextureName.RemoveFromEnd(TEXT("Map"))
1449   Записывает в TextureName значение TEXT("Tex") + TextureName
1451   Объявляет — FDatasmithFBXSceneMaterial::FTextureParams& Tex = InOutMat.TextureParams.FindOrAdd(TextureName);
1452   Записывает в Tex.Path значение Path
1454   Объявляет — FbxDouble3 v = FbxTex->Translation.Get();
1455   Записывает в Tex.Translation.X значение v[0]
1456   Записывает в Tex.Translation.Y значение v[1]
1457   Записывает в Tex.Translation.Z значение v[2]
1459   Записывает в v значение FbxTex->Rotation.Get()
1460   Записывает в Tex.Rotation.X значение v[0] * 1.f / 360.f
1461   Записывает в Tex.Rotation.Y значение v[1] * 1.f / 360.f
1462   Записывает в Tex.Rotation.Z значение v[2] * 1.f / 360.f
1464   Записывает в v значение FbxTex->Scaling.Get()
1465   Записывает в Tex.Scale.X значение v[0]
1466   Записывает в Tex.Scale.Y значение v[1]
1467   Записывает в Tex.Scale.Z значение v[2]
```

<a id="sym-193806"></a>

## FDatasmithFBXFileImporter::ImportMaterial

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXFileImporter.cpp, строка 1471 · function

```
TSharedPtr<FDatasmithFBXSceneMaterial> FDatasmithFBXFileImporter::ImportMaterial(FbxSurfaceMaterial * InMaterial)
```

AST · строки 1471–1532

```
1474 Объявляет — TSharedPtr<FDatasmithFBXSceneMaterial>* ImportedMaterial = ImportedMaterials.Find(InMaterial);
1475 Если (ImportedMaterial != nullptr)
1477   Возвращает *ImportedMaterial
1481 Объявляет — TSharedPtr<FDatasmithFBXSceneMaterial> Material(new FDatasmithFBXSceneMaterial());
1482 Вызывает ImportedMaterials.Add(InMaterial, Material)
1483 Записывает в Material->Name значение UTF8_TO_TCHAR(InMaterial->GetName())
1485 Вызывает FetchFbxProperty(InMaterial, TEXT("EmissiveColor"), *Material)
1486 Вызывает FetchFbxProperty(InMaterial, TEXT("EmissiveFactor"), *Material)
1487 Вызывает FetchFbxProperty(InMaterial, TEXT("AmbientColor"), *Material)
1488 Вызывает FetchFbxProperty(InMaterial, TEXT("AmbientFactor"), *Material)
1489 Вызывает FetchFbxProperty(InMaterial, TEXT("DiffuseColor"), *Material)
1490 Вызывает FetchFbxProperty(InMaterial, TEXT("DiffuseFactor"), *Material)
1491 Вызывает FetchFbxProperty(InMaterial, TEXT("BumpFactor"), *Material)
1492 Вызывает FetchFbxProperty(InMaterial, TEXT("TransparentColor"), *Material)
1493 Вызывает FetchFbxProperty(InMaterial, TEXT("TransparencyFactor"), *Material)
1494 Вызывает FetchFbxProperty(InMaterial, TEXT("DisplacementColor"), *Material)
1495 Вызывает FetchFbxProperty(InMaterial, TEXT("DisplacementFactor"), *Material)
1496 Вызывает FetchFbxProperty(InMaterial, TEXT("VectorDisplacementColor"), *Material)
1497 Вызывает FetchFbxProperty(InMaterial, TEXT("VectorDisplacementFactor"), *Material)
1498 Вызывает FetchFbxProperty(InMaterial, TEXT("SpecularColor"), *Material)
1499 Вызывает FetchFbxProperty(InMaterial, TEXT("SpecularFactor"), *Material)
1500 Вызывает FetchFbxProperty(InMaterial, TEXT("ReflectionColor"), *Material)
1501 Вызывает FetchFbxProperty(InMaterial, TEXT("ReflectionFactor"), *Material)
1502 Вызывает FetchFbxProperty(InMaterial, TEXT("Shininess"), *Material)
1503 Вызывает FetchFbxProperty(InMaterial, TEXT("ShininessExponent"), *Material)
1504 Вызывает FetchFbxProperty(InMaterial, TEXT("Opacity"), *Material)
1505 Вызывает FetchFbxProperty(InMaterial, TEXT("Reflectivity"), *Material)
1507 Перебор — for (const FDirectoryPath& Path : Options->TextureDirs)
1509   Объявляет — const FString& PathStr = Path.Path;
1510   Если (!PathStr.IsEmpty() && FPaths::DirectoryExists(PathStr))
1514     Вызывает FetchFbxTexture(InMaterial, TEXT("Bump"), *Material, PathStr)
1515     Вызывает FetchFbxTexture(InMaterial, TEXT("NormalMap"), *Material, PathStr)
1516     Вызывает FetchFbxTexture(InMaterial, TEXT("DiffuseColor"), *Material, PathStr)
1517     Вызывает FetchFbxTexture(InMaterial, TEXT("SpecularColor"), *Material, PathStr)
1518     Вызывает FetchFbxTexture(InMaterial, TEXT("ReflectionColor"), *Material, PathStr)
1519     Вызывает FetchFbxTexture(InMaterial, TEXT("TransparentColor"), *Material, PathStr)
1520     Вызывает FetchFbxTexture(InMaterial, TEXT("EmissiveColor"), *Material, PathStr)
1521     Вызывает FetchFbxTexture(InMaterial, TEXT("Shininess"), *Material, PathStr)
1526 Если (float* Emissive = Material->ScalarParams.Find(TEXT("EmissiveFactor")))
1528   Записывает в Material->ScalarParams[TEXT("EmissiveFactor")] значение FMath::Min(*Emissive, 10.0f)
1531 Возвращает Material
```

<a id="sym-193807"></a>

## FDatasmithFBXFileImporter::IsOddNegativeScale

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXFileImporter.cpp, строка 1536 · function

```
bool FDatasmithFBXFileImporter::IsOddNegativeScale(FbxAMatrix & TotalMatrix)
```

AST · строки 1536–1546

```
1538 Объявляет — FbxVector4 Scale = TotalMatrix.GetS();
1539 Объявляет — int32 NegativeNum = 0;
1541 Если (Scale[0] < 0)
1541   Операция — NegativeNum++
1542 Если (Scale[1] < 0)
1542   Операция — NegativeNum++
1543 Если (Scale[2] < 0)
1543   Операция — NegativeNum++
1545 Возвращает NegativeNum == 1 || NegativeNum == 3
```

<a id="sym-193808"></a>

## DEFINE_LOG_CATEGORY

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXImporter.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogDatasmithFBXImport)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-193809"></a>

## DatasmithFBXImporterImpl::BuildActorMapRecursive

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXImporter.cpp, строка 13 · function

```
void DatasmithFBXImporterImpl::BuildActorMapRecursive(TSharedPtr<IDatasmithActorElement> ActorElement,FActorMap & ActorMap)
```

AST · строки 13–27

```
15 Если (!ActorElement.IsValid())
17   Завершает вызов без значения
20 Объявляет — FName OriginalName = ActorElement->GetTag(0);
21 Вызывает ActorMap.FindOrAdd(OriginalName).Add(ActorElement)
23 Цикл — for (int32 ChildIndex = 0; ChildIndex < ActorElement->GetChildrenCount(); ++ChildIndex)
25   Вызывает BuildActorMapRecursive(ActorElement->GetChild(ChildIndex), ActorMap)
```

<a id="sym-193810"></a>

## FDatasmithFBXImporter::FDatasmithFBXImporter

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXImporter.cpp, строка 30 · function

```
FDatasmithFBXImporter::FDatasmithFBXImporter()
```

AST · строки 30–33

```
32 Записывает в IntermediateScene значение MakeUnique<FDatasmithFBXScene>()
```

<a id="sym-193811"></a>

## FDatasmithFBXImporter::~FDatasmithFBXImporter

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXImporter.cpp, строка 35 · function

```
FDatasmithFBXImporter::~FDatasmithFBXImporter()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-193812"></a>

## FDatasmithFBXImporter::GetGeometriesForMeshElementAndRelease

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXImporter.cpp, строка 39 · function

```
void FDatasmithFBXImporter::GetGeometriesForMeshElementAndRelease(const TSharedRef<IDatasmithMeshElement> MeshElement,TArray<FMeshDescription> & OutMeshDescriptions)
```

AST · строки 39–50

```
41 Объявляет — TSharedPtr<FDatasmithFBXSceneMesh>* FoundMesh = MeshNameToFBXMesh.Find(MeshElement->GetName());
42 Если (FoundMesh && (*FoundMesh).IsValid())
44   Вызывает OutMeshDescriptions.Add(MoveTemp((*FoundMesh)->MeshDescription))
46 Иначе
48   Вызывает UE_LOGF(LogDatasmithFBXImport, Error, "Failed to return FMeshDescription object for requested mesh element '%ls'", MeshElement->GetName())
```

<a id="sym-193813"></a>

## FDatasmithFBXImporter::BuildAssetMaps

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXImporter.cpp, строка 52 · function

```
void FDatasmithFBXImporter::BuildAssetMaps(TSharedRef<IDatasmithScene> Scene,FActorMap & ActorsByOriginalName,FMaterialMap & MaterialsByName)
```

AST · строки 52–68

```
54 Вызывает ActorsByOriginalName.Reset()
55 Цикл — for (int32 RootActorIndex = 0; RootActorIndex < Scene->GetActorsCount(); ++RootActorIndex)
57   Вызывает DatasmithFBXImporterImpl::BuildActorMapRecursive(Scene->GetActor(RootActorIndex), ActorsByOriginalName)
60 Вызывает MaterialsByName.Reset()
61 Перебор — for (const auto& MatEntry : ImportedMaterials)
63   Объявляет — const TSharedPtr<FDatasmithFBXSceneMaterial>& FBXMaterial = MatEntry.Key;
64   Объявляет — TSharedPtr<IDatasmithBaseMaterialElement> DatasmithMaterial = MatEntry.Value;
66   Вызывает MaterialsByName.Add(FName(*FBXMaterial->Name), DatasmithMaterial)
```

<a id="sym-193814"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXImporterLog.h, строка 6 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDatasmithFBXImport,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-193815"></a>

## FDatasmithFBXSceneMaterial::FDatasmithFBXSceneMaterial

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXScene.cpp, строка 13 · function

```
FDatasmithFBXSceneMaterial::FDatasmithFBXSceneMaterial()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-193816"></a>

## FDatasmithFBXSceneMesh::FDatasmithFBXSceneMesh

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXScene.cpp, строка 17 · function

```
FDatasmithFBXSceneMesh::FDatasmithFBXSceneMesh()
```

AST · строки 17–21

```
18 Инициализирует — : ImportMaterialCount(0) , bFlippedFaces(false)
20 Пустое тело функции.
```

<a id="sym-193817"></a>

## FDatasmithFBXSceneMesh::~FDatasmithFBXSceneMesh

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXScene.cpp, строка 23 · function

```
FDatasmithFBXSceneMesh::~FDatasmithFBXSceneMesh()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-193818"></a>

## FDatasmithFBXSceneMesh::GetHash

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXScene.cpp, строка 27 · function

```
const FMD5Hash & FDatasmithFBXSceneMesh::GetHash()
```

Границы Ctags · строки 27–36

```
29 Если (!Hash.IsValid())
31   Объявляет — FMD5 Md5;
32   Вызывает DatasmithMeshHelper::HashMeshDescription(MeshDescription, Md5)
33   Вызывает Hash.Set(Md5)
35 Возвращает Hash
```

<a id="sym-193819"></a>

## FDatasmithFBXSceneMesh::HasNormals

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXScene.cpp, строка 38 · function

```
bool FDatasmithFBXSceneMesh::HasNormals() const
```

AST · строки 38–42

```
40 Объявляет — TVertexInstanceAttributesConstRef<FVector3f> Normals = FStaticMeshConstAttributes(MeshDescription).GetVertexInstanceNormals();
41 Возвращает Normals.IsValid() && Normals.GetNumElements() > 0 && Normals[MeshDescription.VertexInstances().GetFirstValidID()].SizeSquared() > 0
```

<a id="sym-193820"></a>

## FDatasmithFBXSceneMesh::HasTangents

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXScene.cpp, строка 44 · function

```
bool FDatasmithFBXSceneMesh::HasTangents() const
```

AST · строки 44–48

```
46 Объявляет — TVertexInstanceAttributesConstRef<FVector3f> Tangents = FStaticMeshConstAttributes(MeshDescription).GetVertexInstanceTangents();
47 Возвращает Tangents.IsValid() && Tangents.GetNumElements() > 0 && Tangents[MeshDescription.VertexInstances().GetFirstValidID()].SizeSquared() > 0
```

<a id="sym-193821"></a>

## FDatasmithFBXSceneCamera::FDatasmithFBXSceneCamera

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXScene.cpp, строка 50 · function

```
FDatasmithFBXSceneCamera::FDatasmithFBXSceneCamera()
```

AST · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-193822"></a>

## FDatasmithFBXSceneCamera::~FDatasmithFBXSceneCamera

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXScene.cpp, строка 54 · function

```
FDatasmithFBXSceneCamera::~FDatasmithFBXSceneCamera()
```

AST · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-193823"></a>

## FDatasmithFBXSceneNode::FDatasmithFBXSceneNode

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXScene.cpp, строка 58 · function

```
FDatasmithFBXSceneNode::FDatasmithFBXSceneNode()
```

AST · строки 58–72

```
59 Инициализирует — : Name(FString()) , SplitNodeID(NodeCounter++) , Visibility(1.0f) , bVisibilityInheritance(false) , OriginalName(FString()) , LocalTransform(FTransform::Identity) , RotationPivot(0.0f, 0.0f, 0.0f) , ScalingPivot(0.0f, 0.0f, 0.0f) , RotationOffset(0.0f, 0.0f, 0.0f) , ScalingOffset(0.0f, 0.0f, 0.0f) , bShouldKeepThisNode(false) , NodeType(ENodeType::Node)
71 Пустое тело функции.
```

<a id="sym-193824"></a>

## FDatasmithFBXSceneNode::~FDatasmithFBXSceneNode

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXScene.cpp, строка 74 · function

```
FDatasmithFBXSceneNode::~FDatasmithFBXSceneNode()
```

AST · строки 74–76

```
75 Пустое тело функции.
```

<a id="sym-193825"></a>

## FDatasmithFBXSceneNode::GetTransformRelativeToParent

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXScene.cpp, строка 78 · function

```
FTransform FDatasmithFBXSceneNode::GetTransformRelativeToParent(TSharedPtr<FDatasmithFBXSceneNode> & InParent) const
```

AST · строки 78–93

```
80 Если (InParent.Get() == this)
82   Возвращает FTransform()
85 Объявляет — FTransform Transform = LocalTransform;
86 Цикл — for (TSharedPtr<FDatasmithFBXSceneNode> Node = Parent.Pin(); Node.IsValid() && Node != InParent; Node = Node->Parent.Pin())
88   Объявляет — FTransform B;
89   Вызывает FTransform::Multiply(&B, &Transform, &Node->LocalTransform)
90   Записывает в Transform значение B
92 Возвращает Transform
```

<a id="sym-193826"></a>

## FDatasmithFBXSceneNode::GetWorldTransform

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXScene.cpp, строка 95 · function

```
FTransform FDatasmithFBXSceneNode::GetWorldTransform() const
```

AST · строки 95–105

```
97 Объявляет — FTransform Transform = LocalTransform;
98 Цикл — for (TSharedPtr<FDatasmithFBXSceneNode> Node = Parent.Pin(); Node.IsValid(); Node = Node->Parent.Pin())
100   Объявляет — FTransform B;
101   Вызывает FTransform::Multiply(&B, &Transform, &Node->LocalTransform)
102   Записывает в Transform значение B
104 Возвращает Transform
```

<a id="sym-193827"></a>

## FDatasmithFBXSceneNode::RemoveNode

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXScene.cpp, строка 107 · function

```
void FDatasmithFBXSceneNode::RemoveNode()
```

AST · строки 107–128

```
109 Вызывает check(Children.Num() == 0)
114 Объявляет — TSharedPtr<FDatasmithFBXSceneNode> ParentNode = Parent.Pin();
115 Вызывает check(ParentNode.IsValid())
117 Цикл — for (int32 ChildIndex = 0; ChildIndex < ParentNode->Children.Num(); ChildIndex++)
119   Если (ParentNode->Children[ChildIndex].Get() == this)
121     Вызывает ParentNode->Children.RemoveAt(ChildIndex)
122     Завершает вызов без значения
127 Вызывает UE_LOGF(LogDatasmithFBXImport, Fatal, "Unexpected behavior")
```

<a id="sym-193828"></a>

## FDatasmithFBXSceneNode::GetChildrenCountRecursive

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXScene.cpp, строка 130 · function

```
int32 FDatasmithFBXSceneNode::GetChildrenCountRecursive() const
```

AST · строки 130–138

```
132 Объявляет — int32 Result = Children.Num();
133 Перебор — for (const TSharedPtr<FDatasmithFBXSceneNode>& Child : Children)
135   Обновляет Result операцией += с Child->GetChildrenCountRecursive()
137 Возвращает Result
```

<a id="sym-193829"></a>

## FDatasmithFBXSceneNode::KeepNode

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXScene.cpp, строка 140 · function

```
void FDatasmithFBXSceneNode::KeepNode()
```

Выполняет присваивание bShouldKeepThisNode из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 140–143

```
142 Записывает в bShouldKeepThisNode значение true
```

<a id="sym-193830"></a>

## FDatasmithFBXSceneNode::MarkSwitchNode

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXScene.cpp, строка 145 · function

```
void FDatasmithFBXSceneNode::MarkSwitchNode()
```

AST · строки 145–158

```
147 Обновляет NodeType операцией |= с ENodeType::Switch
148 Записывает в bShouldKeepThisNode значение true
154 Цикл — for (int32 NodeIndex = 0; NodeIndex < Children.Num(); NodeIndex++)
156   Записывает в Children[NodeIndex]->bShouldKeepThisNode значение true
```

<a id="sym-193831"></a>

## FDatasmithFBXSceneNode::MarkToggleNode

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXScene.cpp, строка 160 · function

```
void FDatasmithFBXSceneNode::MarkToggleNode()
```

AST · строки 160–164

```
162 Обновляет NodeType операцией |= с ENodeType::Toggle
163 Записывает в bShouldKeepThisNode значение true
```

<a id="sym-193832"></a>

## FDatasmithFBXSceneNode::ResetNodeType

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXScene.cpp, строка 166 · function

```
void FDatasmithFBXSceneNode::ResetNodeType()
```

AST · строки 166–173

```
168 Если (NodeType != ENodeType::Node)
170   Вызывает check(Children.Num() == 0)
171   Записывает в NodeType значение ENodeType::Node
```

<a id="sym-193833"></a>

## FDatasmithFBXSceneNode::GetHash

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXScene.cpp, строка 175 · function

```
const FMD5Hash & FDatasmithFBXSceneNode::GetHash()
```

Границы Ctags · строки 175–221

```
177 Если (!Hash.IsValid())
179   Объявляет — FMD5 Md5;
181   Если (bShouldKeepThisNode)
184     Вызывает FDatasmithFBXHashUtils::UpdateHash(Md5, OriginalName)
187   Если (Mesh.IsValid())
190     Объявляет — const FMD5Hash& MeshHash = Mesh->GetHash();
191     Вызывает FDatasmithFBXHashUtils::UpdateHash(Md5, MeshHash)
194     Вызывает FDatasmithFBXHashUtils::UpdateHash(Md5, Materials.Num())
195     Цикл — for (int32 MaterialIndex = 0; MaterialIndex < Materials.Num(); MaterialIndex++)
197       Вызывает FDatasmithFBXHashUtils::UpdateHash(Md5, Materials[MaterialIndex]->Name)
202   Вызывает FDatasmithFBXHashUtils::UpdateHash(Md5, Children.Num())
204   Объявляет — TArray< TSharedPtr<FDatasmithFBXSceneNode> > SortedChildren = Children;
205   Вызывает SortedChildren.StableSort([](const TSharedPtr<FDatasmithFBXSceneNode>& A, const TSharedPtr<FDatasmithFBXSceneNode>& B) { return A->GetHash() < B->GetHash(); })
209   Цикл — for (int32 ChildIndex = 0; ChildIndex < SortedChildren.Num(); ChildIndex++)
211     Объявляет — TSharedPtr<FDatasmithFBXSceneNode>& Node = SortedChildren[ChildIndex];
213     Вызывает FDatasmithFBXHashUtils::UpdateHash(Md5, Node->GetHash())
215     Вызывает FDatasmithFBXHashUtils::UpdateHash(Md5, Node->LocalTransform)
218   Вызывает Hash.Set(Md5)
220 Возвращает Hash
```

<a id="sym-193834"></a>

## FDatasmithFBXSceneNode::GetHash::__anon0e6f74260102

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXScene.cpp, строка 206 · function

```
FDatasmithFBXSceneNode::GetHash::__anon0e6f74260102(const TSharedPtr<FDatasmithFBXSceneNode>& A, const TSharedPtr<FDatasmithFBXSceneNode>& B)
```

Лямбда AST · строки 206–208

```
205 Захват лямбды — []
207 Возвращает A->GetHash() < B->GetHash()
```

<a id="sym-193835"></a>

## FDatasmithFBXScene::FDatasmithFBXScene

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXScene.cpp, строка 223 · function

```
FDatasmithFBXScene::FDatasmithFBXScene()
```

AST · строки 223–227

```
224 Инициализирует — : TagTime(FLT_MAX) , ScaleFactor(1.0f)
226 Пустое тело функции.
```

<a id="sym-193836"></a>

## FDatasmithFBXScene::~FDatasmithFBXScene

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXScene.cpp, строка 229 · function

```
FDatasmithFBXScene::~FDatasmithFBXScene()
```

AST · строки 229–231

```
230 Пустое тело функции.
```

<a id="sym-193837"></a>

## FDatasmithFBXScene::GetAllNodes

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXScene.cpp, строка 233 · function

```
TArray<TSharedPtr<FDatasmithFBXSceneNode>> FDatasmithFBXScene::GetAllNodes()
```

AST · строки 233–241

```
235 Объявляет — TArray<TSharedPtr<FDatasmithFBXSceneNode>> Result;
236 Вызывает FDatasmithFBXSceneNode::Traverse(RootNode, [&Result](TSharedPtr<FDatasmithFBXSceneNode> Node) { Result.Add(Node); })
240 Возвращает Result
```

<a id="sym-193838"></a>

## FDatasmithFBXScene::GetAllNodes::__anon0e6f74260202

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXScene.cpp, строка 237 · function

```
FDatasmithFBXScene::GetAllNodes::__anon0e6f74260202(TSharedPtr<FDatasmithFBXSceneNode> Node)
```

Лямбда AST · строки 237–239

```
236 Захват лямбды — [&Result]
238 Вызывает Result.Add(Node)
```

<a id="sym-193839"></a>

## FDatasmithFBXScene::GetStats

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXScene.cpp, строка 243 · function

```
FDatasmithFBXScene::FStats FDatasmithFBXScene::GetStats()
```

AST · строки 243–260

```
245 Объявляет — FStats Stats;
247 Объявляет — MeshUseCountType CollectedMeshes;
248 Объявляет — MaterialUseCountType CollectedMaterials;
249 Вызывает RecursiveCollectAllObjects(&CollectedMeshes, &CollectedMaterials, &Stats.NodeCount, RootNode)
252 Перебор — for (auto& MeshInfo : CollectedMeshes)
254   Обновляет Stats.MeshCount операцией += с MeshInfo.Value
257 Записывает в Stats.GeometryCount значение CollectedMeshes.Num()
258 Записывает в Stats.MaterialCount значение CollectedMaterials.Num()
259 Возвращает Stats
```

<a id="sym-193840"></a>

## FDatasmithFBXScene::RecursiveCollectAllObjects

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXScene.cpp, строка 262 · function

```
void FDatasmithFBXScene::RecursiveCollectAllObjects(MeshUseCountType * Meshes,MaterialUseCountType * InMaterials,int32 * NodeCount,const TSharedPtr<FDatasmithFBXSceneNode> & InNode) const
```

AST · строки 262–304

```
264 Вызывает FDatasmithFBXSceneNode::Traverse(InNode, [&](TSharedPtr<FDatasmithFBXSceneNode> Node) { if (NodeCount != nullptr) { // Count nodes (*NodeCount)++; } // Count meshes if (Node->Mesh.IsValid() && Meshes != nullptr) { int32* FoundMesh = Meshes->Find(Node->Mesh); if (FoundMesh == nullptr) { Meshes->Add(Node->Mesh, 1); } else { (*FoundMesh)++; } } // Count materials if (InMaterials != nullptr) { for (int32 MaterialIndex = 0; MaterialIndex < Node->Materials.Num(); MaterialIndex++) { TSharedPtr<FDatasmithFBXSceneMaterial>& Material = Node->Materials[MaterialIndex]; int32* FoundMaterial = InMaterials->Find(Material); if (FoundMaterial == nullptr) { InMaterials->Add(Material, 1); } else { (*FoundMaterial)++; } } } })
```

<a id="sym-193841"></a>

## FDatasmithFBXScene::RecursiveCollectAllObjects::__anon0e6f74260302

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXScene.cpp, строка 265 · function

```
FDatasmithFBXScene::RecursiveCollectAllObjects::__anon0e6f74260302(TSharedPtr<FDatasmithFBXSceneNode> Node)
```

Лямбда AST · строки 265–303

```
264 Захват лямбды — [&]
266 Если (NodeCount != nullptr)
269   Операция — (*NodeCount)++
273 Если (Node->Mesh.IsValid() && Meshes != nullptr)
275   Объявляет — int32* FoundMesh = Meshes->Find(Node->Mesh);
276   Если (FoundMesh == nullptr)
278     Вызывает Meshes->Add(Node->Mesh, 1)
280   Иначе
282     Операция — (*FoundMesh)++
287 Если (InMaterials != nullptr)
289   Цикл — for (int32 MaterialIndex = 0; MaterialIndex < Node->Materials.Num(); MaterialIndex++)
291     Объявляет — TSharedPtr<FDatasmithFBXSceneMaterial>& Material = Node->Materials[MaterialIndex];
292     Объявляет — int32* FoundMaterial = InMaterials->Find(Material);
293     Если (FoundMaterial == nullptr)
295       Вызывает InMaterials->Add(Material, 1)
297     Иначе
299       Операция — (*FoundMaterial)++
```

<a id="sym-193842"></a>

## FDatasmithFBXSceneProcessor::FDatasmithFBXSceneProcessor

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXSceneProcessor.cpp, строка 18 · function

```
FDatasmithFBXSceneProcessor::FDatasmithFBXSceneProcessor(FDatasmithFBXScene * InScene)
```

AST · строки 18–21

```
19 Инициализирует — : Scene(InScene)
20 Пустое тело функции.
```

<a id="sym-193843"></a>

## FLightMapNodeRemover::Recurse

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXSceneProcessor.cpp, строка 27 · function

```
void FLightMapNodeRemover::Recurse(TSharedPtr<FDatasmithFBXSceneNode> & Node)
```

AST · строки 27–57

```
29 Объявляет — bool IsLightMapMaterialPresent = false;
30 Объявляет — bool IsOtherMaterialPresent = false;
31 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < Node->Materials.Num(); MaterialIndex++)
33   Объявляет — TSharedPtr<FDatasmithFBXSceneMaterial>& Material = Node->Materials[MaterialIndex];
35   Если (Material->Name.StartsWith(TEXT("Light_Map")))
37     Записывает в IsLightMapMaterialPresent значение true
39   Иначе
41     Записывает в IsOtherMaterialPresent значение true
45 Цикл — for (int32 NodeIndex = 0; NodeIndex < Node->Children.Num(); NodeIndex++)
47   Вызывает Recurse(Node->Children[NodeIndex])
50 Объявляет — bool ShouldRemoveMesh = IsLightMapMaterialPresent && !IsOtherMaterialPresent;
52 Если (ShouldRemoveMesh)
54   Вызывает Node->Mesh.Reset()
55   Вызывает Node->Materials.Empty()
```

<a id="sym-193844"></a>

## FDatasmithFBXSceneProcessor::RemoveLightMapNodes

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXSceneProcessor.cpp, строка 60 · function

```
void FDatasmithFBXSceneProcessor::RemoveLightMapNodes()
```

AST · строки 60–64

```
62 Объявляет — FLightMapNodeRemover Finder;
63 Вызывает Finder.Recurse(Scene->RootNode)
```

<a id="sym-193845"></a>

## FDupMaterialFinder::Recurse

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXSceneProcessor.cpp, строка 70 · function

```
void FDupMaterialFinder::Recurse(TSharedPtr<FDatasmithFBXSceneNode> & Node)
```

AST · строки 70–92

```
72 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < Node->Materials.Num(); MaterialIndex++)
74   Объявляет — TSharedPtr<FDatasmithFBXSceneMaterial>& Material = Node->Materials[MaterialIndex];
75   Объявляет — TSharedPtr<FDatasmithFBXSceneMaterial>* PrevMaterial = NameToMaterial.Find(Material->Name);
76   Если (PrevMaterial == nullptr)
79     Вызывает NameToMaterial.Add(Material->Name, Material)
81   Иначе
84     Записывает в Material значение *PrevMaterial
88 Цикл — for (int32 NodeIndex = 0; NodeIndex < Node->Children.Num(); NodeIndex++)
90   Вызывает Recurse(Node->Children[NodeIndex])
```

<a id="sym-193846"></a>

## FDatasmithFBXSceneProcessor::FindDuplicatedMaterials

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXSceneProcessor.cpp, строка 95 · function

```
void FDatasmithFBXSceneProcessor::FindDuplicatedMaterials()
```

AST · строки 95–99

```
97 Объявляет — FDupMaterialFinder Finder;
98 Вызывает Finder.Recurse(Scene->RootNode)
```

<a id="sym-193847"></a>

## FDupMeshFinder::Recurse

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXSceneProcessor.cpp, строка 105 · function

```
void FDupMeshFinder::Recurse(TSharedPtr<FDatasmithFBXSceneNode> & Node)
```

AST · строки 105–126

```
107 Если (Node->Mesh.IsValid())
109   Объявляет — const FMD5Hash& MeshHash = Node->Mesh->GetHash();
110   Объявляет — TSharedPtr<FDatasmithFBXSceneMesh>* PrevMesh = HashToMesh.Find(MeshHash);
111   Если (PrevMesh != nullptr)
114     Записывает в Node->Mesh значение *PrevMesh
116   Иначе
118     Вызывает HashToMesh.Add(MeshHash, Node->Mesh)
122 Цикл — for (int32 NodeIndex = 0; NodeIndex < Node->Children.Num(); NodeIndex++)
124   Вызывает Recurse(Node->Children[NodeIndex])
```

<a id="sym-193848"></a>

## FDatasmithFBXSceneProcessor::FindDuplicatedMeshes

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXSceneProcessor.cpp, строка 129 · function

```
void FDatasmithFBXSceneProcessor::FindDuplicatedMeshes()
```

AST · строки 129–133

```
131 Объявляет — FDupMeshFinder Finder;
132 Вызывает Finder.Recurse(Scene->RootNode)
```

<a id="sym-193849"></a>

## FDatasmithFBXSceneProcessor::RemoveEmptyNodesRecursive

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXSceneProcessor.cpp, строка 135 · function

```
void FDatasmithFBXSceneProcessor::RemoveEmptyNodesRecursive(TSharedPtr<FDatasmithFBXSceneNode> Node)
```

AST · строки 135–150

```
138 Цикл — for (int32 NodeIndex = Node->Children.Num() - 1; NodeIndex >= 0; NodeIndex--)
140   Вызывает RemoveEmptyNodesRecursive(Node->Children[NodeIndex])
144 Если ( !( Node->bShouldKeepThisNode || Node->Children.Num() != 0 || Node->Mesh.IsValid() || !Node->Parent.IsValid() || Node->Camera.IsValid() || Node->Light.IsValid()) )
148   Вызывает Node->RemoveNode()
```

<a id="sym-193850"></a>

## FDatasmithFBXSceneProcessor::RemoveTempNodesRecursive

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXSceneProcessor.cpp, строка 152 · function

```
void FDatasmithFBXSceneProcessor::RemoveTempNodesRecursive(TSharedPtr<FDatasmithFBXSceneNode> Node)
```

AST · строки 152–165

```
155 Цикл — for (int32 NodeIndex = Node->Children.Num() - 1; NodeIndex >= 0; NodeIndex--)
157   Вызывает RemoveTempNodesRecursive(Node->Children[NodeIndex])
161 Если (Node->OriginalName.MatchesWildcard(TEXT("__temp_*")))
163   Вызывает Node->RemoveNode()
```

<a id="sym-193851"></a>

## FNodeMarkHelper::Recurse

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXSceneProcessor.cpp, строка 176 · function

```
void FNodeMarkHelper::Recurse(TSharedPtr<FDatasmithFBXSceneNode> & Node)
```

AST · строки 176–204

```
178 Объявляет — const FName NodeName = FName(*Node->OriginalName);
179 Если (NodeName != NAME_None)
181   Если (SwitchObjectNames.Contains(NodeName))
183     Вызывает Node->MarkSwitchNode()
185   Если (ToggleObjectNames.Contains(NodeName))
187     Вызывает Node->MarkToggleNode()
189   Если (ObjectSetObjectNames.Contains(NodeName) || AnimatedObjectNames.Contains(NodeName) || SwitchMaterialObjectNames.Contains(NodeName) || TransformVariantObjectNames.Contains(NodeName) || Node->Light.IsValid() || Node->Camera.IsValid())
196     Вызывает Node->KeepNode()
200 Цикл — for (int32 NodeIndex = 0; NodeIndex < Node->Children.Num(); NodeIndex++)
202   Вызывает Recurse(Node->Children[NodeIndex])
```

<a id="sym-193852"></a>

## FDatasmithFBXSceneProcessor::FindPersistentNodes

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXSceneProcessor.cpp, строка 207 · function

```
void FDatasmithFBXSceneProcessor::FindPersistentNodes()
```

AST · строки 207–218

```
209 Объявляет — FNodeMarkHelper Helper;
210 Вызывает Helper.SwitchObjectNames.Append(Scene->SwitchObjects)
211 Вызывает Helper.AnimatedObjectNames.Append(Scene->AnimatedObjects)
212 Вызывает Helper.SwitchMaterialObjectNames.Append(Scene->SwitchMaterialObjects)
213 Вызывает Helper.TransformVariantObjectNames.Append(Scene->TransformVariantObjects)
214 Вызывает Helper.ToggleObjectNames.Append(Scene->ToggleObjects)
215 Вызывает Helper.ObjectSetObjectNames.Append(Scene->ObjectSetObjects)
217 Вызывает Helper.Recurse(Scene->RootNode)
```

<a id="sym-193853"></a>

## FDatasmithFBXSceneProcessor::FixNodeNames

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXSceneProcessor.cpp, строка 220 · function

```
void FDatasmithFBXSceneProcessor::FixNodeNames()
```

AST · строки 220–284

```
222 Операция — struct FFixNodeNamesHelper { void Do(FDatasmithFBXScene* InScene) { RecursiveFixNodeNames(InScene->RootNode); } protected: // this is copied from XmlFile.cpp to match their logic bool IsWhiteSpace(TCHAR Char) { // Whitespace will be any character that is not a common printed ASCII character (and not space/tab) if(Char == TCHAR(' ') || Char == TCHAR('\t') || Char < 32 ) // ' ' { return true; } return false; } FString FixName(const FString& Name) { FString Result; bool LastWasWhitespace = false; for (int i = 0;i < Name.Len(); ++i) { TCHAR Char = Name[i]; if (IsWhiteSpace(Char)) { if (!LastWasWhitespace) { Result += TEXT(" "); } LastWasWhitespace = true; } else { Result += Char; LastWasWhitespace = false; } } return Result; } void RecursiveFixNodeNames(TSharedPtr<FDatasmithFBXSceneNode>& Node) { Node->Name = FixName(Node->Name); for (int32 NodeIndex = 0; NodeIndex < Node->Children.Num(); NodeIndex++) { TSharedPtr<FDatasmithFBXSceneNode>& Child = Node->Children[NodeIndex]; RecursiveFixNodeNames(Child); } } }
282 Объявляет — FFixNodeNamesHelper Helper;
283 Вызывает Helper.Do(Scene)
```

<a id="sym-193854"></a>

## FDatasmithFBXSceneProcessor::FixNodeNames::FFixNodeNamesHelper::Do

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXSceneProcessor.cpp, строка 224 · function

```
void FDatasmithFBXSceneProcessor::FixNodeNames::FFixNodeNamesHelper::Do(FDatasmithFBXScene * InScene)
```

Передаёт управление RecursiveFixNodeNames с аргументами InScene->RootNode. Сам вызов записан как отдельная инструкция.

AST · строки 224–227

```
226 Вызывает RecursiveFixNodeNames(InScene->RootNode)
```

<a id="sym-193855"></a>

## FDatasmithFBXSceneProcessor::FixNodeNames::FFixNodeNamesHelper::IsWhiteSpace

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXSceneProcessor.cpp, строка 232 · function

```
bool FDatasmithFBXSceneProcessor::FixNodeNames::FFixNodeNamesHelper::IsWhiteSpace(TCHAR Char)
```

AST · строки 232–242

```
235 Если (Char == TCHAR(' ') || Char == TCHAR('\t') || Char < 32 )
239   Возвращает true
241 Возвращает false
```

<a id="sym-193856"></a>

## FDatasmithFBXSceneProcessor::FixNodeNames::FFixNodeNamesHelper::FixName

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXSceneProcessor.cpp, строка 245 · function

```
FString FDatasmithFBXSceneProcessor::FixNodeNames::FFixNodeNamesHelper::FixName(const FString & Name)
```

AST · строки 245–267

```
247 Объявляет — FString Result;
248 Объявляет — bool LastWasWhitespace = false;
249 Цикл — for (int i = 0;i < Name.Len(); ++i)
251   Объявляет — TCHAR Char = Name[i];
252   Если (IsWhiteSpace(Char))
254     Если (!LastWasWhitespace)
256       Обновляет Result операцией += с TEXT(" ")
258     Записывает в LastWasWhitespace значение true
260   Иначе
262     Обновляет Result операцией += с Char
263     Записывает в LastWasWhitespace значение false
266 Возвращает Result
```

<a id="sym-193857"></a>

## FDatasmithFBXSceneProcessor::FixNodeNames::FFixNodeNamesHelper::RecursiveFixNodeNames

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXSceneProcessor.cpp, строка 269 · function

```
void FDatasmithFBXSceneProcessor::FixNodeNames::FFixNodeNamesHelper::RecursiveFixNodeNames(TSharedPtr<FDatasmithFBXSceneNode> & Node)
```

AST · строки 269–279

```
271 Записывает в Node->Name значение FixName(Node->Name)
273 Цикл — for (int32 NodeIndex = 0; NodeIndex < Node->Children.Num(); NodeIndex++)
275   Объявляет — TSharedPtr<FDatasmithFBXSceneNode>& Child = Node->Children[NodeIndex];
277   Вызывает RecursiveFixNodeNames(Child)
```

<a id="sym-193858"></a>

## FDatasmithFBXSceneProcessor::SplitLightNodesRecursive

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXSceneProcessor.cpp, строка 286 · function

```
void FDatasmithFBXSceneProcessor::SplitLightNodesRecursive(TSharedPtr<FDatasmithFBXSceneNode> Node)
```

AST · строки 286–323

```
289 Перебор — for (TSharedPtr<FDatasmithFBXSceneNode> Child : Node->Children)
291   Вызывает SplitLightNodesRecursive(Child)
294 Если (Node->Light.IsValid())
296   Объявляет — TSharedPtr<FDatasmithFBXSceneNode> SeparatedChild = MakeShared<FDatasmithFBXSceneNode>();
298   Записывает в SeparatedChild->Name значение Node->Name + FString(LIGHT_SUFFIX)
299   Записывает в SeparatedChild->OriginalName значение Node->OriginalName
300   Записывает в SeparatedChild->Light значение Node->Light
301   Записывает в SeparatedChild->SplitNodeID значение Node->SplitNodeID
304   Вызывает SeparatedChild->LocalTransform.SetIdentity()
305   Вызывает SeparatedChild->LocalTransform.ConcatenateRotation(FRotator(-90, 0, 0).Quaternion())
316   Записывает в SeparatedChild->Parent значение Node
317   Вызывает SeparatedChild->Children.Empty()
318   Вызывает Node->Children.Add(SeparatedChild)
321   Вызывает Node->Light.Reset()
```

<a id="sym-193859"></a>

## FDatasmithFBXSceneProcessor::SplitCameraNodesRecursive

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXSceneProcessor.cpp, строка 325 · function

```
void FDatasmithFBXSceneProcessor::SplitCameraNodesRecursive(TSharedPtr<FDatasmithFBXSceneNode> Node)
```

AST · строки 325–362

```
328 Перебор — for (TSharedPtr<FDatasmithFBXSceneNode> Child : Node->Children)
330   Вызывает SplitCameraNodesRecursive(Child)
333 Если (Node->Camera.IsValid())
335   Объявляет — TSharedPtr<FDatasmithFBXSceneNode> SeparatedChild = MakeShared<FDatasmithFBXSceneNode>();
337   Записывает в SeparatedChild->Name значение Node->Name + FString(CAMERA_SUFFIX)
338   Записывает в SeparatedChild->OriginalName значение Node->OriginalName
339   Записывает в SeparatedChild->Camera значение Node->Camera
340   Записывает в SeparatedChild->SplitNodeID значение Node->SplitNodeID
343   Вызывает SeparatedChild->LocalTransform.SetIdentity()
344   Вызывает SeparatedChild->LocalTransform.ConcatenateRotation(FRotator(-90, -90, -Node->Camera->Roll).Quaternion())
355   Записывает в SeparatedChild->Parent значение Node
356   Вызывает SeparatedChild->Children.Empty()
357   Вызывает Node->Children.Add(SeparatedChild)
360   Вызывает Node->Camera.Reset()
```

<a id="sym-193860"></a>

## FDatasmithFBXSceneProcessor::RemoveInvisibleNodes

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXSceneProcessor.cpp, строка 364 · function

```
void FDatasmithFBXSceneProcessor::RemoveInvisibleNodes()
```

AST · строки 364–397

```
366 Операция — struct FInvisibleNodesRemover { void RemoveNodeTree(TSharedPtr<FDatasmithFBXSceneNode> Node) { // Recurse to children first. We're iterating in reverse order because iteration may change Children list.
			for (int32 NodeIndex = Node->Children.Num() - 1; NodeIndex >= 0; NodeIndex--)
			{
				RemoveNodeTree(Node->Children[NodeIndex]);
			}
			Node->RemoveNode();
		}

		void RemoveInvisibleNodesRecursive(TSharedPtr<FDatasmithFBXSceneNode> Node)
		{
			// Now check if we can remove this node
			if (!Node->bShouldKeepThisNode && (Node->Visibility < 0.1f))
			{
				RemoveNodeTree(Node);
			}
			else
			{
				// Recurse to children first. We're iterating in reverse order because iteration may change Children list. for (int32 NodeIndex = Node->Children.Num() - 1; NodeIndex >= 0; NodeIndex--) { RemoveInvisibleNodesRecursive(Node->Children[NodeIndex]); } } } }
396 Вызывает FInvisibleNodesRemover().RemoveInvisibleNodesRecursive(Scene->RootNode)
```

<a id="sym-193861"></a>

## FDatasmithFBXSceneProcessor::RemoveInvisibleNodes::FInvisibleNodesRemover::RemoveNodeTree

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXSceneProcessor.cpp, строка 368 · function

```
void FDatasmithFBXSceneProcessor::RemoveInvisibleNodes::FInvisibleNodesRemover::RemoveNodeTree(TSharedPtr<FDatasmithFBXSceneNode> Node)
```

AST · строки 368–376

```
371 Цикл — for (int32 NodeIndex = Node->Children.Num() - 1; NodeIndex >= 0; NodeIndex--)
373   Вызывает RemoveNodeTree(Node->Children[NodeIndex])
375 Вызывает Node->RemoveNode()
```

<a id="sym-193862"></a>

## FDatasmithFBXSceneProcessor::RemoveInvisibleNodes::FInvisibleNodesRemover::RemoveInvisibleNodesRecursive

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXSceneProcessor.cpp, строка 378 · function

```
void FDatasmithFBXSceneProcessor::RemoveInvisibleNodes::FInvisibleNodesRemover::RemoveInvisibleNodesRecursive(TSharedPtr<FDatasmithFBXSceneNode> Node)
```

AST · строки 378–393

```
381 Если (!Node->bShouldKeepThisNode && (Node->Visibility < 0.1f))
383   Вызывает RemoveNodeTree(Node)
385 Иначе
388   Цикл — for (int32 NodeIndex = Node->Children.Num() - 1; NodeIndex >= 0; NodeIndex--)
390     Вызывает RemoveInvisibleNodesRecursive(Node->Children[NodeIndex])
```

<a id="sym-193863"></a>

## FDatasmithFBXSceneProcessor::SimplifyNodeHierarchy

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXSceneProcessor.cpp, строка 399 · function

```
void FDatasmithFBXSceneProcessor::SimplifyNodeHierarchy()
```

AST · строки 399–442

```
401 Операция — struct FNodeHierarchySimplifier { void RemoveNodeTree(TSharedPtr<FDatasmithFBXSceneNode> Node) { // Recurse to children first. We're iterating in reverse order because iteration may change Children list.
			for (int32 NodeIndex = Node->Children.Num() - 1; NodeIndex >= 0; NodeIndex--)
			{
				RemoveNodeTree(Node->Children[NodeIndex]);
			}
			Node->RemoveNode();
		}

		void SimplifyHierarchyRecursive(TSharedPtr<FDatasmithFBXSceneNode> Node)
		{
			// Recurse to children first. We're iterating in reverse order because iteration may change Children list. for (int32 NodeIndex = Node->Children.Num() - 1; NodeIndex >= 0; NodeIndex--) { SimplifyHierarchyRecursive(Node->Children[NodeIndex]); } // Now check if we can remove this node if (!Node->bShouldKeepThisNode && !Node->Mesh.IsValid() && Node->LocalTransform.Equals(FTransform::Identity, 0.001f)) { auto Parent = Node->Parent.Pin(); if (Parent.IsValid()) { // Recurse to children first. We're iterating in reverse order because iteration may change Children list. for (int32 NodeIndex = Node->Children.Num() - 1; NodeIndex >= 0; NodeIndex--) { auto Child = Node->Children[NodeIndex]; Node->Children.RemoveAt(NodeIndex); Parent->Children.Add(Child); Child->Parent = Parent; } Node->RemoveNode(); } } } }
441 Вызывает FNodeHierarchySimplifier().SimplifyHierarchyRecursive(Scene->RootNode)
```

<a id="sym-193864"></a>

## FDatasmithFBXSceneProcessor::SimplifyNodeHierarchy::FNodeHierarchySimplifier::RemoveNodeTree

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXSceneProcessor.cpp, строка 403 · function

```
void FDatasmithFBXSceneProcessor::SimplifyNodeHierarchy::FNodeHierarchySimplifier::RemoveNodeTree(TSharedPtr<FDatasmithFBXSceneNode> Node)
```

AST · строки 403–411

```
406 Цикл — for (int32 NodeIndex = Node->Children.Num() - 1; NodeIndex >= 0; NodeIndex--)
408   Вызывает RemoveNodeTree(Node->Children[NodeIndex])
410 Вызывает Node->RemoveNode()
```

<a id="sym-193865"></a>

## FDatasmithFBXSceneProcessor::SimplifyNodeHierarchy::FNodeHierarchySimplifier::SimplifyHierarchyRecursive

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXSceneProcessor.cpp, строка 413 · function

```
void FDatasmithFBXSceneProcessor::SimplifyNodeHierarchy::FNodeHierarchySimplifier::SimplifyHierarchyRecursive(TSharedPtr<FDatasmithFBXSceneNode> Node)
```

AST · строки 413–438

```
416 Цикл — for (int32 NodeIndex = Node->Children.Num() - 1; NodeIndex >= 0; NodeIndex--)
418   Вызывает SimplifyHierarchyRecursive(Node->Children[NodeIndex])
422 Если (!Node->bShouldKeepThisNode && !Node->Mesh.IsValid() && Node->LocalTransform.Equals(FTransform::Identity, 0.001f))
424   Объявляет — auto Parent = Node->Parent.Pin();
425   Если (Parent.IsValid())
428     Цикл — for (int32 NodeIndex = Node->Children.Num() - 1; NodeIndex >= 0; NodeIndex--)
430       Объявляет — auto Child = Node->Children[NodeIndex];
431       Вызывает Node->Children.RemoveAt(NodeIndex)
432       Вызывает Parent->Children.Add(Child)
433       Записывает в Child->Parent значение Parent
435     Вызывает Node->RemoveNode()
```

<a id="sym-193866"></a>

## FDatasmithFBXSceneProcessor::FixMeshNames

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXSceneProcessor.cpp, строка 445 · function

```
void FDatasmithFBXSceneProcessor::FixMeshNames()
```

AST · строки 445–481

```
447 Операция — struct FFixHelper { void Do(FDatasmithFBXScene* InScene) { Recurse(InScene->RootNode); } protected: void Recurse(TSharedPtr<FDatasmithFBXSceneNode>& Node) { if (Node->Mesh.IsValid()) { FString MeshName = Node->Mesh->Name; FText Error; if (!FFileHelper::IsFilenameValidForSaving(FPaths::GetBaseFilename(MeshName), Error)) { FString MeshNameFixed = MeshName + "_Fixed"; UE_LOGF(LogDatasmithFBXImport, Warning, "Mesh name \"%ls\" is invalid, renaming to \"%ls\", error: %ls", *MeshName, *MeshNameFixed, *Error.ToString()); Node->Mesh->Name = MeshNameFixed; } } for (int32 NodeIndex = 0; NodeIndex < Node->Children.Num(); NodeIndex++) { TSharedPtr<FDatasmithFBXSceneNode>& Child = Node->Children[NodeIndex]; Recurse(Child); } } }
479 Объявляет — FFixHelper Helper;
480 Вызывает Helper.Do(Scene)
```

<a id="sym-193867"></a>

## FDatasmithFBXSceneProcessor::FixMeshNames::FFixHelper::Do

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXSceneProcessor.cpp, строка 449 · function

```
void FDatasmithFBXSceneProcessor::FixMeshNames::FFixHelper::Do(FDatasmithFBXScene * InScene)
```

Передаёт управление Recurse с аргументами InScene->RootNode. Сам вызов записан как отдельная инструкция.

AST · строки 449–452

```
451 Вызывает Recurse(InScene->RootNode)
```

<a id="sym-193868"></a>

## FDatasmithFBXSceneProcessor::FixMeshNames::FFixHelper::Recurse

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXSceneProcessor.cpp, строка 456 · function

```
void FDatasmithFBXSceneProcessor::FixMeshNames::FFixHelper::Recurse(TSharedPtr<FDatasmithFBXSceneNode> & Node)
```

AST · строки 456–476

```
458 Если (Node->Mesh.IsValid())
460   Объявляет — FString MeshName = Node->Mesh->Name;
461   Объявляет — FText Error;
462   Если (!FFileHelper::IsFilenameValidForSaving(FPaths::GetBaseFilename(MeshName), Error))
464     Объявляет — FString MeshNameFixed = MeshName + "_Fixed";
465     Вызывает UE_LOGF(LogDatasmithFBXImport, Warning, "Mesh name \"%ls\" is invalid, renaming to \"%ls\", error: %ls", *MeshName, *MeshNameFixed, *Error.ToString())
466     Записывает в Node->Mesh->Name значение MeshNameFixed
470 Цикл — for (int32 NodeIndex = 0; NodeIndex < Node->Children.Num(); NodeIndex++)
472   Объявляет — TSharedPtr<FDatasmithFBXSceneNode>& Child = Node->Children[NodeIndex];
474   Вызывает Recurse(Child)
```

<a id="sym-193869"></a>

## FDatasmithFBXTranslatorModule::StartupModule

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXTranslatorModule.cpp, строка 9 · function

```
void FDatasmithFBXTranslatorModule::StartupModule()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-193870"></a>

## FDatasmithFBXTranslatorModule::ShutdownModule

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXTranslatorModule.cpp, строка 13 · function

```
void FDatasmithFBXTranslatorModule::ShutdownModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-193871"></a>

## IMPLEMENT_MODULE

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Private/DatasmithFBXTranslatorModule.cpp, строка 18 · prototype

```
IMPLEMENT_MODULE(FDatasmithFBXTranslatorModule,DatasmithFBXTranslator)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-193872"></a>

## FDatasmithFBXFileImporter::FDatasmithFBXFileImporter

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXFileImporter.h, строка 24 · prototype

```
FDatasmithFBXFileImporter::FDatasmithFBXFileImporter(FbxScene * InFbxScene,FDatasmithFBXScene * InScene,const UDatasmithFBXImportOptions * InOptions,const FDatasmithImportBaseOptions * InBaseOptions)
```

[Разбор связанной реализации](symbols-0194.md#sym-193789)

<a id="sym-193873"></a>

## FDatasmithFBXFileImporter::ImportScene

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXFileImporter.h, строка 26 · prototype

```
void FDatasmithFBXFileImporter::ImportScene()
```

[Разбор связанной реализации](symbols-0194.md#sym-193790)

<a id="sym-193874"></a>

## FDatasmithFBXFileImporter::ConvertCoordinateSystem

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXFileImporter.h, строка 30 · prototype

```
void FDatasmithFBXFileImporter::ConvertCoordinateSystem()
```

[Разбор связанной реализации](symbols-0194.md#sym-193792)

Комментарий исходника

```
Convert scene coordinate system
```

<a id="sym-193875"></a>

## FDatasmithFBXFileImporter::CreateAnimationTimelines

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXFileImporter.h, строка 33 · prototype

```
void FDatasmithFBXFileImporter::CreateAnimationTimelines()
```

Комментарий исходника

```
Create one timeline per animation layer contained in the animation
```

<a id="sym-193876"></a>

## FDatasmithFBXFileImporter::TraverseHierarchyNodeRecursively

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXFileImporter.h, строка 36 · prototype

```
void FDatasmithFBXFileImporter::TraverseHierarchyNodeRecursively(FbxNode * ParentNode,TSharedPtr<FDatasmithFBXSceneNode> & ParentInfo)
```

[Разбор связанной реализации](symbols-0194.md#sym-193793)

Комментарий исходника

```
Recursively import Fbx scene
```

<a id="sym-193877"></a>

## FDatasmithFBXFileImporter::ExtractAnimations

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXFileImporter.h, строка 40 · prototype

```
void FDatasmithFBXFileImporter::ExtractAnimations(FbxNode * Node)
```

[Разбор связанной реализации](symbols-0194.md#sym-193798)

Комментарий исходника

```
Extract all animation curves from the FBX and pack them into OutScene->AnimNodes.
Note that only VRED uses this data, as for DeltaGen all animation data comes from .tml aux files
```

<a id="sym-193878"></a>

## FDatasmithFBXFileImporter::ImportMesh

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXFileImporter.h, строка 43 · prototype

```
TSharedPtr<FDatasmithFBXSceneMesh> FDatasmithFBXFileImporter::ImportMesh(FbxMesh * InMesh,FbxNode * InNode)
```

[Разбор связанной реализации](symbols-0194.md#sym-193801)

Комментарий исходника

```
Allocate FDatasmithFBXSceneMesh
```

<a id="sym-193879"></a>

## FDatasmithFBXFileImporter::DoImportMesh

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXFileImporter.h, строка 46 · prototype

```
void FDatasmithFBXFileImporter::DoImportMesh(FbxMesh * InMesh,FDatasmithFBXSceneMesh * Mesh)
```

[Разбор связанной реализации](symbols-0194.md#sym-193802)

Комментарий исходника

```
Convert Fbx mesh into FRawMesh
```

<a id="sym-193880"></a>

## FDatasmithFBXFileImporter::ImportMaterial

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXFileImporter.h, строка 49 · prototype

```
TSharedPtr<FDatasmithFBXSceneMaterial> FDatasmithFBXFileImporter::ImportMaterial(FbxSurfaceMaterial * InMaterial)
```

[Разбор связанной реализации](symbols-0194.md#sym-193806)

Комментарий исходника

```
Import an Fbx material
```

<a id="sym-193881"></a>

## FDatasmithFBXFileImporter::FindFbxUVChannels

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXFileImporter.h, строка 51 · prototype

```
void FDatasmithFBXFileImporter::FindFbxUVChannels(FbxMesh * Mesh,TArray<FFbxUVInfo> & FbxUVs)
```

[Разбор связанной реализации](symbols-0194.md#sym-193800)

<a id="sym-193882"></a>

## FDatasmithFBXFileImporter::IsOddNegativeScale

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXFileImporter.h, строка 53 · prototype

```
bool FDatasmithFBXFileImporter::IsOddNegativeScale(FbxAMatrix & TotalMatrix)
```

[Разбор связанной реализации](symbols-0194.md#sym-193807)

<a id="sym-193883"></a>

## FDatasmithFBXFileImporter::AddCurvesForProperty

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXFileImporter.h, строка 55 · prototype

```
void FDatasmithFBXFileImporter::AddCurvesForProperty(FbxProperty InProperty,FbxAnimLayer * InLayer,EDatasmithFBXSceneAnimationCurveType Type,TArray<FDatasmithFBXSceneAnimCurve> & OutCurves)
```

[Разбор связанной реализации](symbols-0194.md#sym-193797)

<a id="sym-193884"></a>

## FDatasmithFBXFileImporter::FillCurveFromClipsFile

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXFileImporter.h, строка 57 · prototype

```
void FDatasmithFBXFileImporter::FillCurveFromClipsFile(FbxAnimCurve * InCurve,EDatasmithFBXSceneAnimationCurveType InType,EDatasmithFBXSceneAnimationCurveComponent InComponent)
```

[Разбор связанной реализации](symbols-0194.md#sym-193795)

<a id="sym-193885"></a>

## FDatasmithFBXFileImporter::CreateNewCurve

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXFileImporter.h, строка 58 · prototype

```
FDatasmithFBXSceneAnimCurve FDatasmithFBXFileImporter::CreateNewCurve(FbxAnimCurve * InCurve,EDatasmithFBXSceneAnimationCurveType InType,EDatasmithFBXSceneAnimationCurveComponent InComponent)
```

[Разбор связанной реализации](symbols-0194.md#sym-193796)

<a id="sym-193886"></a>

## FDatasmithFBXHashUtils::UpdateHash

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXHashUtils.h, строка 15 · function

```
void FDatasmithFBXHashUtils::UpdateHash(FMD5 & Hash,int32 Value)
```

AST · строки 15–18

```
17 Вызывает Hash.Update((const uint8*)&Value, sizeof(Value))
```

<a id="sym-193887"></a>

## FDatasmithFBXHashUtils::UpdateHash

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXHashUtils.h, строка 20 · function

```
void FDatasmithFBXHashUtils::UpdateHash(FMD5 & Hash,const FString & String)
```

AST · строки 20–28

```
22 Объявляет — int32 Len = String.Len();
23 Вызывает UpdateHash(Hash, Len)
24 Если (Len)
26   Вызывает Hash.Update((const uint8*)*String, Len * sizeof(TCHAR))
```

<a id="sym-193888"></a>

## FDatasmithFBXHashUtils::UpdateHash

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXHashUtils.h, строка 30 · function

```
void FDatasmithFBXHashUtils::UpdateHash(FMD5 & Hash,const FMD5Hash & Value)
```

AST · строки 30–34

```
32 Вызывает check(Value.IsValid())
33 Вызывает Hash.Update(Value.GetBytes(), Value.GetSize())
```

<a id="sym-193889"></a>

## FDatasmithFBXHashUtils::UpdateHash

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXHashUtils.h, строка 36 · function

```
void FDatasmithFBXHashUtils::UpdateHash(FMD5 & Hash,const FTransform & Value)
```

AST · строки 36–57

```
39 Объявляет — FQuat Rotation = Value.GetRotation();
40 Объявляет — FVector Translation = Value.GetTranslation();
41 Объявляет — FVector Scale = Value.GetScale3D();
43 Объявляет — const float Mult = 1000.0f;
44 Объявляет — int32 IntValue[10];
45 Записывает в IntValue[0] значение Rotation.X * Mult
46 Записывает в IntValue[1] значение Rotation.Y * Mult
47 Записывает в IntValue[2] значение Rotation.Z * Mult
48 Записывает в IntValue[3] значение Rotation.W * Mult
49 Записывает в IntValue[4] значение Translation.X * Mult
50 Записывает в IntValue[5] значение Translation.Y * Mult
51 Записывает в IntValue[6] значение Translation.Z * Mult
52 Записывает в IntValue[7] значение Scale.X * Mult
53 Записывает в IntValue[8] значение Scale.Y * Mult
54 Записывает в IntValue[9] значение Scale.Z * Mult
56 Вызывает Hash.Update((const uint8*)&IntValue, sizeof(IntValue))
```

<a id="sym-193890"></a>

## FDatasmithFBXHashUtils::UpdateHash

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXHashUtils.h, строка 60 · function

```
void FDatasmithFBXHashUtils::UpdateHash(FMD5 & Hash,const TArray<T> & Data)
```

AST · строки 60–68

```
62 Объявляет — int32 Count = Data.Num();
63 Вызывает UpdateHash(Hash, Count)
64 Цикл — for (int32 i = 0; i < Count; i++)
66   Вызывает UpdateHash(Hash, Data[i])
```

<a id="sym-193891"></a>

## FDatasmithFBXHashUtils::UpdateHashForPODArray

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXHashUtils.h, строка 72 · function

```
void FDatasmithFBXHashUtils::UpdateHashForPODArray(FMD5 & Hash,const TArray<T> & Data)
```

AST · строки 72–81

```
74 Операция — static_assert(TIsPODType<T>::Value, "This function requires POD array");
75 Объявляет — int32 Count = Data.Num();
76 Вызывает UpdateHash(Hash, Count)
77 Если (Count)
79   Вызывает Hash.Update((const uint8*)Data.GetData(), Data.Num() * sizeof(T))
```

<a id="sym-193892"></a>

## GetTypeHash

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXHashUtils.h, строка 85 · function

```
uint32 GetTypeHash(const FMD5Hash & Hash)
```

AST · строки 85–89

```
87 Объявляет — uint32* HashAsInt32 = (uint32*)Hash.GetBytes();
88 Возвращает HashAsInt32[0] ^ HashAsInt32[1] ^ HashAsInt32[2] ^ HashAsInt32[3]
```

<a id="sym-193893"></a>

## operator <

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXHashUtils.h, строка 92 · function

```
bool operator <(const FMD5Hash & A,const FMD5Hash & B)
```

AST · строки 92–96

```
94 Вызывает check(A.IsValid() && B.IsValid())
95 Возвращает FMemory::Memcmp(A.GetBytes(), B.GetBytes(), A.GetSize()) < 0
```

<a id="sym-193894"></a>

## FDatasmithFBXImporter::FDatasmithFBXImporter

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXImporter.h, строка 28 · prototype

```
FDatasmithFBXImporter::FDatasmithFBXImporter()
```

[Разбор связанной реализации](symbols-0194.md#sym-193810)

<a id="sym-193895"></a>

## FDatasmithFBXImporter::~FDatasmithFBXImporter

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXImporter.h, строка 29 · prototype

```
FDatasmithFBXImporter::~FDatasmithFBXImporter()
```

[Разбор связанной реализации](symbols-0194.md#sym-193811)

<a id="sym-193896"></a>

## FDatasmithFBXImporter::GetGeometriesForMeshElementAndRelease

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXImporter.h, строка 31 · prototype

```
void FDatasmithFBXImporter::GetGeometriesForMeshElementAndRelease(const TSharedRef<IDatasmithMeshElement> MeshElement,TArray<FMeshDescription> & OutMeshDescriptions)
```

[Разбор связанной реализации](symbols-0194.md#sym-193812)

<a id="sym-193897"></a>

## FDatasmithFBXImporter::BuildAssetMaps

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXImporter.h, строка 33 · prototype

```
void FDatasmithFBXImporter::BuildAssetMaps(TSharedRef<IDatasmithScene> Scene,FActorMap & ActorsByOriginalName,FMaterialMap & MaterialsByName)
```

[Разбор связанной реализации](symbols-0194.md#sym-193813)

<a id="sym-193898"></a>

## FDatasmithFBXSceneMaterial::FTextureParams::FTextureParams

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 105 · function

```
FDatasmithFBXSceneMaterial::FTextureParams::FTextureParams()
```

AST · строки 105–125

```
106 Инициализирует — : Path(FString()) , Translation(0, 0, 0, 0) , Rotation(0, 0, 0, 0) , Scale(1, 1, 1, 1) , Color(1, 1, 1, 1) , Offset(0, 0, 0, 1) , Repeat(1, 1, 0, 1) , Rotate(0.0) , ProjectionType(ETextureMapType::UV) , RepeatMode(ETextureRepeatMode::Repeat) , TriplanarRotation(0, 0, 0, 1) , TriplanarOffsetU(0, 0, 0, 1) , TriplanarOffsetV(0, 0, 0, 1) , TriplanarRepeatU(1, 1, 1, 1) , TriplanarRepeatV(1, 1, 1, 1) , TriplanarTextureSize(50.0f, 50.0f, 0.0f, 1.0f) , TriplanarBlendBias(0.1f) , bEnabled(true)
124 Пустое тело функции.
```

<a id="sym-193899"></a>

## FDatasmithFBXSceneMaterial::FDatasmithFBXSceneMaterial

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 128 · prototype

```
FDatasmithFBXSceneMaterial::FDatasmithFBXSceneMaterial()
```

[Разбор связанной реализации](symbols-0194.md#sym-193815)

<a id="sym-193900"></a>

## FDatasmithFBXSceneMesh::FDatasmithFBXSceneMesh

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 144 · prototype

```
FDatasmithFBXSceneMesh::FDatasmithFBXSceneMesh()
```

[Разбор связанной реализации](symbols-0194.md#sym-193816)

<a id="sym-193901"></a>

## FDatasmithFBXSceneMesh::~FDatasmithFBXSceneMesh

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 145 · prototype

```
FDatasmithFBXSceneMesh::~FDatasmithFBXSceneMesh()
```

[Разбор связанной реализации](symbols-0194.md#sym-193817)

<a id="sym-193902"></a>

## FDatasmithFBXSceneMesh::GetHash

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 158 · prototype

```
const FMD5Hash & FDatasmithFBXSceneMesh::GetHash()
```

[Разбор связанной реализации](symbols-0194.md#sym-193818)

<a id="sym-193903"></a>

## FDatasmithFBXSceneMesh::HasNormals

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 160 · prototype

```
bool FDatasmithFBXSceneMesh::HasNormals() const
```

[Разбор связанной реализации](symbols-0194.md#sym-193819)

<a id="sym-193904"></a>

## FDatasmithFBXSceneMesh::HasTangents

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 162 · prototype

```
bool FDatasmithFBXSceneMesh::HasTangents() const
```

[Разбор связанной реализации](symbols-0194.md#sym-193820)

<a id="sym-193905"></a>

## FDatasmithFBXSceneCamera::FDatasmithFBXSceneCamera

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 201 · prototype

```
FDatasmithFBXSceneCamera::FDatasmithFBXSceneCamera()
```

[Разбор связанной реализации](symbols-0194.md#sym-193821)

<a id="sym-193906"></a>

## FDatasmithFBXSceneCamera::~FDatasmithFBXSceneCamera

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 202 · prototype

```
FDatasmithFBXSceneCamera::~FDatasmithFBXSceneCamera()
```

[Разбор связанной реализации](symbols-0194.md#sym-193822)

<a id="sym-193907"></a>

## FDatasmithFBXSceneNode::FDatasmithFBXSceneNode

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 219 · prototype

```
FDatasmithFBXSceneNode::FDatasmithFBXSceneNode()
```

[Разбор связанной реализации](symbols-0194.md#sym-193823)

<a id="sym-193908"></a>

## FDatasmithFBXSceneNode::~FDatasmithFBXSceneNode

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 220 · prototype

```
FDatasmithFBXSceneNode::~FDatasmithFBXSceneNode()
```

[Разбор связанной реализации](symbols-0194.md#sym-193824)

<a id="sym-193909"></a>

## FDatasmithFBXSceneNode::GetTransformRelativeToParent

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 264 · prototype

```
FTransform FDatasmithFBXSceneNode::GetTransformRelativeToParent(TSharedPtr<FDatasmithFBXSceneNode> & InParent) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193825)

<a id="sym-193910"></a>

## FDatasmithFBXSceneNode::GetNodeType

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 266 · function

```
ENodeType FDatasmithFBXSceneNode::GetNodeType() const
```

AST · строки 266–269

```
268 Возвращает NodeType
```

<a id="sym-193911"></a>

## FDatasmithFBXSceneNode::GetWorldTransform

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 272 · prototype

```
FTransform FDatasmithFBXSceneNode::GetWorldTransform() const
```

[Разбор связанной реализации](symbols-0194.md#sym-193826)

Комментарий исходника

```
Get node transform in world coordinate system.
```

<a id="sym-193912"></a>

## FDatasmithFBXSceneNode::AddChild

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 274 · function

```
void FDatasmithFBXSceneNode::AddChild(TSharedPtr<FDatasmithFBXSceneNode> & Child)
```

AST · строки 274–278

```
276 Вызывает Children.Add(Child)
277 Записывает в Child->Parent значение this->AsShared()
```

<a id="sym-193913"></a>

## FDatasmithFBXSceneNode::MoveChildren

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 280 · function

```
void FDatasmithFBXSceneNode::MoveChildren(TSharedPtr<FDatasmithFBXSceneNode> & NewParent)
```

AST · строки 280–288

```
282 Перебор — for (auto& Child : Children)
284   Записывает в Child->Parent значение NewParent
286 Записывает в NewParent->Children значение MoveTemp(Children)
287 Вызывает Children.Empty()
```

<a id="sym-193914"></a>

## FDatasmithFBXSceneNode::RemoveNode

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 291 · prototype

```
void FDatasmithFBXSceneNode::RemoveNode()
```

[Разбор связанной реализации](symbols-0194.md#sym-193827)

Комментарий исходника

```
Remove this node from hierarchy.
```

<a id="sym-193915"></a>

## FDatasmithFBXSceneNode::GetChildrenCountRecursive

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 294 · prototype

```
int32 FDatasmithFBXSceneNode::GetChildrenCountRecursive() const
```

[Разбор связанной реализации](symbols-0194.md#sym-193828)

Комментарий исходника

```
Get number of children nodes including children of children
```

<a id="sym-193916"></a>

## FDatasmithFBXSceneNode::KeepNode

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 296 · prototype

```
void FDatasmithFBXSceneNode::KeepNode()
```

[Разбор связанной реализации](symbols-0194.md#sym-193829)

<a id="sym-193917"></a>

## FDatasmithFBXSceneNode::MarkSwitchNode

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 299 · prototype

```
void FDatasmithFBXSceneNode::MarkSwitchNode()
```

[Разбор связанной реализации](symbols-0194.md#sym-193830)

Комментарий исходника

```
This function makes a switch node persistent for scene merging operation
```

<a id="sym-193918"></a>

## FDatasmithFBXSceneNode::MarkToggleNode

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 302 · prototype

```
void FDatasmithFBXSceneNode::MarkToggleNode()
```

[Разбор связанной реализации](symbols-0194.md#sym-193831)

Комментарий исходника

```
This function makes a toggle node persistent for scene merging operation
```

<a id="sym-193919"></a>

## FDatasmithFBXSceneNode::ResetNodeType

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 305 · prototype

```
void FDatasmithFBXSceneNode::ResetNodeType()
```

[Разбор связанной реализации](symbols-0194.md#sym-193832)

Комментарий исходника

```
Remove special meaning of the node
```

<a id="sym-193920"></a>

## FDatasmithFBXSceneNode::GetHash

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 307 · prototype

```
const FMD5Hash & FDatasmithFBXSceneNode::GetHash()
```

[Разбор связанной реализации](symbols-0194.md#sym-193833)

<a id="sym-193921"></a>

## FDatasmithFBXSceneNode::InvalidateHash

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 309 · function

```
void FDatasmithFBXSceneNode::InvalidateHash()
```

AST · строки 309–312

```
311 Записывает в Hash значение FMD5Hash()
```

<a id="sym-193922"></a>

## FDatasmithFBXSceneNode::Traverse

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 315 · function

```
void FDatasmithFBXSceneNode::Traverse(TSharedPtr<FDatasmithFBXSceneNode> Node,F f)
```

AST · строки 315–326

```
317 Если (Node.IsValid())
319   Вызывает f(Node)
321   Перебор — for (auto Child : Node->Children)
323     Вызывает Traverse(Child, f)
```

<a id="sym-193923"></a>

## FDatasmithFBXScene::FDatasmithFBXScene

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 342 · prototype

```
FDatasmithFBXScene::FDatasmithFBXScene()
```

[Разбор связанной реализации](symbols-0194.md#sym-193835)

<a id="sym-193924"></a>

## FDatasmithFBXScene::~FDatasmithFBXScene

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 343 · prototype

```
FDatasmithFBXScene::~FDatasmithFBXScene()
```

[Разбор связанной реализации](symbols-0194.md#sym-193836)

<a id="sym-193925"></a>

## FDatasmithFBXScene::GetAllNodes

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 350 · prototype

```
TArray<TSharedPtr<FDatasmithFBXSceneNode>> FDatasmithFBXScene::GetAllNodes()
```

[Разбор связанной реализации](symbols-0194.md#sym-193837)

Комментарий исходника

```
Flatten all nodes into an array, so that they can be iterated while modifying the
hierarchy
```

<a id="sym-193926"></a>

## FDatasmithFBXScene::FStats::FStats

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 359 · function

```
FDatasmithFBXScene::FStats::FStats()
```

Передаёт управление FMemory::Memzero с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 359–362

```
361 Вызывает FMemory::Memzero(*this)
```

<a id="sym-193927"></a>

## FDatasmithFBXScene::GetStats

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 364 · prototype

```
FStats FDatasmithFBXScene::GetStats()
```

[Разбор связанной реализации](symbols-0194.md#sym-193839)

<a id="sym-193928"></a>

## FDatasmithFBXScene::Serialize

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 397 · prototype

```
bool FDatasmithFBXScene::Serialize(FArchive & Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-193929"></a>

## FDatasmithFBXScene::RecursiveCollectAllObjects

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 398 · prototype

```
void FDatasmithFBXScene::RecursiveCollectAllObjects(MeshUseCountType * Meshes,MaterialUseCountType * Materials,int32 * NodeCount,const TSharedPtr<FDatasmithFBXSceneNode> & Node) const
```

[Разбор связанной реализации](symbols-0194.md#sym-193840)

<a id="sym-193930"></a>

## FDatasmithFBXSceneAnimCurve::operator <

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXScene.h, строка 455 · function

```
bool FDatasmithFBXSceneAnimCurve::operator <(const FDatasmithFBXSceneAnimCurve & Other) const
```

Результат определяет оператор < для левого операнда DSID и правого операнда Other.DSID.

AST · строки 455–458

```
457 Возвращает DSID < Other.DSID
```

<a id="sym-193931"></a>

## FDatasmithFBXSceneProcessor::FDatasmithFBXSceneProcessor

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXSceneProcessor.h, строка 10 · prototype

```
FDatasmithFBXSceneProcessor::FDatasmithFBXSceneProcessor(FDatasmithFBXScene * InScene)
```

[Разбор связанной реализации](symbols-0194.md#sym-193842)

<a id="sym-193932"></a>

## FDatasmithFBXSceneProcessor::FindDuplicatedMaterials

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXSceneProcessor.h, строка 13 · prototype

```
void FDatasmithFBXSceneProcessor::FindDuplicatedMaterials()
```

[Разбор связанной реализации](symbols-0194.md#sym-193846)

Комментарий исходника

```
Find duplicated materials and replace them with a single copy
```

<a id="sym-193933"></a>

## FDatasmithFBXSceneProcessor::FindDuplicatedMeshes

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXSceneProcessor.h, строка 16 · prototype

```
void FDatasmithFBXSceneProcessor::FindDuplicatedMeshes()
```

[Разбор связанной реализации](symbols-0194.md#sym-193848)

Комментарий исходника

```
Find identical meshes and replace them with a single copy
```

<a id="sym-193934"></a>

## FDatasmithFBXSceneProcessor::RemoveLightMapNodes

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXSceneProcessor.h, строка 19 · prototype

```
void FDatasmithFBXSceneProcessor::RemoveLightMapNodes()
```

[Разбор связанной реализации](symbols-0194.md#sym-193844)

Комментарий исходника

```
Cleanup unneeded nodes for the whole scene
```

<a id="sym-193935"></a>

## FDatasmithFBXSceneProcessor::RemoveInvisibleNodes

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXSceneProcessor.h, строка 22 · prototype

```
void FDatasmithFBXSceneProcessor::RemoveInvisibleNodes()
```

[Разбор связанной реализации](symbols-0194.md#sym-193860)

Комментарий исходника

```
Cleanup nodes not meant to be visible
```

<a id="sym-193936"></a>

## FDatasmithFBXSceneProcessor::RemoveEmptyNodes

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXSceneProcessor.h, строка 25 · function

```
void FDatasmithFBXSceneProcessor::RemoveEmptyNodes()
```

Передаёт управление RemoveEmptyNodesRecursive с аргументами Scene->RootNode. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает RemoveEmptyNodesRecursive(Scene->RootNode)
```

<a id="sym-193937"></a>

## FDatasmithFBXSceneProcessor::RemoveEmptyNodesRecursive

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXSceneProcessor.h, строка 31 · prototype

```
void FDatasmithFBXSceneProcessor::RemoveEmptyNodesRecursive(TSharedPtr<FDatasmithFBXSceneNode> Node)
```

[Разбор связанной реализации](symbols-0194.md#sym-193849)

Комментарий исходника

```
Cleanup unneeded nodes for hierarchy
```

<a id="sym-193938"></a>

## FDatasmithFBXSceneProcessor::RemoveTempNodes

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXSceneProcessor.h, строка 34 · function

```
void FDatasmithFBXSceneProcessor::RemoveTempNodes()
```

Передаёт управление RemoveTempNodesRecursive с аргументами Scene->RootNode. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает RemoveTempNodesRecursive(Scene->RootNode)
```

<a id="sym-193939"></a>

## FDatasmithFBXSceneProcessor::RemoveTempNodesRecursive

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXSceneProcessor.h, строка 40 · prototype

```
void FDatasmithFBXSceneProcessor::RemoveTempNodesRecursive(TSharedPtr<FDatasmithFBXSceneNode> Node)
```

[Разбор связанной реализации](symbols-0194.md#sym-193850)

Комментарий исходника

```
Remove auxilliary geometry generated when exporting from VRED from a hierarchy
```

<a id="sym-193940"></a>

## FDatasmithFBXSceneProcessor::FindPersistentNodes

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXSceneProcessor.h, строка 43 · prototype

```
void FDatasmithFBXSceneProcessor::FindPersistentNodes()
```

[Разбор связанной реализации](symbols-0194.md#sym-193852)

Комментарий исходника

```
Find and mark scene nodes which shouldn't be merged with parent or sibling nodes
```

<a id="sym-193941"></a>

## FDatasmithFBXSceneProcessor::SimplifyNodeHierarchy

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXSceneProcessor.h, строка 46 · prototype

```
void FDatasmithFBXSceneProcessor::SimplifyNodeHierarchy()
```

[Разбор связанной реализации](symbols-0194.md#sym-193863)

Комментарий исходника

```
Collapse node hierarchy .
```

<a id="sym-193942"></a>

## FDatasmithFBXSceneProcessor::FixNodeNames

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXSceneProcessor.h, строка 49 · prototype

```
void FDatasmithFBXSceneProcessor::FixNodeNames()
```

[Разбор связанной реализации](symbols-0194.md#sym-193853)

Комментарий исходника

```
Fix node names to match output from XmlParser(it converts all whitespace sequences in Content to single space).
```

<a id="sym-193943"></a>

## FDatasmithFBXSceneProcessor::FixMeshNames

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXSceneProcessor.h, строка 52 · prototype

```
void FDatasmithFBXSceneProcessor::FixMeshNames()
```

[Разбор связанной реализации](symbols-0194.md#sym-193866)

Комментарий исходника

```
Fix invalid mesh names - those that can't be used for asset names(like 'AUX', 'CON' etc)
```

<a id="sym-193944"></a>

## FDatasmithFBXSceneProcessor::SplitControlNodes

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXSceneProcessor.h, строка 54 · prototype

```
void FDatasmithFBXSceneProcessor::SplitControlNodes()
```

Реализация для этой записи пока не установлена.

<a id="sym-193945"></a>

## FDatasmithFBXSceneProcessor::SplitLightNodes

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXSceneProcessor.h, строка 59 · function

```
void FDatasmithFBXSceneProcessor::SplitLightNodes()
```

Передаёт управление SplitLightNodesRecursive с аргументами Scene->RootNode. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает SplitLightNodesRecursive(Scene->RootNode)
```

<a id="sym-193946"></a>

## FDatasmithFBXSceneProcessor::SplitLightNodesRecursive

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXSceneProcessor.h, строка 65 · prototype

```
void FDatasmithFBXSceneProcessor::SplitLightNodesRecursive(TSharedPtr<FDatasmithFBXSceneNode> Node)
```

[Разбор связанной реализации](symbols-0194.md#sym-193858)

Комментарий исходника

```
Recursively splits light actors into a parent simple actor, and a child light actor, with the _Light suffix
```

<a id="sym-193947"></a>

## FDatasmithFBXSceneProcessor::SplitCameraNodes

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXSceneProcessor.h, строка 70 · function

```
void FDatasmithFBXSceneProcessor::SplitCameraNodes()
```

Передаёт управление SplitCameraNodesRecursive с аргументами Scene->RootNode. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает SplitCameraNodesRecursive(Scene->RootNode)
```

<a id="sym-193948"></a>

## FDatasmithFBXSceneProcessor::SplitCameraNodesRecursive

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXSceneProcessor.h, строка 76 · prototype

```
void FDatasmithFBXSceneProcessor::SplitCameraNodesRecursive(TSharedPtr<FDatasmithFBXSceneNode> Node)
```

[Разбор связанной реализации](symbols-0194.md#sym-193859)

Комментарий исходника

```
Recursively splits cameras into a parent simple actor, and a child camera actor, with the _Camera suffix
```

<a id="sym-193949"></a>

## IDatasmithFBXTranslatorModule::Get

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXTranslatorModule.h, строка 13 · function

```
IDatasmithFBXTranslatorModule & IDatasmithFBXTranslatorModule::Get()
```

Границы Ctags · строки 13–16

```
15 Возвращает FModuleManager::LoadModuleChecked< IDatasmithFBXTranslatorModule >(FBXTRANSLATOR_MODULE_NAME)
```

<a id="sym-193950"></a>

## IDatasmithFBXTranslatorModule::IsAvailable

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/Public/DatasmithFBXTranslatorModule.h, строка 18 · function

```
bool IDatasmithFBXTranslatorModule::IsAvailable()
```

AST · строки 18–21

```
20 Возвращает FModuleManager::Get().IsModuleLoaded(FBXTRANSLATOR_MODULE_NAME)
```

<a id="sym-193951"></a>

## FDatasmithVREDClipProcessor::Process

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDClipProcessor.cpp, строка 15 · function

```
void FDatasmithVREDClipProcessor::Process()
```

AST · строки 15–48

```
17 Вызывает BuildMaps()
20 Перебор — for (auto& Pair : TopLevelClips)
22   Объявляет — FString& TopLevelClipName = Pair.Key;
23   Объявляет — FDatasmithFBXSceneAnimClip* TopLevelClip = Pair.Value;
25   Вызывает RecursivelyRemoveNestedClipDelay(TopLevelClip, 0.0f)
29 Перебор — for (auto& Pair : TopLevelClips)
31   Объявляет — FString& TopLevelClipName = Pair.Key;
32   Объявляет — FDatasmithFBXSceneAnimClip* TopLevelClip = Pair.Value;
34   Вызывает RecursivelyPropagateFlippedToBlockUsages(TopLevelClip, TopLevelClip->bIsFlipped)
38 Перебор — for (const auto& Pair : OldBlockToReversed)
40   Объявляет — const FString& OldBlockName = Pair.Key;
41   Объявляет — const TSharedPtr<FBlockToAdd>& BlockToAdd = Pair.Value;
43   Если (FDatasmithFBXSceneAnimNode* Parent = BlockToAdd->Parent)
45     Вызывает Parent->Blocks.Add(MoveTemp(BlockToAdd->Block))
```

<a id="sym-193952"></a>

## FDatasmithVREDClipProcessor::BuildMaps

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDClipProcessor.cpp, строка 50 · function

```
void FDatasmithVREDClipProcessor::BuildMaps()
```

AST · строки 50–94

```
52 Вызывает AllNames.Empty()
53 Вызывает AllClips.Empty()
54 Объявляет — TSet<FString> ClipsAsUsages;
55 Перебор — for (FDatasmithFBXSceneAnimClip& Clip : Clips)
57   Вызывает AllClips.Add(Clip.Name, &Clip)
59   Объявляет — bool bAlreadyExisted = false;
60   Вызывает AllNames.Add(Clip.Name, &bAlreadyExisted)
61   Если (bAlreadyExisted)
63     Вызывает UE_LOGF(LogDatasmithVREDImport, Warning, "Found more than one AnimClip/AnimNode named '%ls'. Imported animations may be innacurate!", *Clip.Name)
66   Перебор — for (const FDatasmithFBXSceneAnimUsage& Usage : Clip.AnimUsages)
68     Вызывает ClipsAsUsages.Add(Usage.AnimName)
71 Записывает в TopLevelClips значение AllClips
72 Перебор — for (const FString& UsageName : ClipsAsUsages)
74   Вызывает TopLevelClips.Remove(UsageName)
77 Вызывает AllBlocks.Empty()
78 Вызывает BlockParents.Empty()
79 Перебор — for (FDatasmithFBXSceneAnimNode& AnimNode : AnimNodes)
81   Перебор — for (FDatasmithFBXSceneAnimBlock& Block : AnimNode.Blocks)
83     Вызывает AllBlocks.Add(Block.Name, &Block)
84     Вызывает BlockParents.Add(Block.Name, &AnimNode)
86     Объявляет — bool bAlreadyExisted = false;
87     Вызывает AllNames.Add(Block.Name, &bAlreadyExisted)
88     Если (bAlreadyExisted)
90       Вызывает UE_LOGF(LogDatasmithVREDImport, Warning, "Found more than one AnimClip/AnimNode named '%ls'. Imported animations may be innacurate!", *Block.Name)
```

<a id="sym-193953"></a>

## FDatasmithVREDClipProcessor::RecursivelyRemoveNestedClipDelay

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDClipProcessor.cpp, строка 101 · function

```
void FDatasmithVREDClipProcessor::RecursivelyRemoveNestedClipDelay(FDatasmithFBXSceneAnimClip * Clip,float Delay)
```

AST · строки 101–115

```
103 Перебор — for (FDatasmithFBXSceneAnimUsage& Usage : Clip->AnimUsages)
105   Объявляет — float OldStartTime = Usage.StartTime;
107   Обновляет Usage.StartTime операцией -= с Delay
108   Обновляет Usage.EndTime операцией -= с Delay
110   Если (FDatasmithFBXSceneAnimClip** Subsequence = AllClips.Find(Usage.AnimName))
112     Вызывает RecursivelyRemoveNestedClipDelay(*Subsequence, OldStartTime)
```

<a id="sym-193954"></a>

## FDatasmithVREDClipProcessor::RecursivelyPropagateFlippedToBlockUsages

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDClipProcessor.cpp, строка 117 · function

```
void FDatasmithVREDClipProcessor::RecursivelyPropagateFlippedToBlockUsages(FDatasmithFBXSceneAnimClip * Clip,bool bFlipped)
```

AST · строки 117–140

```
119 Перебор — for (FDatasmithFBXSceneAnimUsage& Usage : Clip->AnimUsages)
121   Объявляет — bool bCombinedFlip = Usage.bIsFlipped? !bFlipped : bFlipped;
122   Если (FDatasmithFBXSceneAnimClip** Subsequence = AllClips.Find(Usage.AnimName))
124     Вызывает RecursivelyPropagateFlippedToBlockUsages(*Subsequence, bCombinedFlip)
126   Иначе
126     Если (FDatasmithFBXSceneAnimBlock** FoundBlock = AllBlocks.Find(Usage.AnimName))
129       Если (bCombinedFlip)
131         Объявляет — TSharedPtr<FBlockToAdd> ReversedBlock = GetReversedDuplicateAnimBlock(*FoundBlock);
132         Записывает в Usage.AnimName значение ReversedBlock->Block.Name
135     Иначе
137       Вызывает UE_LOGF(LogDatasmithVREDImport, Error, "Did not find target of AnimUsage '%ls'!", *Usage.AnimName)
```

<a id="sym-193955"></a>

## FDatasmithVREDClipProcessor::GetReversedDuplicateAnimBlock

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDClipProcessor.cpp, строка 142 · function

```
TSharedPtr<FBlockToAdd> FDatasmithVREDClipProcessor::GetReversedDuplicateAnimBlock(FDatasmithFBXSceneAnimBlock * Block)
```

AST · строки 142–204

```
144 Если (Block == nullptr)
146   Возвращает nullptr
149 Если (TSharedPtr<FBlockToAdd>* FoundReversedBlock = OldBlockToReversed.Find(Block->Name))
151   Возвращает *FoundReversedBlock
154 Объявляет — FDatasmithFBXSceneAnimNode** FoundParent = BlockParents.Find(Block->Name);
155 Если (!FoundParent || !(*FoundParent))
157   Возвращает nullptr
160 Объявляет — TSharedPtr<FBlockToAdd> ReversedBlock = MakeShared<FBlockToAdd>();
161 Записывает в ReversedBlock->Parent значение *FoundParent
164 Объявляет — FString Name = FDatasmithUtils::SanitizeObjectName(Block->Name + TEXT("_Reversed"));
165 Объявляет — FString Suffix = FString();
166 Объявляет — int32 Counter = 0;
167 Цикл с условием — while (AllNames.Contains(Name + Suffix))
169   Записывает в Suffix значение TEXT("_") + FString::FromInt(Counter++)
171 Обновляет Name операцией += с Suffix
173 Записывает в ReversedBlock->Block.Name значение Name
174 Записывает в ReversedBlock->Block.Curves значение Block->Curves
177 Объявляет — float MinStart = FLT_MAX;
178 Объявляет — float MaxEnd = -FLT_MAX;
179 Перебор — for (FDatasmithFBXSceneAnimCurve& Curve : Block->Curves)
181   Перебор — for (FDatasmithFBXSceneAnimPoint& Pt : Curve.Points)
183     Записывает в MinStart значение FMath::Min(MinStart, Pt.Time)
184     Записывает в MaxEnd значение FMath::Max(MaxEnd, Pt.Time)
189 Перебор — for (FDatasmithFBXSceneAnimCurve& Curve : ReversedBlock->Block.Curves)
191   Перебор — for (FDatasmithFBXSceneAnimPoint& Pt : Curve.Points)
193     Записывает в Pt.Time значение MaxEnd - (Pt.Time - MinStart)
196   Вызывает Curve.Points.Sort([](const FDatasmithFBXSceneAnimPoint& A, const FDatasmithFBXSceneAnimPoint& B) { return A.Time < B.Time; })
202 Вызывает OldBlockToReversed.Add(Block->Name, ReversedBlock)
203 Возвращает ReversedBlock
```

<a id="sym-193956"></a>

## FDatasmithVREDClipProcessor::GetReversedDuplicateAnimBlock::__anon3a0056e20102

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDClipProcessor.cpp, строка 197 · function

```
FDatasmithVREDClipProcessor::GetReversedDuplicateAnimBlock::__anon3a0056e20102(const FDatasmithFBXSceneAnimPoint& A, const FDatasmithFBXSceneAnimPoint& B)
```

Лямбда AST · строки 197–199

```
196 Захват лямбды — []
198 Возвращает A.Time < B.Time
```

<a id="sym-193957"></a>

## FDatasmithVREDClipProcessor::FDatasmithVREDClipProcessor

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDClipProcessor.h, строка 17 · function

```
FDatasmithVREDClipProcessor::FDatasmithVREDClipProcessor(TArray<FDatasmithFBXSceneAnimClip> & InClips,TArray<FDatasmithFBXSceneAnimNode> & InAnimNodes)
```

AST · строки 17–20

```
18 Инициализирует — : Clips(InClips) , AnimNodes(InAnimNodes)
20 Пустое тело функции.
```

<a id="sym-193958"></a>

## FDatasmithVREDClipProcessor::Process

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDClipProcessor.h, строка 22 · prototype

```
void FDatasmithVREDClipProcessor::Process()
```

[Разбор связанной реализации](symbols-0194.md#sym-193951)

<a id="sym-193959"></a>

## FDatasmithVREDClipProcessor::BuildMaps

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDClipProcessor.h, строка 26 · prototype

```
void FDatasmithVREDClipProcessor::BuildMaps()
```

[Разбор связанной реализации](symbols-0194.md#sym-193952)

Комментарий исходника

```
Prepare some common datastructures to help reference clips and blocks
```

<a id="sym-193960"></a>

## FDatasmithVREDClipProcessor::RecursivelyRemoveNestedClipDelay

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDClipProcessor.h, строка 33 · prototype

```
void FDatasmithVREDClipProcessor::RecursivelyRemoveNestedClipDelay(FDatasmithFBXSceneAnimClip * Clip,float Delay)
```

[Разбор связанной реализации](symbols-0194.md#sym-193953)

Комментарий исходника

```
VRED has this strange convention where if a top level clip A plays a clip B
starting at t=2s, clip B's contents will, themselves, all start at t=2s. This
is not how the sequencer works (which would play clip B starts at t=0),
so here we remove this "nested clip delay". It is also a lot handier because
clips can't be reused in VRED, but subsequences can be reused in UnrealEditor
```

<a id="sym-193961"></a>

## FDatasmithVREDClipProcessor::RecursivelyPropagateFlippedToBlockUsages

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDClipProcessor.h, строка 34 · prototype

```
void FDatasmithVREDClipProcessor::RecursivelyPropagateFlippedToBlockUsages(FDatasmithFBXSceneAnimClip * Clip,bool bFlipped)
```

[Разбор связанной реализации](symbols-0194.md#sym-193954)

<a id="sym-193962"></a>

## FDatasmithVREDClipProcessor::GetReversedDuplicateAnimBlock

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDClipProcessor.h, строка 38 · prototype

```
TSharedPtr<FBlockToAdd> FDatasmithVREDClipProcessor::GetReversedDuplicateAnimBlock(FDatasmithFBXSceneAnimBlock * Block)
```

[Разбор связанной реализации](symbols-0194.md#sym-193955)

Комментарий исходника

```
Creates an AnimBlock that play as if 'Block' had been played back to front, and adds it to the correct AnimNode.
Will just return an existing one, if it has been created for this Block already
```

<a id="sym-193963"></a>

## FVREDCppVariantGeometryOption::GENERATED_USTRUCT_BODY

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImportData.h, строка 23 · prototype

```
FVREDCppVariantGeometryOption::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-193964"></a>

## FVREDCppVariantCameraOption::GENERATED_USTRUCT_BODY

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImportData.h, строка 38 · prototype

```
FVREDCppVariantCameraOption::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-193965"></a>

## FVREDCppVariantMaterialOption::GENERATED_USTRUCT_BODY

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImportData.h, строка 53 · prototype

```
FVREDCppVariantMaterialOption::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-193966"></a>

## FVREDCppVariantTransformOption::GENERATED_USTRUCT_BODY

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImportData.h, строка 62 · prototype

```
FVREDCppVariantTransformOption::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-193967"></a>

## FVREDCppVariantLightOption::GENERATED_USTRUCT_BODY

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImportData.h, строка 74 · prototype

```
FVREDCppVariantLightOption::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-193968"></a>

## FVREDCppVariantCamera::GENERATED_USTRUCT_BODY

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImportData.h, строка 83 · prototype

```
FVREDCppVariantCamera::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-193969"></a>

## FVREDCppVariantGeometry::GENERATED_USTRUCT_BODY

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImportData.h, строка 92 · prototype

```
FVREDCppVariantGeometry::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-193970"></a>

## FVREDCppVariantSet::GENERATED_USTRUCT_BODY

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImportData.h, строка 104 · prototype

```
FVREDCppVariantSet::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-193971"></a>

## FVREDCppVariantMaterial::GENERATED_USTRUCT_BODY

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImportData.h, строка 125 · prototype

```
FVREDCppVariantMaterial::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-193972"></a>

## FVREDCppVariantTransform::GENERATED_USTRUCT_BODY

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImportData.h, строка 137 · prototype

```
FVREDCppVariantTransform::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-193973"></a>

## FVREDCppVariantLight::GENERATED_USTRUCT_BODY

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImportData.h, строка 149 · prototype

```
FVREDCppVariantLight::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-193974"></a>

## FVREDCppVariant::GENERATED_USTRUCT_BODY

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImportData.h, строка 161 · prototype

```
FVREDCppVariant::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-193975"></a>

## UDatasmithVREDImportOptions::UDatasmithVREDImportOptions

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImportOptions.cpp, строка 10 · function

```
UDatasmithVREDImportOptions::UDatasmithVREDImportOptions(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–18

```
11 Инициализирует — : Super(ObjectInitializer) , bImportMats(true) , bImportVar(true) , bCleanVar(true) , bImportLightInfo(true) , bImportClipInfo(true)
17 Пустое тело функции.
```

<a id="sym-193976"></a>

## VREDImportOptionsImpl::FindBestFile

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImportOptions.cpp, строка 22 · function

```
FString VREDImportOptionsImpl::FindBestFile(const FString & FBXFileWithoutExt,const FString & Extension)
```

AST · строки 22–33

```
24 Объявляет — const FString FBXDirectory = FPaths::GetPath(FBXFileWithoutExt);
26 Объявляет — FString VarPathStr = FPaths::SetExtension(FBXFileWithoutExt, Extension);
27 Если (FPaths::FileExists(VarPathStr))
29   Возвращает VarPathStr
32 Возвращает FString()
```

<a id="sym-193977"></a>

## UDatasmithVREDImportOptions::ResetPaths

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImportOptions.cpp, строка 36 · function

```
void UDatasmithVREDImportOptions::ResetPaths(const FString & InFBXFilename,bool bJustEmptyPaths)
```

AST · строки 36–67

```
39 Объявляет — FString PathNoExt = FPaths::ChangeExtension(FPaths::ChangeExtension(InFBXFilename, ""), "");
41 Если (MatsPath.FilePath.IsEmpty() || !bJustEmptyPaths)
43   Записывает в MatsPath.FilePath значение VREDImportOptionsImpl::FindBestFile(PathNoExt, TEXT("mats"))
45 Если (VarPath.FilePath.IsEmpty() || !bJustEmptyPaths)
47   Записывает в VarPath.FilePath значение VREDImportOptionsImpl::FindBestFile(PathNoExt, TEXT("var"))
49 Если (LightInfoPath.FilePath.IsEmpty() || !bJustEmptyPaths)
51   Записывает в LightInfoPath.FilePath значение VREDImportOptionsImpl::FindBestFile(PathNoExt, TEXT("lights"))
53 Если (ClipInfoPath.FilePath.IsEmpty() || !bJustEmptyPaths)
55   Записывает в ClipInfoPath.FilePath значение VREDImportOptionsImpl::FindBestFile(PathNoExt, TEXT("clips"))
58 Если (TextureDirs.Num() == 0 || !bJustEmptyPaths)
60   Объявляет — FString TexturesDirStr = FPaths::GetPath(PathNoExt) / TEXT("Textures");
61   Если (FPaths::DirectoryExists(TexturesDirStr))
63     Вызывает TextureDirs.SetNum(1)
64     Записывает в TextureDirs[0].Path значение TexturesDirStr
```

<a id="sym-193978"></a>

## UDatasmithVREDImportOptions::ResetPaths

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImportOptions.h, строка 46 · prototype

```
void UDatasmithVREDImportOptions::ResetPaths(const FString & InFBXFilename,bool bJustEmptyPaths=true)
```

[Разбор связанной реализации](symbols-0194.md#sym-193977)

<a id="sym-193979"></a>

## DEFINE_LOG_CATEGORY

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImporter.cpp, строка 30 · prototype

```
DEFINE_LOG_CATEGORY(LogDatasmithVREDImport)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-193980"></a>

## FCombinedAnimBlock::GetStartSeconds

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImporter.cpp, строка 63 · function

```
float FCombinedAnimBlock::GetStartSeconds()
```

AST · строки 63–90

```
65 Объявляет — float MinStartTime = FLT_MAX;
67 Перебор — for (const auto& Pair : NodeNameToBlock)
69   Объявляет — const FString& AnimNodeName = Pair.Key;
70   Объявляет — const FDatasmithFBXSceneAnimBlock* Block = Pair.Value;
72   Перебор — for (const FDatasmithFBXSceneAnimCurve& Curve : Block->Curves)
74     Если (!FMath::IsNearlyEqual(Curve.StartTimeSeconds, FLT_MAX))
76       Записывает в MinStartTime значение FMath::Min(MinStartTime, Curve.StartTimeSeconds)
78     Иначе
80       Объявляет — int32 NumPts = Curve.Points.Num();
81       Если (NumPts > 0)
83         Записывает в MinStartTime значение FMath::Min(MinStartTime, Curve.Points[0].Time)
89 Возвращает MinStartTime
```

<a id="sym-193981"></a>

## FCombinedAnimBlock::GetEndSeconds

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImporter.cpp, строка 93 · function

```
float FCombinedAnimBlock::GetEndSeconds()
```

AST · строки 93–113

```
95 Объявляет — float MaxEndTime = -FLT_MAX;
97 Перебор — for (const auto& Pair : NodeNameToBlock)
99   Объявляет — const FString& AnimNodeName = Pair.Key;
100   Объявляет — const FDatasmithFBXSceneAnimBlock* Block = Pair.Value;
102   Перебор — for (const FDatasmithFBXSceneAnimCurve& Curve : Block->Curves)
104     Объявляет — int32 NumPts = Curve.Points.Num();
105     Если (NumPts > 0)
107       Записывает в MaxEndTime значение FMath::Max(MaxEndTime, Curve.Points[NumPts-1].Time)
112 Возвращает MaxEndTime
```

<a id="sym-193982"></a>

## FAsyncReleaseFbxScene::FAsyncReleaseFbxScene

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImporter.cpp, строка 119 · function

```
FAsyncReleaseFbxScene::FAsyncReleaseFbxScene(UnFbx::FFbxImporter * InFbxImporter)
```

AST · строки 119–122

```
120 Инициализирует — : FbxImporter( InFbxImporter )
121 Пустое тело функции.
```

<a id="sym-193983"></a>

## FAsyncReleaseFbxScene::DoWork

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImporter.cpp, строка 124 · function

```
void FAsyncReleaseFbxScene::DoWork()
```

Передаёт управление FbxImporter->ReleaseScene без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает FbxImporter->ReleaseScene()
```

<a id="sym-193984"></a>

## FAsyncReleaseFbxScene::GetStatId

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImporter.cpp, строка 129 · function

```
TStatId FAsyncReleaseFbxScene::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAsyncReleaseFbxScene, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAsyncReleaseFbxScene, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-193985"></a>

## FDatasmithVREDImporter::FDatasmithVREDImporter

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImporter.cpp, строка 138 · function

```
FDatasmithVREDImporter::FDatasmithVREDImporter(TSharedRef<IDatasmithScene> & OutScene,UDatasmithVREDImportOptions * InOptions)
```

AST · строки 138–143

```
139 Инициализирует — : FDatasmithFBXImporter() , DatasmithScene(OutScene) , ImportOptions(InOptions)
142 Пустое тело функции.
```

<a id="sym-193986"></a>

## FDatasmithVREDImporter::~FDatasmithVREDImporter

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImporter.cpp, строка 145 · function

```
FDatasmithVREDImporter::~FDatasmithVREDImporter()
```

AST · строки 145–147

```
146 Пустое тело функции.
```

<a id="sym-193987"></a>

## FDatasmithVREDImporter::SetImportOptions

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImporter.cpp, строка 149 · function

```
void FDatasmithVREDImporter::SetImportOptions(UDatasmithVREDImportOptions * InOptions)
```

Выполняет присваивание ImportOptions из InOptions. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 149–152

```
151 Записывает в ImportOptions значение InOptions
```

<a id="sym-193988"></a>

## FDatasmithVREDImporter::OpenFile

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImporter.cpp, строка 154 · function

```
bool FDatasmithVREDImporter::OpenFile(const FString & FilePath)
```

AST · строки 154–176

```
158 Вызывает ParseAuxFiles(FilePath)
160 Если (!ParseFbxFile(FilePath))
162   Возвращает false
165 Объявляет — FDatasmithFBXScene::FStats Stats = IntermediateScene->GetStats();
166 Вызывает UE_LOGF(LogDatasmithVREDImport, Log, "Scene %ls has %d nodes, %d geometries, %d meshes, %d materials", *FilePath, Stats.NodeCount, Stats.GeometryCount, Stats.MeshCount, Stats.MaterialCount)
169 Вызывает ProcessScene()
171 Записывает в Stats значение IntermediateScene->GetStats()
172 Вызывает UE_LOGF(LogDatasmithVREDImport, Log, "Processed scene %ls has %d nodes, %d geometries, %d meshes, %d materials", *FilePath, Stats.NodeCount, Stats.GeometryCount, Stats.MeshCount, Stats.MaterialCount)
175 Возвращает true
```

<a id="sym-193989"></a>

## CheckFbxScene

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImporter.cpp, строка 178 · function

```
bool CheckFbxScene(fbxsdk::FbxScene * Scene)
```

AST · строки 178–252

```
197 Объявляет — fbxsdk::FbxNode* VRED2UnrealNode = nullptr;
198 Объявляет — fbxsdk::FbxNode* ExporterVersionNode = nullptr;
199 Объявляет — fbxsdk::FbxNode* VREDVersionNode = nullptr;
201 Записывает в VRED2UnrealNode значение Scene->FindNodeByName("VRED2Unreal")
202 Если (VRED2UnrealNode != nullptr)
204   Объявляет — int32 NodeCount = VRED2UnrealNode->GetChildCount();
205   Если (NodeCount == 1)
207     Записывает в ExporterVersionNode значение VRED2UnrealNode->GetChild(0)
208     Если (ExporterVersionNode != nullptr)
210       Записывает в NodeCount значение ExporterVersionNode->GetChildCount()
211       Если (NodeCount == 1)
213         Записывает в VREDVersionNode значение ExporterVersionNode->GetChild(0)
219 Объявляет — FString VREDVersion;
220 Объявляет — FString ExporterVersion;
222 Если (VREDVersionNode != nullptr)
224   Записывает в VREDVersion значение UTF8_TO_TCHAR(VREDVersionNode->GetName())
225   Вызывает Scene->RemoveNode(VREDVersionNode)
228 Если (ExporterVersionNode != nullptr)
230   Записывает в ExporterVersion значение UTF8_TO_TCHAR(ExporterVersionNode->GetName())
231   Вызывает Scene->RemoveNode(ExporterVersionNode)
234 Если (VRED2UnrealNode != nullptr)
236   Вызывает Scene->RemoveNode(VRED2UnrealNode)
239 Если (ExporterVersion.IsEmpty() || VREDVersion.IsEmpty())
241   Возвращает false
244 Вызывает UE_LOGF(LogDatasmithVREDImport, Log, "Scene was exported from VRED version '%ls', with DatasmithExporter plugin version '%ls'", *VREDVersion, *ExporterVersion)
246 Если (ExporterVersion != MATCHING_EXPORTER_VERSION)
248   Вызывает UE_LOGF(LogDatasmithVREDImport, Warning, "Imported data may be innacurate! For the best results, please re-export the scene from VRED with version '%ls' of the DatasmithExporter plugin!", MATCHING_EXPORTER_VERSION)
251 Возвращает true
```

<a id="sym-193990"></a>

## CleanImportedVariants

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImporter.cpp, строка 256 · function

```
void CleanImportedVariants(TArray<FVREDCppVariant> & VariantSwitches,const FDatasmithFBXScene * VREDScene)
```

AST · строки 256–476

```
259 Объявляет — TSet<FString> NodeNames;
260 Вызывает FDatasmithFBXSceneNode::Traverse(VREDScene->RootNode, [&](const TSharedPtr<FDatasmithFBXSceneNode>& Node) { NodeNames.Add(Node->OriginalName); // OriginalName will become our NameID })
264 Объявляет — TSet<FString> MaterialNames;
265 Перебор — for (const TSharedPtr<FDatasmithFBXSceneMaterial>& Mat : VREDScene->Materials)
267   Вызывает MaterialNames.Add(Mat->Name)
270 Вызывает UE_LOGF(LogDatasmithVREDImport, Log, "Attempting to remove invalid or empty variants, variant sets and variant set references. This step can be disabled on the import options menu.")
273 Цикл — for (int32 VarIndex = VariantSwitches.Num() - 1; VarIndex >= 0; VarIndex--)
275   Объявляет — FVREDCppVariant& Var = VariantSwitches[VarIndex];
276   Объявляет — FString& VarName = Var.Name;
278   Выбор ветви — switch (Var.Type)
280     Ветка EVREDCppVariantType::Camera
282       Вызывает UE_LOGF(LogDatasmithVREDImport, Log, "Removed camera variant %ls", *Var.Name)
283       Вызывает VariantSwitches.RemoveAt(VarIndex)
284       Выходит из ближайшего цикла или switch — break;
286     Ветка EVREDCppVariantType::Geometry
288       Объявляет — FVREDCppVariantGeometry& Geom = Var.Geometry;
291       Цикл — for (int32 OptionIndex = Geom.Options.Num() - 1; OptionIndex >= 0; OptionIndex--)
293         Объявляет — FVREDCppVariantGeometryOption& Option = Geom.Options[OptionIndex];
295         Вызывает Option.HiddenMeshes.RemoveAll([&NodeNames](FString& HiddenMeshName) { return !NodeNames.Contains(HiddenMeshName); })
299         Вызывает Option.VisibleMeshes.RemoveAll([&NodeNames](FString& HiddenMeshName) { return !NodeNames.Contains(HiddenMeshName); })
304         Если (Option.HiddenMeshes.Num() + Option.VisibleMeshes.Num() == 0)
306           Вызывает UE_LOGF(LogDatasmithVREDImport, Log, "Removed option %ls from geometry variant %ls", *Option.Name, *VarName)
307           Вызывает Geom.Options.RemoveAt(OptionIndex)
312       Вызывает Geom.TargetNodes.RemoveAll([&NodeNames](FString& TargetNodeName) { return !NodeNames.Contains(TargetNodeName); })
318       Если (Geom.TargetNodes.Num() + Geom.Options.Num() == 0)
320         Вызывает UE_LOGF(LogDatasmithVREDImport, Log, "Removed geometry variant %ls", *VarName)
321         Вызывает VariantSwitches.RemoveAt(VarIndex)
323       Выходит из ближайшего цикла или switch — break;
325     Ветка EVREDCppVariantType::Light
327       Объявляет — FVREDCppVariantLight& Light = Var.Light;
328       Вызывает Light.TargetNodes.RemoveAll([&NodeNames](FString& TargetNodeName) { return !NodeNames.Contains(TargetNodeName); })
333       Если (Light.TargetNodes.Num() == 0)
335         Вызывает UE_LOGF(LogDatasmithVREDImport, Log, "Removed light variant %ls", *VarName)
336         Вызывает VariantSwitches.RemoveAt(VarIndex)
338       Выходит из ближайшего цикла или switch — break;
340     Ветка EVREDCppVariantType::Material
342       Объявляет — FVREDCppVariantMaterial& Mat = Var.Material;
343       Вызывает Mat.Options.RemoveAll([&MaterialNames, &VarName](FVREDCppVariantMaterialOption& Option) { if (!MaterialNames.Contains(Option.Name)) { UE_LOGF(LogDatasmithVREDImport, Log, "Removed option %ls from material variant %ls", *Option.Name, *VarName); return true; } return false; })
353       Вызывает Mat.TargetNodes.RemoveAll([&NodeNames](FString& TargetNodeName) { return !NodeNames.Contains(TargetNodeName); })
358       Если (Mat.Options.Num() == 0 || Mat.TargetNodes.Num() == 0)
360         Вызывает UE_LOGF(LogDatasmithVREDImport, Log, "Removed material variant %ls", *VarName)
361         Вызывает VariantSwitches.RemoveAt(VarIndex)
363       Выходит из ближайшего цикла или switch — break;
365     Ветка EVREDCppVariantType::Transform
367       Объявляет — FVREDCppVariantTransform& Trans = Var.Transform;
368       Вызывает Trans.TargetNodes.RemoveAll([&NodeNames](FString& TargetNodeName) { return !NodeNames.Contains(TargetNodeName); })
373       Если (Trans.Options.Num() == 0 || Trans.TargetNodes.Num() == 0)
375         Вызывает UE_LOGF(LogDatasmithVREDImport, Log, "Removed transform variant %ls", *VarName)
376         Вызывает VariantSwitches.RemoveAt(VarIndex)
378       Выходит из ближайшего цикла или switch — break;
380     Ветка EVREDCppVariantType::VariantSet
381       Выходит из ближайшего цикла или switch — break;
382     Ветка EVREDCppVariantType::Unsupported
383     Ветка default
384       Вызывает VariantSwitches.RemoveAt(VarIndex)
385       Выходит из ближайшего цикла или switch — break;
390 Цикл — for (int32 VarIndex = VariantSwitches.Num() - 1; VarIndex >= 0; VarIndex--)
392   Объявляет — FVREDCppVariant& Var = VariantSwitches[VarIndex];
393   Объявляет — FString& VarName = Var.Name;
394   Если (Var.Type != EVREDCppVariantType::VariantSet)
396     Переходит к следующей итерации — continue;
399   Объявляет — FVREDCppVariantSet& VarSet = Var.VariantSet;
401   Цикл — for (int32 OptionIndex = VarSet.TargetVariantNames.Num() - 1; OptionIndex >= 0; OptionIndex--)
403     Объявляет — FString& TargetVariantName = VarSet.TargetVariantNames[OptionIndex];
404     Объявляет — FString& ChosenOptionName = VarSet.ChosenOptions[OptionIndex];
405     Объявляет — bool bValidOption = true;
407     Объявляет — FVREDCppVariant* TargetVarPtr = VariantSwitches.FindByPredicate([&TargetVariantName](const FVREDCppVariant& Var) { return Var.Name == TargetVariantName; });
413     Если (TargetVarPtr)
415       Объявляет — FVREDCppVariant TargetVar = *TargetVarPtr;
418       Выбор ветви — switch (TargetVar.Type)
420         Ветка EVREDCppVariantType::Camera
421           Записывает в bValidOption значение TargetVar.Camera.Options.ContainsByPredicate([&ChosenOptionName](const FVREDCppVariantCameraOption& Option) { return Option.Name == ChosenOptionName; })
425           Выходит из ближайшего цикла или switch — break;
426         Ветка EVREDCppVariantType::Geometry
427           Записывает в bValidOption значение TargetVar.Geometry.Options.ContainsByPredicate([&ChosenOptionName](const FVREDCppVariantGeometryOption& Option) { return Option.Name == ChosenOptionName; })
431           Выходит из ближайшего цикла или switch — break;
432         Ветка EVREDCppVariantType::Light
433           Записывает в bValidOption значение (ChosenOptionName == TEXT("!Enable") || ChosenOptionName == TEXT("!Disable"))
434           Выходит из ближайшего цикла или switch — break;
435         Ветка EVREDCppVariantType::Material
436           Записывает в bValidOption значение TargetVar.Material.Options.ContainsByPredicate([&ChosenOptionName](const FVREDCppVariantMaterialOption& Option) { return Option.Name == ChosenOptionName; })
440           Выходит из ближайшего цикла или switch — break;
441         Ветка EVREDCppVariantType::Transform
442           Записывает в bValidOption значение TargetVar.Transform.Options.ContainsByPredicate([&ChosenOptionName](const FVREDCppVariantTransformOption& Option) { return Option.Name == ChosenOptionName; })
446           Выходит из ближайшего цикла или switch — break;
447         Ветка EVREDCppVariantType::Unsupported
448           Записывает в bValidOption значение false
449           Выходит из ближайшего цикла или switch — break;
450         Ветка EVREDCppVariantType::VariantSet
451           Записывает в bValidOption значение false
452           Выходит из ближайшего цикла или switch — break;
453         Ветка default
454           Записывает в bValidOption значение false
455           Выходит из ближайшего цикла или switch — break;
458     Иначе
460       Записывает в bValidOption значение false
463     Если (!bValidOption)
465       Вызывает UE_LOGF(LogDatasmithVREDImport, Log, "Removed reference to variant %ls with chosen option %ls from variant set %ls", *TargetVariantName, *ChosenOptionName, *Var.Name)
466       Вызывает VarSet.TargetVariantNames.RemoveAt(OptionIndex)
467       Вызывает VarSet.ChosenOptions.RemoveAt(OptionIndex)
471   Если (VarSet.ChosenOptions.Num() == 0 || VarSet.TargetVariantNames.Num() == 0)
473     Вызывает VariantSwitches.RemoveAt(VarIndex)
```

<a id="sym-193991"></a>

## CleanImportedVariants::__anon40a65c6c0102

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImporter.cpp, строка 261 · function

```
CleanImportedVariants::__anon40a65c6c0102(const TSharedPtr<FDatasmithFBXSceneNode>& Node)
```

Лямбда AST · строки 261–263

```
260 Захват лямбды — [&]
262 Вызывает NodeNames.Add(Node->OriginalName)
```

<a id="sym-193992"></a>

## CleanImportedVariants::__anon40a65c6c0202

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImporter.cpp, строка 296 · function

```
CleanImportedVariants::__anon40a65c6c0202(FString& HiddenMeshName)
```

Лямбда AST · строки 296–298

```
295 Захват лямбды — [&NodeNames]
297 Возвращает !NodeNames.Contains(HiddenMeshName)
```

<a id="sym-193993"></a>

## CleanImportedVariants::__anon40a65c6c0302

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImporter.cpp, строка 300 · function

```
CleanImportedVariants::__anon40a65c6c0302(FString& HiddenMeshName)
```

Лямбда AST · строки 300–302

```
299 Захват лямбды — [&NodeNames]
301 Возвращает !NodeNames.Contains(HiddenMeshName)
```

<a id="sym-193994"></a>

## CleanImportedVariants::__anon40a65c6c0402

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImporter.cpp, строка 313 · function

```
CleanImportedVariants::__anon40a65c6c0402(FString& TargetNodeName)
```

Лямбда AST · строки 313–315

```
312 Захват лямбды — [&NodeNames]
314 Возвращает !NodeNames.Contains(TargetNodeName)
```

<a id="sym-193995"></a>

## CleanImportedVariants::__anon40a65c6c0502

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImporter.cpp, строка 329 · function

```
CleanImportedVariants::__anon40a65c6c0502(FString& TargetNodeName)
```

Лямбда AST · строки 329–331

```
328 Захват лямбды — [&NodeNames]
330 Возвращает !NodeNames.Contains(TargetNodeName)
```

<a id="sym-193996"></a>

## CleanImportedVariants::__anon40a65c6c0602

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImporter.cpp, строка 344 · function

```
CleanImportedVariants::__anon40a65c6c0602(FVREDCppVariantMaterialOption& Option)
```

Лямбда AST · строки 344–351

```
343 Захват лямбды — [&MaterialNames, &VarName]
345 Если (!MaterialNames.Contains(Option.Name))
347   Вызывает UE_LOGF(LogDatasmithVREDImport, Log, "Removed option %ls from material variant %ls", *Option.Name, *VarName)
348   Возвращает true
350 Возвращает false
```

<a id="sym-193997"></a>

## CleanImportedVariants::__anon40a65c6c0702

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImporter.cpp, строка 354 · function

```
CleanImportedVariants::__anon40a65c6c0702(FString& TargetNodeName)
```

Лямбда AST · строки 354–356

```
353 Захват лямбды — [&NodeNames]
355 Возвращает !NodeNames.Contains(TargetNodeName)
```

<a id="sym-193998"></a>

## CleanImportedVariants::__anon40a65c6c0802

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImporter.cpp, строка 369 · function

```
CleanImportedVariants::__anon40a65c6c0802(FString& TargetNodeName)
```

Лямбда AST · строки 369–371

```
368 Захват лямбды — [&NodeNames]
370 Возвращает !NodeNames.Contains(TargetNodeName)
```

<a id="sym-193999"></a>

## CleanImportedVariants::__anon40a65c6c0902

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImporter.cpp, строка 408 · function

```
CleanImportedVariants::__anon40a65c6c0902(const FVREDCppVariant& Var)
```

Лямбда AST · строки 408–410

```
407 Захват лямбды — [&TargetVariantName]
409 Возвращает Var.Name == TargetVariantName
```

<a id="sym-194000"></a>

## CleanImportedVariants::__anon40a65c6c0a02

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/Private/DatasmithVREDImporter.cpp, строка 422 · function

```
CleanImportedVariants::__anon40a65c6c0a02(const FVREDCppVariantCameraOption& Option)
```

Лямбда AST · строки 422–424

```
421 Захват лямбды — [&ChosenOptionName]
423 Возвращает Option.Name == ChosenOptionName
```

