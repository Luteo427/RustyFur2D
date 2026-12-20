# Записи 196001–197000

[По модулям](README.md) · [Предыдущий том](symbols-0196.md) · [Следующий том](symbols-0198.md)

<a id="sym-196001"></a>

## FDatasmithImporterUtils::StaticDuplicateObject

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 218 · prototype

```
UObject * FDatasmithImporterUtils::StaticDuplicateObject(UObject * SourceObject,UObject * Outer,const FName Name=NAME_None)
```

[Разбор связанной реализации](symbols-0196.md#sym-195312)

Комментарий исходника

```
Convenience function duplicating an object specifically optimized for datasmith use cases

@param SourceObject the object being copied
@param Outer the outer to use for the object
@param Name the optional name of the object

@return the copied object or null if it failed for some reason
```

<a id="sym-196002"></a>

## FDatasmithImporterUtils::DuplicateStaticMesh

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 231 · prototype

```
UStaticMesh * FDatasmithImporterUtils::DuplicateStaticMesh(UStaticMesh * SourceStaticMesh,UObject * Outer,const FName Name=NAME_None,bool bIgnoreBulkData=false)
```

[Разбор связанной реализации](symbols-0196.md#sym-195313)

Комментарий исходника

```
Specialization of the duplication of a StaticMesh object specifically optimized for datasmith use case.
This operation invalidate the duplicated SourceStaticMesh and mark it as PendingKill, unless bIgnoreBulkData is True.

@param SourceStaticMesh	the UStaticMesh being copied
@param Outer				the outer to use for the object
@param Name				the optional name of the object
@param bIgnoreBulkData	if True, the SourceStaticMesh's SourceModels BulkDatas won't be copied and SourceStaticMesh will stay valid after the operation.

@return the copied StaticMesh or null if it failed for some reason
```

<a id="sym-196003"></a>

## FDatasmithImporterUtils::DuplicateObject

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 234 · function

```
T * FDatasmithImporterUtils::DuplicateObject(T * SourceObject,UObject * Outer,const FName Name=NAME_None)
```

AST · строки 234–237

```
236 Возвращает (T*)FDatasmithImporterUtils::StaticDuplicateObject(SourceObject, Outer, Name)
```

<a id="sym-196004"></a>

## FDatasmithImporterUtils::CreatePlmXmlSceneFromCADFiles

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 239 · prototype

```
bool FDatasmithImporterUtils::CreatePlmXmlSceneFromCADFiles(FString PlmXmlFileName,const TSet<FString> & FilesToProcess,TArray<FString> & FilesNotProcessed)
```

[Разбор связанной реализации](symbols-0196.md#sym-195320)

<a id="sym-196005"></a>

## FDatasmithFindAssetTypeHelper::GetImportedAssetsMap

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 250 · function

```
const TMap<TSharedRef<IDatasmithMeshElement>,UStaticMesh * > & FDatasmithFindAssetTypeHelper::GetImportedAssetsMap(const FDatasmithAssetsImportContext & AssetsContext)
```

Границы Ctags · строки 250–253

```
252 Возвращает ObjectPtrDecay(AssetsContext.GetParentContext().ImportedStaticMeshes)
```

<a id="sym-196006"></a>

## FDatasmithFindAssetTypeHelper::GetFinalPackage

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 255 · function

```
UPackage * FDatasmithFindAssetTypeHelper::GetFinalPackage(const FDatasmithAssetsImportContext & AssetsContext)
```

Возвращает результат AssetsContext.StaticMeshesFinalPackage.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает AssetsContext.StaticMeshesFinalPackage.Get()
```

<a id="sym-196007"></a>

## FDatasmithFindAssetTypeHelper::GetAssetsMap

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 260 · function

```
const TMap<FName,TSoftObjectPtr<UStaticMesh>> * FDatasmithFindAssetTypeHelper::GetAssetsMap(const UDatasmithScene * SceneAsset)
```

AST · строки 260–263

```
262 Возвращает SceneAsset ? &SceneAsset->StaticMeshes : nullptr
```

<a id="sym-196008"></a>

## FDatasmithFindAssetTypeHelper::GetImportedElementByName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 265 · function

```
const TSharedRef<IDatasmithMeshElement> * FDatasmithFindAssetTypeHelper::GetImportedElementByName(const FDatasmithAssetsImportContext & AssetsContext,const TCHAR * ObjectPathName)
```

AST · строки 265–268

```
267 Возвращает AssetsContext.GetParentContext().ImportedStaticMeshesByName.Find(ObjectPathName)
```

<a id="sym-196009"></a>

## FDatasmithFindAssetTypeHelper::GetImportedAssetsMap

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 274 · function

```
const TMap<TSharedRef<IDatasmithTextureElement>,UE::Interchange::FAssetImportResultRef> & FDatasmithFindAssetTypeHelper::GetImportedAssetsMap(const FDatasmithAssetsImportContext & AssetsContext)
```

Границы Ctags · строки 274–277

```
276 Возвращает AssetsContext.GetParentContext().ImportedTextures
```

<a id="sym-196010"></a>

## FDatasmithFindAssetTypeHelper::GetFinalPackage

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 279 · function

```
UPackage * FDatasmithFindAssetTypeHelper::GetFinalPackage(const FDatasmithAssetsImportContext & AssetsContext)
```

Возвращает результат AssetsContext.TexturesFinalPackage.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает AssetsContext.TexturesFinalPackage.Get()
```

<a id="sym-196011"></a>

## FDatasmithFindAssetTypeHelper::GetAssetsMap

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 284 · function

```
const TMap<FName,TSoftObjectPtr<UTexture>> * FDatasmithFindAssetTypeHelper::GetAssetsMap(const UDatasmithScene * SceneAsset)
```

AST · строки 284–287

```
286 Возвращает SceneAsset ? &SceneAsset->Textures : nullptr
```

<a id="sym-196012"></a>

## FDatasmithFindAssetTypeHelper::GetImportedElementByName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 289 · function

```
const TSharedRef<IDatasmithTextureElement> * FDatasmithFindAssetTypeHelper::GetImportedElementByName(const FDatasmithAssetsImportContext & AssetsContext,const TCHAR * ObjectPathName)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 289–292

```
291 Возвращает nullptr
```

<a id="sym-196013"></a>

## FDatasmithFindAssetTypeHelper::GetImportedAssetsMap

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 298 · function

```
const TMap<TSharedRef<IDatasmithBaseMaterialElement>,UMaterialFunction * > & FDatasmithFindAssetTypeHelper::GetImportedAssetsMap(const FDatasmithAssetsImportContext & AssetsContext)
```

Границы Ctags · строки 298–301

```
300 Возвращает AssetsContext.GetParentContext().ImportedMaterialFunctions
```

<a id="sym-196014"></a>

## FDatasmithFindAssetTypeHelper::GetFinalPackage

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 303 · function

```
UPackage * FDatasmithFindAssetTypeHelper::GetFinalPackage(const FDatasmithAssetsImportContext & AssetsContext)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 303–306

```
305 Возвращает nullptr
```

<a id="sym-196015"></a>

## FDatasmithFindAssetTypeHelper::GetAssetsMap

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 308 · function

```
const TMap<FName,TSoftObjectPtr<UMaterialFunction>> * FDatasmithFindAssetTypeHelper::GetAssetsMap(const UDatasmithScene * SceneAsset)
```

AST · строки 308–311

```
310 Возвращает SceneAsset ? &SceneAsset->MaterialFunctions : nullptr
```

<a id="sym-196016"></a>

## FDatasmithFindAssetTypeHelper::GetImportedElementByName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 313 · function

```
const TSharedRef<IDatasmithBaseMaterialElement> * FDatasmithFindAssetTypeHelper::GetImportedElementByName(const FDatasmithAssetsImportContext & AssetsContext,const TCHAR * ObjectPathName)
```

AST · строки 313–316

```
315 Возвращает AssetsContext.GetParentContext().ImportedMaterialFunctionsByName.Find(ObjectPathName)
```

<a id="sym-196017"></a>

## FDatasmithFindAssetTypeHelper::GetImportedAssetsMap

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 322 · function

```
const TMap<TSharedRef<IDatasmithBaseMaterialElement>,UMaterialInterface * > & FDatasmithFindAssetTypeHelper::GetImportedAssetsMap(const FDatasmithAssetsImportContext & AssetsContext)
```

Границы Ctags · строки 322–325

```
324 Возвращает ObjectPtrDecay(AssetsContext.GetParentContext().ImportedMaterials)
```

<a id="sym-196018"></a>

## FDatasmithFindAssetTypeHelper::GetFinalPackage

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 327 · function

```
UPackage * FDatasmithFindAssetTypeHelper::GetFinalPackage(const FDatasmithAssetsImportContext & AssetsContext)
```

Возвращает результат AssetsContext.MaterialsFinalPackage.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–330

```
329 Возвращает AssetsContext.MaterialsFinalPackage.Get()
```

<a id="sym-196019"></a>

## FDatasmithFindAssetTypeHelper::GetAssetsMap

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 332 · function

```
const TMap<FName,TSoftObjectPtr<UMaterialInterface>> * FDatasmithFindAssetTypeHelper::GetAssetsMap(const UDatasmithScene * SceneAsset)
```

AST · строки 332–335

```
334 Возвращает SceneAsset ? &SceneAsset->Materials : nullptr
```

<a id="sym-196020"></a>

## FDatasmithFindAssetTypeHelper::GetImportedElementByName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 337 · function

```
const TSharedRef<IDatasmithBaseMaterialElement> * FDatasmithFindAssetTypeHelper::GetImportedElementByName(const FDatasmithAssetsImportContext & AssetsContext,const TCHAR * ObjectPathName)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 337–340

```
339 Возвращает nullptr
```

<a id="sym-196021"></a>

## FDatasmithFindAssetTypeHelper::GetImportPackage

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 346 · function

```
UPackage * FDatasmithFindAssetTypeHelper::GetImportPackage(const FDatasmithAssetsImportContext & AssetsContext)
```

Возвращает результат AssetsContext.LevelSequencesImportPackage.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–349

```
348 Возвращает AssetsContext.LevelSequencesImportPackage.Get()
```

<a id="sym-196022"></a>

## FDatasmithFindAssetTypeHelper::GetFinalPackage

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 351 · function

```
UPackage * FDatasmithFindAssetTypeHelper::GetFinalPackage(const FDatasmithAssetsImportContext & AssetsContext)
```

Возвращает результат AssetsContext.LevelSequencesFinalPackage.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–354

```
353 Возвращает AssetsContext.LevelSequencesFinalPackage.Get()
```

<a id="sym-196023"></a>

## FDatasmithFindAssetTypeHelper::GetAssetsMap

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 356 · function

```
const TMap<FName,TSoftObjectPtr<ULevelSequence>> * FDatasmithFindAssetTypeHelper::GetAssetsMap(const UDatasmithScene * SceneAsset)
```

AST · строки 356–359

```
358 Возвращает SceneAsset ? &SceneAsset->LevelSequences : nullptr
```

<a id="sym-196024"></a>

## FDatasmithFindAssetTypeHelper::GetImportPackage

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 365 · function

```
UPackage * FDatasmithFindAssetTypeHelper::GetImportPackage(const FDatasmithAssetsImportContext & AssetsContext)
```

Возвращает результат AssetsContext.LevelVariantSetsImportPackage.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 365–368

```
367 Возвращает AssetsContext.LevelVariantSetsImportPackage.Get()
```

<a id="sym-196025"></a>

## FDatasmithFindAssetTypeHelper::GetFinalPackage

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 370 · function

```
UPackage * FDatasmithFindAssetTypeHelper::GetFinalPackage(const FDatasmithAssetsImportContext & AssetsContext)
```

Возвращает результат AssetsContext.LevelVariantSetsFinalPackage.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–373

```
372 Возвращает AssetsContext.LevelVariantSetsFinalPackage.Get()
```

<a id="sym-196026"></a>

## FDatasmithFindAssetTypeHelper::GetAssetsMap

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 375 · function

```
const TMap<FName,TSoftObjectPtr<ULevelVariantSets>> * FDatasmithFindAssetTypeHelper::GetAssetsMap(const UDatasmithScene * SceneAsset)
```

AST · строки 375–378

```
377 Возвращает SceneAsset ? &SceneAsset->LevelVariantSets : nullptr
```

<a id="sym-196027"></a>

## FDatasmithImporterUtils::FindAsset

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 382 · function

```
ObjectType * FDatasmithImporterUtils::FindAsset(const FDatasmithAssetsImportContext & AssetsContext,const TCHAR * ObjectPathName)
```

AST · строки 382–432

```
384 Если ( FCString::Strlen( ObjectPathName ) <= 0 )
386   Возвращает nullptr
389 Если ( FPaths::IsRelative( ObjectPathName ) )
391   Объявляет — const auto& ImportedElement = FDatasmithFindAssetTypeHelper< ObjectType >::GetImportedElementByName( AssetsContext, ObjectPathName );
392   Объявляет — const auto& ImportedAssetsMap = FDatasmithFindAssetTypeHelper< ObjectType >::GetImportedAssetsMap( AssetsContext );
394   Если (ImportedElement)
396     Объявляет — auto Result = ImportedAssetsMap.Find(*ImportedElement);
397     Если (Result)
399       Возвращает *Result
402   Иначе
404     Перебор — for ( const auto& ImportedAssetPair : ImportedAssetsMap )
406       Если ( FCString::Stricmp( ImportedAssetPair.Key->GetName(), ObjectPathName ) == 0 )
408         Возвращает ImportedAssetPair.Value
414   Объявляет — const auto* AssetsMap = FDatasmithFindAssetTypeHelper< ObjectType >::GetAssetsMap( AssetsContext.GetParentContext().SceneAsset );
417   Если ( AssetsMap && AssetsMap->Contains( ObjectPathName ) )
419     Возвращает (*AssetsMap)[ FName( ObjectPathName ) ].LoadSynchronous()
421   Иначе
423     Объявляет — UPackage* FinalPackage = FDatasmithFindAssetTypeHelper< ObjectType >::GetFinalPackage( AssetsContext );
424     Возвращает FindObject< ObjectType >( FinalPackage, ObjectPathName )
428 Иначе
430   Возвращает FindObject< ObjectType >( nullptr, ObjectPathName )
```

<a id="sym-196028"></a>

## FDatasmithImporterUtils::FindAsset

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 435 · function

```
UTexture * FDatasmithImporterUtils::FindAsset(const FDatasmithAssetsImportContext & AssetsContext,const TCHAR * ObjectPathName)
```

Границы Ctags · строки 435–490

```
437 Если ( FCString::Strlen( ObjectPathName ) <= 0 )
439   Возвращает nullptr
442 Если ( FPaths::IsRelative( ObjectPathName ) )
444   Объявляет — const TSharedRef< IDatasmithTextureElement >* ImportedElement = FDatasmithFindAssetTypeHelper< UTexture >::GetImportedElementByName( AssetsContext, ObjectPathName );
445   Объявляет — const TMap< TSharedRef< IDatasmithTextureElement >, UE::Interchange::FAssetImportResultRef >& ImportedAssetsMap = FDatasmithFindAssetTypeHelper< UTexture >::GetImportedAssetsMap( AssetsContext );
447   Если (ImportedElement)
449     Объявляет — UE::Interchange::FAssetImportResultRef* Result = const_cast<UE::Interchange::FAssetImportResultRef* >( ImportedAssetsMap.Find(*ImportedElement) );
450     Вызывает ensure(Result)
451     Если (Result)
453       Вызывает (*Result)->WaitUntilDone()
454       Возвращает Cast< UTexture >( (*Result)->GetFirstAssetOfClass( UTexture::StaticClass() ) )
457   Иначе
459     Перебор — for ( const TPair< TSharedRef< IDatasmithTextureElement >, UE::Interchange::FAssetImportResultRef >& ImportedAssetPair : ImportedAssetsMap )
461       Если ( FCString::Stricmp( ImportedAssetPair.Key->GetName(), ObjectPathName ) == 0 )
463         Объявляет — UE::Interchange::FAssetImportResultRef& Result = const_cast<UE::Interchange::FAssetImportResultRef& >( ImportedAssetPair.Value );
464         Вызывает Result->WaitUntilDone()
466         Возвращает Cast< UTexture >( Result->GetFirstAssetOfClass( UTexture::StaticClass() ) )
472   Объявляет — const TMap< FName, TSoftObjectPtr< UTexture > >* AssetsMap = FDatasmithFindAssetTypeHelper< UTexture >::GetAssetsMap( AssetsContext.ParentContext->SceneAsset );
475   Если ( AssetsMap && AssetsMap->Contains( ObjectPathName ) )
477     Возвращает (*AssetsMap)[ FName( ObjectPathName ) ].LoadSynchronous()
479   Иначе
481     Объявляет — UPackage* FinalPackage = FDatasmithFindAssetTypeHelper< UTexture >::GetFinalPackage( AssetsContext );
482     Возвращает FindObject< UTexture >( FinalPackage, ObjectPathName )
486 Иначе
488   Возвращает FindObject< UTexture >( nullptr, ObjectPathName )
```

<a id="sym-196029"></a>

## FDatasmithImporterUtils::FindObject

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 493 · function

```
ObjectType * FDatasmithImporterUtils::FindObject(const UPackage * ParentPackage,const FString & ObjectName)
```

AST · строки 493–538

```
495 Если ( ObjectName.Len() <= 0 )
497   Возвращает nullptr
500 Объявляет — FString PathName = ObjectName;
501 Если ( FPaths::IsRelative( PathName ) && ParentPackage )
503   Записывает в PathName значение FPaths::Combine( ParentPackage->GetPathName(), ObjectName )
506 Объявляет — FSoftObjectPath ObjectPath( PathName );
509 Объявляет — FString LongPackageName = ObjectPath.GetAssetName().IsEmpty() ? ObjectPath.ToString() : ObjectPath.GetLongPackageName();
512 Объявляет — UPackage* Package = FindPackage( nullptr, *LongPackageName );
515 Если ( !Package && FPackageName::DoesPackageExist( LongPackageName ) )
517   Записывает в Package значение LoadPackage( nullptr, *LongPackageName, LOAD_None )
520 Объявляет — ObjectType* Object = nullptr;
522 Если ( Package )
524   Вызывает Package->FullyLoad()
526   Записывает в Object значение static_cast< ObjectType* >( FindObjectWithOuter( Package, ObjectType::StaticClass(), FName( *ObjectPath.GetAssetName() ) ) )
531   Если ( !Object )
533     Записывает в Object значение Cast<ObjectType>( ObjectPath.TryLoad() )
537 Возвращает Object
```

<a id="sym-196030"></a>

## FDatasmithImporterUtils::CanCreateAsset

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 541 · function

```
bool FDatasmithImporterUtils::CanCreateAsset(const UPackage * Package,const FString & AssetName,FText & OutFailReason)
```

AST · строки 541–545

```
543 Объявляет — FString ObjectPath = FPaths::Combine( Package->GetPathName(), AssetName ).AppendChar(L'.').Append(AssetName);
544 Возвращает CanCreateAsset( ObjectPath, ObjectType::StaticClass(), OutFailReason )
```

<a id="sym-196031"></a>

## FDatasmithTextureResize::Initialize

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithTextureResize.h, строка 16 · prototype

```
void FDatasmithTextureResize::Initialize()
```

[Разбор связанной реализации](symbols-0196.md#sym-195337)

Комментарий исходника

```
Must be called from the main thread before doing any parallel work.
```

<a id="sym-196032"></a>

## FDatasmithTextureResize::IsSupportedTextureExtension

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithTextureResize.h, строка 22 · prototype

```
bool FDatasmithTextureResize::IsSupportedTextureExtension(const FString & Extension)
```

[Разбор связанной реализации](symbols-0196.md#sym-195336)

Комментарий исходника

```
Returns true if image extension is supported by Unreal Engine
IMPORTANT: Extension is expected with the starting dot
```

<a id="sym-196033"></a>

## FDatasmithTextureResize::GetBestTextureExtension

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithTextureResize.h, строка 28 · prototype

```
bool FDatasmithTextureResize::GetBestTextureExtension(const TCHAR * Source,FString & Extension)
```

[Разбор связанной реализации](symbols-0196.md#sym-195338)

Комментарий исходника

```
Returns true if image extension is supported by Unreal Engine or image can be converted to a supported format
IMPORTANT: Extension is expected with the starting dot
```

<a id="sym-196034"></a>

## FDatasmithTextureResize::ResizeTexture

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithTextureResize.h, строка 37 · prototype

```
EDSTextureUtilsError FDatasmithTextureResize::ResizeTexture(const TCHAR * Source,const TCHAR * Destination,EDSResizeTextureMode Mode,uint32 MaxSize,bool bGenerateNormalMap)
```

[Разбор связанной реализации](symbols-0196.md#sym-195339)

Комментарий исходника

```
Resizes texture according to resizing method
@param Source				The source file of the texture to resize
@param Destination			The path where to save the resized texture file
@param Mode					The resize mode
@param bGenerateNormalMap	Generate or not the normal map
```

<a id="sym-196035"></a>

## FDatasmithNativeTranslator::ResolveFilePath

Plugins/Enterprise/DatasmithImporter/Source/DatasmithNativeTranslator/Private/DatasmithNativeTranslator.cpp, строка 16 · function

```
FString FDatasmithNativeTranslator::ResolveFilePath(const FString & FilePath,const TArray<FString> & ResourcePaths)
```

AST · строки 16–35

```
18 Если (FPaths::IsRelative(FilePath) && !FPaths::FileExists(FilePath))
20   Перебор — for (const FString& ResourcePath : ResourcePaths)
22     Если (ResourcePath.IsEmpty())
24       Переходит к следующей итерации — continue;
27     Объявляет — FString NewFilePath = ResourcePath / FilePath;
28     Если (FPaths::FileExists(NewFilePath))
30       Возвращает NewFilePath
34 Возвращает FilePath
```

<a id="sym-196036"></a>

## FDatasmithNativeTranslator::ResolveSceneFilePaths

Plugins/Enterprise/DatasmithImporter/Source/DatasmithNativeTranslator/Private/DatasmithNativeTranslator.cpp, строка 37 · function

```
void FDatasmithNativeTranslator::ResolveSceneFilePaths(TSharedRef<IDatasmithScene> Scene,const TArray<FString> & ResourcePaths)
```

AST с фрагментами · строки 37–95

```
39 Цикл — for (int32 Index = 0; Index < Scene->GetMeshesCount(); ++Index)
41   Объявляет — const TSharedPtr<IDatasmithMeshElement>& Mesh = Scene->GetMesh(Index);
42   Объявляет — const TCHAR* Path = Mesh->GetFile();
43   Вызывает Mesh->SetFile(*ResolveFilePath(Path, ResourcePaths))
46 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS for (int32 Index = 0;
47 Операция — Index < Scene->GetClothesCount()
47 Фрагмент с неоднозначным синтаксисом — ++Index)
49 Объявляет — const TSharedPtr<IDatasmithClothElement>& Cloth = Scene->GetCloth(Index);
50 Объявляет — const TCHAR* Path = Cloth->GetFile();
51 Вызывает Cloth->SetFile(*ResolveFilePath(Path, ResourcePaths))
53 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS for (int32 Index = 0;
55 Операция — Index < Scene->GetTexturesCount()
55 Фрагмент с неоднозначным синтаксисом — ++Index)
57 Объявляет — const TSharedPtr<IDatasmithTextureElement>& Tex = Scene->GetTexture(Index);
58 Объявляет — const TCHAR* Path = Tex->GetFile();
59 Вызывает Tex->SetFile(*ResolveFilePath(Path, ResourcePaths))
62 Цикл — for (int32 Index = 0; Index < Scene->GetLevelSequencesCount(); ++Index)
64   Объявляет — const TSharedPtr<IDatasmithLevelSequenceElement>& Sequence = Scene->GetLevelSequence(Index);
65   Объявляет — const TCHAR* Path = Sequence->GetFile();
66   Вызывает Sequence->SetFile(*ResolveFilePath(Path, ResourcePaths))
69 Объявляет — TFunction<void (const TSharedPtr<IDatasmithActorElement> Actor)> VisitActorTree;
70 Записывает в VisitActorTree значение [&](const TSharedPtr<IDatasmithActorElement> Actor) -> void { if (Actor->IsA(EDatasmithElementType::Landscape)) { const TSharedPtr<IDatasmithLandscapeElement>& LandscapeActor = StaticCastSharedPtr<IDatasmithLandscapeElement>(Actor); const TCHAR* Path = LandscapeActor->GetHeightmap(); LandscapeActor->SetHeightmap(*ResolveFilePath(Path, ResourcePaths)); } else if (Actor->IsA(EDatasmithElementType::Light)) { const TSharedPtr<IDatasmithLightActorElement>& Light = StaticCastSharedPtr<IDatasmithLightActorElement>(Actor); const TCHAR* Path = Light->GetIesFile(); Light->SetIesFile(*ResolveFilePath(Path, ResourcePaths)); } for (int32 ChildIndex = 0; ChildIndex < Actor->GetChildrenCount(); ++ChildIndex) { VisitActorTree(Actor->GetChild(ChildIndex)); } }
91 Цикл — for (int32 Index = 0; Index < Scene->GetActorsCount(); ++Index)
93   Вызывает VisitActorTree(Scene->GetActor(Index))
```

<a id="sym-196037"></a>

## FDatasmithNativeTranslator::ResolveSceneFilePaths::__anon4293ad700102

Plugins/Enterprise/DatasmithImporter/Source/DatasmithNativeTranslator/Private/DatasmithNativeTranslator.cpp, строка 71 · function

```
void FDatasmithNativeTranslator::ResolveSceneFilePaths::__anon4293ad700102(const TSharedPtr<IDatasmithActorElement> Actor)
```

Лямбда AST · строки 71–89

```
70 Захват лямбды — [&]
72 Если (Actor->IsA(EDatasmithElementType::Landscape))
74   Объявляет — const TSharedPtr<IDatasmithLandscapeElement>& LandscapeActor = StaticCastSharedPtr<IDatasmithLandscapeElement>(Actor);
75   Объявляет — const TCHAR* Path = LandscapeActor->GetHeightmap();
76   Вызывает LandscapeActor->SetHeightmap(*ResolveFilePath(Path, ResourcePaths))
78 Иначе
78   Если (Actor->IsA(EDatasmithElementType::Light))
80     Объявляет — const TSharedPtr<IDatasmithLightActorElement>& Light = StaticCastSharedPtr<IDatasmithLightActorElement>(Actor);
81     Объявляет — const TCHAR* Path = Light->GetIesFile();
82     Вызывает Light->SetIesFile(*ResolveFilePath(Path, ResourcePaths))
85 Цикл — for (int32 ChildIndex = 0; ChildIndex < Actor->GetChildrenCount(); ++ChildIndex)
87   Вызывает VisitActorTree(Actor->GetChild(ChildIndex))
```

<a id="sym-196038"></a>

## FDatasmithNativeTranslator::Initialize

Plugins/Enterprise/DatasmithImporter/Source/DatasmithNativeTranslator/Private/DatasmithNativeTranslator.cpp, строка 97 · function

```
void FDatasmithNativeTranslator::Initialize(FDatasmithTranslatorCapabilities & OutCapabilities)
```

AST · строки 97–101

```
99 Вызывает OutCapabilities.SupportedFileFormats.Emplace(TEXT("udatasmith"), TEXT("Datasmith files"))
100 Записывает в OutCapabilities.bParallelLoadStaticMeshSupported значение true
```

<a id="sym-196039"></a>

## FDatasmithNativeTranslator::LoadScene

Plugins/Enterprise/DatasmithImporter/Source/DatasmithNativeTranslator/Private/DatasmithNativeTranslator.cpp, строка 103 · function

```
bool FDatasmithNativeTranslator::LoadScene(TSharedRef<IDatasmithScene> OutScene)
```

AST · строки 103–121

```
105 Объявляет — FDatasmithSceneXmlReader XmlParser;
107 Объявляет — bool bParsingResult = XmlParser.ParseFile(GetSource().GetSourceFile(), OutScene);
108 Если (bParsingResult)
110   Объявляет — TArray<FString> ResourcePaths;
111   Объявляет — FString ResourcePath = OutScene->GetResourcePath();
112   Вызывает ResourcePath.ParseIntoArray(ResourcePaths, TEXT(";"))
114   Объявляет — FString ProjectPath = FPaths::GetPath(GetSource().GetSourceFile());
115   Вызывает ResourcePaths.Insert(ProjectPath, 0)
117   Вызывает ResolveSceneFilePaths(OutScene, ResourcePaths)
120 Возвращает bParsingResult
```

<a id="sym-196040"></a>

## FDatasmithNativeTranslator::LoadStaticMesh

Plugins/Enterprise/DatasmithImporter/Source/DatasmithNativeTranslator/Private/DatasmithNativeTranslator.cpp, строка 123 · function

```
bool FDatasmithNativeTranslator::LoadStaticMesh(const TSharedRef<IDatasmithMeshElement> MeshElement,FDatasmithMeshElementPayload & OutMeshPayload)
```

AST · строки 123–150

```
125 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDatasmithNativeTranslator::LoadStaticMesh)
127 Объявляет — FString FilePath = MeshElement->GetFile();
129 Объявляет — FDatasmithPackedMeshes Pack = GetDatasmithMeshFromFile(FilePath);
130 Перебор — for (FDatasmithMeshModels& DatasmithMesh : Pack.Meshes)
132   Если (DatasmithMesh.bIsCollisionMesh)
134     Если (DatasmithMesh.SourceModels.Num() > 0)
136       Объявляет — FMeshDescription& MeshDescription = DatasmithMesh.SourceModels[0];
137       Записывает в OutMeshPayload.CollisionMesh значение MoveTemp(MeshDescription)
140   Иначе
142     Перебор — for (FMeshDescription& SourceModel : DatasmithMesh.SourceModels)
144       Вызывает OutMeshPayload.LodMeshes.Add(MoveTemp(SourceModel))
149 Возвращает OutMeshPayload.LodMeshes.Num() != 0
```

<a id="sym-196041"></a>

## FDatasmithNativeTranslator::LoadLevelSequence

Plugins/Enterprise/DatasmithImporter/Source/DatasmithNativeTranslator/Private/DatasmithNativeTranslator.cpp, строка 152 · function

```
bool FDatasmithNativeTranslator::LoadLevelSequence(const TSharedRef<IDatasmithLevelSequenceElement> LevelSequenceElement,FDatasmithLevelSequencePayload & OutLevelSequencePayload)
```

AST · строки 152–162

```
156 Объявляет — FDatasmithAnimationSerializer AnimSerializer;
157 Если (LevelSequenceElement->GetFile() && IFileManager::Get().FileExists(LevelSequenceElement->GetFile()))
159   Возвращает AnimSerializer.Deserialize(LevelSequenceElement, LevelSequenceElement->GetFile())
161 Возвращает false
```

<a id="sym-196042"></a>

## FDatasmithNativeTranslator::LoadCloth

Plugins/Enterprise/DatasmithImporter/Source/DatasmithNativeTranslator/Private/DatasmithNativeTranslator.cpp, строка 165 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool FDatasmithNativeTranslator::LoadCloth(const TSharedRef<IDatasmithClothElement> ClothElement,FDatasmithClothElementPayload & OutClothPayload)
```

AST · строки 165–179

```
167 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDatasmithNativeTranslator::LoadCloth)
169 Объявляет — FString FilePath = ClothElement->GetFile();
170 Объявляет — FDatasmithPackedCloths Pack = GetDatasmithClothFromFile(FilePath);
172 Если (Pack.ClothInfos.IsValidIndex(0))
174   Записывает в OutClothPayload.Cloth значение MoveTemp(Pack.ClothInfos[0].Cloth)
175   Возвращает true
178 Возвращает false
```

<a id="sym-196043"></a>

## IMPLEMENT_MODULE

Plugins/Enterprise/DatasmithImporter/Source/DatasmithNativeTranslator/Private/DatasmithNativeTranslatorModule.cpp, строка 10 · prototype

```
IMPLEMENT_MODULE(FDatasmithNativeTranslatorModule,DatasmithNativeTranslator)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-196044"></a>

## FDatasmithNativeTranslatorModule::StartupModule

Plugins/Enterprise/DatasmithImporter/Source/DatasmithNativeTranslator/Private/DatasmithNativeTranslatorModule.cpp, строка 12 · function

```
void FDatasmithNativeTranslatorModule::StartupModule()
```

AST · строки 12–15

```
14 Вызывает Datasmith::RegisterTranslator<FDatasmithNativeTranslator>()
```

<a id="sym-196045"></a>

## FDatasmithNativeTranslatorModule::ShutdownModule

Plugins/Enterprise/DatasmithImporter/Source/DatasmithNativeTranslator/Private/DatasmithNativeTranslatorModule.cpp, строка 17 · function

```
void FDatasmithNativeTranslatorModule::ShutdownModule()
```

AST · строки 17–20

```
19 Вызывает Datasmith::UnregisterTranslator<FDatasmithNativeTranslator>()
```

<a id="sym-196046"></a>

## FDatasmithNativeTranslator::GetFName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithNativeTranslator/Public/DatasmithNativeTranslator.h, строка 12 · function

```
FName FDatasmithNativeTranslator::GetFName() const
```

AST · строки 12–12

```
12 Возвращает "DatasmithNativeTranslator"
```

<a id="sym-196047"></a>

## FDatasmithNativeTranslator::Initialize

Plugins/Enterprise/DatasmithImporter/Source/DatasmithNativeTranslator/Public/DatasmithNativeTranslator.h, строка 14 · prototype

```
void FDatasmithNativeTranslator::Initialize(FDatasmithTranslatorCapabilities & OutCapabilities)
```

[Разбор связанной реализации](symbols-0197.md#sym-196038)

<a id="sym-196048"></a>

## FDatasmithNativeTranslator::LoadScene

Plugins/Enterprise/DatasmithImporter/Source/DatasmithNativeTranslator/Public/DatasmithNativeTranslator.h, строка 16 · prototype

```
bool FDatasmithNativeTranslator::LoadScene(TSharedRef<IDatasmithScene> OutScene)
```

[Разбор связанной реализации](symbols-0197.md#sym-196039)

<a id="sym-196049"></a>

## FDatasmithNativeTranslator::LoadStaticMesh

Plugins/Enterprise/DatasmithImporter/Source/DatasmithNativeTranslator/Public/DatasmithNativeTranslator.h, строка 18 · prototype

```
bool FDatasmithNativeTranslator::LoadStaticMesh(const TSharedRef<IDatasmithMeshElement> MeshElement,FDatasmithMeshElementPayload & OutMeshPayload)
```

[Разбор связанной реализации](symbols-0197.md#sym-196040)

<a id="sym-196050"></a>

## FDatasmithNativeTranslator::LoadLevelSequence

Plugins/Enterprise/DatasmithImporter/Source/DatasmithNativeTranslator/Public/DatasmithNativeTranslator.h, строка 20 · prototype

```
bool FDatasmithNativeTranslator::LoadLevelSequence(const TSharedRef<IDatasmithLevelSequenceElement> LevelSequenceElement,FDatasmithLevelSequencePayload & OutLevelSequencePayload)
```

[Разбор связанной реализации](symbols-0197.md#sym-196041)

<a id="sym-196051"></a>

## FDatasmithNativeTranslator::LoadCloth

Plugins/Enterprise/DatasmithImporter/Source/DatasmithNativeTranslator/Public/DatasmithNativeTranslator.h, строка 24 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool FDatasmithNativeTranslator::LoadCloth(const TSharedRef<IDatasmithClothElement> ClothElement,FDatasmithClothElementPayload & OutClothPayload)
```

[Разбор связанной реализации](symbols-0197.md#sym-196042)

<a id="sym-196052"></a>

## FDatasmithNativeTranslator::ResolveFilePath

Plugins/Enterprise/DatasmithImporter/Source/DatasmithNativeTranslator/Public/DatasmithNativeTranslator.h, строка 28 · prototype

```
FString FDatasmithNativeTranslator::ResolveFilePath(const FString & FilePath,const TArray<FString> & ResourcePaths)
```

[Разбор связанной реализации](symbols-0197.md#sym-196035)

<a id="sym-196053"></a>

## FDatasmithNativeTranslator::ResolveSceneFilePaths

Plugins/Enterprise/DatasmithImporter/Source/DatasmithNativeTranslator/Public/DatasmithNativeTranslator.h, строка 29 · prototype

```
void FDatasmithNativeTranslator::ResolveSceneFilePaths(TSharedRef<IDatasmithScene> Scene,const TArray<FString> & ResourcePaths)
```

[Разбор связанной реализации](symbols-0197.md#sym-196036)

<a id="sym-196054"></a>

## FDatasmithNativeTranslatorModule::Get

Plugins/Enterprise/DatasmithImporter/Source/DatasmithNativeTranslator/Public/DatasmithNativeTranslatorModule.h, строка 18 · function

```
FDatasmithNativeTranslatorModule & FDatasmithNativeTranslatorModule::Get()
```

Границы Ctags · строки 18–21

```
20 Возвращает FModuleManager::LoadModuleChecked< FDatasmithNativeTranslatorModule >(DATASMITHNATIVETRANSLATOR_MODULE_NAME)
```

<a id="sym-196055"></a>

## FDatasmithNativeTranslatorModule::IsAvailable

Plugins/Enterprise/DatasmithImporter/Source/DatasmithNativeTranslator/Public/DatasmithNativeTranslatorModule.h, строка 23 · function

```
bool FDatasmithNativeTranslatorModule::IsAvailable()
```

AST · строки 23–26

```
25 Возвращает FModuleManager::Get().IsModuleLoaded(DATASMITHNATIVETRANSLATOR_MODULE_NAME)
```

<a id="sym-196056"></a>

## FDatasmithNativeTranslatorModule::StartupModule

Plugins/Enterprise/DatasmithImporter/Source/DatasmithNativeTranslator/Public/DatasmithNativeTranslatorModule.h, строка 28 · prototype

```
void FDatasmithNativeTranslatorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0197.md#sym-196044)

<a id="sym-196057"></a>

## FDatasmithNativeTranslatorModule::ShutdownModule

Plugins/Enterprise/DatasmithImporter/Source/DatasmithNativeTranslator/Public/DatasmithNativeTranslatorModule.h, строка 30 · prototype

```
void FDatasmithNativeTranslatorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0197.md#sym-196045)

<a id="sym-196058"></a>

## FDatasmithSceneSource::SetSourceFile

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/DatasmithSceneSource.cpp, строка 13 · function

```
void FDatasmithSceneSource::SetSourceFile(const FString & InFilePath)
```

AST · строки 13–17

```
15 Записывает в FilePath значение InFilePath
16 Вызывает FDatasmithUtils::GetCleanFilenameAndExtension(FilePath, SceneDeducedName, FileExtension)
```

<a id="sym-196059"></a>

## FDatasmithSceneSource::SetSceneName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/DatasmithSceneSource.cpp, строка 19 · function

```
void FDatasmithSceneSource::SetSceneName(const FString & InSceneName)
```

Выполняет присваивание SceneOverrideName из InSceneName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 19–22

```
21 Записывает в SceneOverrideName значение InSceneName
```

<a id="sym-196060"></a>

## FDatasmithSceneSource::GetSceneName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/DatasmithSceneSource.cpp, строка 24 · function

```
const FString & FDatasmithSceneSource::GetSceneName() const
```

Границы Ctags · строки 24–27

```
26 Возвращает SceneOverrideName.IsEmpty() ? SceneDeducedName : SceneOverrideName
```

<a id="sym-196061"></a>

## FDatasmithSceneGuard::FDatasmithSceneGuard

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/DatasmithTranslatableSource.cpp, строка 10 · function

```
FDatasmithSceneGuard::FDatasmithSceneGuard(const TSharedPtr<IDatasmithTranslator> & Translator,const TSharedRef<IDatasmithScene> & Scene,bool & bOutLoadOk)
```

AST · строки 10–14

```
11 Инициализирует — : Translator(Translator)
13 Записывает в bOutLoadOk значение Translator.IsValid() && Translator->LoadScene(Scene)
```

<a id="sym-196062"></a>

## FDatasmithSceneGuard::~FDatasmithSceneGuard

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/DatasmithTranslatableSource.cpp, строка 16 · function

```
FDatasmithSceneGuard::~FDatasmithSceneGuard()
```

AST · строки 16–22

```
18 Если (Translator.IsValid())
20   Вызывает Translator->UnloadScene()
```

<a id="sym-196063"></a>

## FDatasmithTranslatableSceneSource::FDatasmithTranslatableSceneSource

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/DatasmithTranslatableSource.cpp, строка 24 · function

```
FDatasmithTranslatableSceneSource::FDatasmithTranslatableSceneSource(const FDatasmithSceneSource & Source)
```

AST · строки 24–33

```
25 Инициализирует — : Translator(nullptr) , SceneGuard(nullptr)
28 Записывает в Translator значение FDatasmithTranslatorManager::Get().SelectFirstCompatible(Source)
29 Если (Translator)
31   Вызывает Translator->SetSource(Source)
```

<a id="sym-196064"></a>

## FDatasmithTranslatableSceneSource::IsTranslatable

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/DatasmithTranslatableSource.cpp, строка 35 · function

```
bool FDatasmithTranslatableSceneSource::IsTranslatable() const
```

Возвращает результат Translator.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает Translator.IsValid()
```

<a id="sym-196065"></a>

## FDatasmithTranslatableSceneSource::Translate

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/DatasmithTranslatableSource.cpp, строка 40 · function

```
bool FDatasmithTranslatableSceneSource::Translate(TSharedRef<IDatasmithScene> Scene)
```

AST · строки 40–51

```
42 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDatasmithTranslatableSceneSource::Translate)
44 Объявляет — bool bLoadedOk = false;
45 Объявляет — bool bIsAlreadyLoaded = SceneGuard.IsValid();
46 Если (IsTranslatable() && !bIsAlreadyLoaded)
48   Вызывает SceneGuard.Reset(new FDatasmithSceneGuard(Translator, Scene, bLoadedOk))
50 Возвращает bLoadedOk
```

<a id="sym-196066"></a>

## FDatasmithTranslatableSceneSource::GetTranslator

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/DatasmithTranslatableSource.cpp, строка 53 · function

```
TSharedPtr<IDatasmithTranslator> FDatasmithTranslatableSceneSource::GetTranslator() const
```

AST · строки 53–56

```
55 Возвращает IsTranslatable() ? Translator : nullptr
```

<a id="sym-196067"></a>

## FDatasmithTranslatableSceneSource::~FDatasmithTranslatableSceneSource

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/DatasmithTranslatableSource.cpp, строка 58 · function

```
FDatasmithTranslatableSceneSource::~FDatasmithTranslatableSceneSource()
```

AST · строки 58–61

```
59 Пустое тело функции.
```

<a id="sym-196068"></a>

## Datasmith::Details::RegisterTranslatorImpl

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/DatasmithTranslator.cpp, строка 13 · function

```
void Datasmith::Details::RegisterTranslatorImpl(const FTranslatorRegisterInformation & Info)
```

AST · строки 13–16

```
15 Вызывает FDatasmithTranslatorManager::Get().Register(Info)
```

<a id="sym-196069"></a>

## Datasmith::Details::UnregisterTranslatorImpl

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/DatasmithTranslator.cpp, строка 18 · function

```
void Datasmith::Details::UnregisterTranslatorImpl(const FTranslatorRegisterInformation & Info)
```

AST · строки 18–21

```
20 Вызывает FDatasmithTranslatorManager::Get().Unregister(Info.TranslatorName)
```

<a id="sym-196070"></a>

## Datasmith::GetXMLFileSchema

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/DatasmithTranslator.cpp, строка 23 · function

```
FString Datasmith::GetXMLFileSchema(const FString & XmlFilePath)
```

AST · строки 23–39

```
25 Объявляет — FXmlFile XmlFile;
27 Если (!XmlFile.LoadFile(XmlFilePath))
29   Возвращает FString()
32 Объявляет — const FXmlNode* RootNode = XmlFile.GetRootNode();
33 Если (!RootNode)
35   Возвращает FString()
37 Объявляет — FString Tag = RootNode->GetTag();
38 Возвращает Tag
```

<a id="sym-196071"></a>

## FDatasmithTranslatorManager::Get

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/DatasmithTranslatorManager.cpp, строка 15 · function

```
FDatasmithTranslatorManager & FDatasmithTranslatorManager::Get()
```

Границы Ctags · строки 15–19

```
17 Объявляет — static FDatasmithTranslatorManager Instance;
18 Возвращает Instance
```

<a id="sym-196072"></a>

## FDatasmithTranslatorManager::GetSupportedFormats

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/DatasmithTranslatorManager.cpp, строка 21 · function

```
const TArray<FString> & FDatasmithTranslatorManager::GetSupportedFormats() const
```

Границы Ctags · строки 21–46

```
23 Если (Formats.Num() == 0)
25   Перебор — for (const Datasmith::FTranslatorRegisterInformation& ImplInfo : RegisteredTranslators)
27     Если (TSharedPtr<IDatasmithTranslator> Impl = ImplInfo.SpawnFunction ? ImplInfo.SpawnFunction() : nullptr)
29       Если (ensure(Impl->GetFName() != NAME_None))
31         Объявляет — FDatasmithTranslatorCapabilities Capabilities;
32         Вызывает Impl->Initialize(Capabilities)
33         Если (Capabilities.bIsEnabled)
35           Перебор — for (const FFileFormatInfo& SupportedFormat : Capabilities.SupportedFileFormats)
37             Объявляет — FString FormatString = SupportedFormat.Extension + TEXT(';') + SupportedFormat.Description;
38             Вызывает Formats.Add(FormatString)
45 Возвращает Formats
```

<a id="sym-196073"></a>

## FDatasmithTranslatorManager::SelectFirstCompatible

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/DatasmithTranslatorManager.cpp, строка 48 · function

```
TSharedPtr<IDatasmithTranslator> FDatasmithTranslatorManager::SelectFirstCompatible(const FDatasmithSceneSource & Source)
```

AST · строки 48–76

```
50 Объявляет — FString FileExtension = FPaths::GetExtension(Source.GetSourceFile());
51 Объявляет — FString SecondFileExtension = FPaths::GetExtension(Source.GetSourceFile().LeftChop(FileExtension.Len()+1));
53 Перебор — for (const Datasmith::FTranslatorRegisterInformation& ImplInfo : RegisteredTranslators)
55   Если (TSharedPtr<IDatasmithTranslator> Impl = ImplInfo.SpawnFunction ? ImplInfo.SpawnFunction() : nullptr)
57     Объявляет — FDatasmithTranslatorCapabilities Capabilities;
58     Вызывает Impl->Initialize(Capabilities)
59     Если (Capabilities.bIsEnabled)
61       Перебор — for (const FFileFormatInfo& SupportedFormat : Capabilities.SupportedFileFormats)
63         Если (SupportedFormat.Extension == FileExtension || (!SecondFileExtension.IsEmpty() && SupportedFormat.Extension.EndsWith(TEXT(".*")) && SupportedFormat.Extension.StartsWith(SecondFileExtension)))
65           Если (Impl->IsSourceSupported(Source))
67             Возвращает Impl
75 Возвращает nullptr
```

<a id="sym-196074"></a>

## FDatasmithTranslatorManager::Register

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/DatasmithTranslatorManager.cpp, строка 78 · function

```
void FDatasmithTranslatorManager::Register(const Datasmith::FTranslatorRegisterInformation & Info)
```

AST · строки 78–82

```
80 Вызывает RegisteredTranslators.Add(Info)
81 Вызывает InvalidateCache()
```

<a id="sym-196075"></a>

## FDatasmithTranslatorManager::Unregister

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/DatasmithTranslatorManager.cpp, строка 84 · function

```
void FDatasmithTranslatorManager::Unregister(FName TranslatorName)
```

AST · строки 84–94

```
86 Вызывает RegisteredTranslators.RemoveAll( [&TranslatorName](const Datasmith::FTranslatorRegisterInformation& Info) { return Info.TranslatorName == TranslatorName; } )
93 Вызывает InvalidateCache()
```

<a id="sym-196076"></a>

## FDatasmithTranslatorManager::Unregister::__anon4e0cb51d0102

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/DatasmithTranslatorManager.cpp, строка 88 · function

```
FDatasmithTranslatorManager::Unregister::__anon4e0cb51d0102(const Datasmith::FTranslatorRegisterInformation& Info)
```

Лямбда AST · строки 88–90

```
87 Захват лямбды — [&TranslatorName]
89 Возвращает Info.TranslatorName == TranslatorName
```

<a id="sym-196077"></a>

## FDatasmithTranslatorManager::InvalidateCache

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/DatasmithTranslatorManager.cpp, строка 96 · function

```
void FDatasmithTranslatorManager::InvalidateCache()
```

Передаёт управление Formats.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает Formats.Reset()
```

<a id="sym-196078"></a>

## IDatasmithTranslatorModule::StartupModule

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/DatasmithTranslatorModule.cpp, строка 12 · function

```
void IDatasmithTranslatorModule::StartupModule()
```

AST · строки 12–22

```
14 Вызывает FDatasmithReferenceMaterialManager::Create()
17 Вызывает FDatasmithReferenceMaterialManager::Get().RegisterSelector(TEXT("C4DTranslator"), MakeShared< FDatasmithC4DImporterMaterialSelector >())
18 Вызывает FDatasmithReferenceMaterialManager::Get().RegisterSelector(TEXT("Revit"), MakeShared< FDatasmithRevitMaterialSelector >())
19 Вызывает FDatasmithReferenceMaterialManager::Get().RegisterSelector(TEXT("SketchUp"), MakeShared< FDatasmithSketchUpMaterialSelector >())
20 Вызывает FDatasmithReferenceMaterialManager::Get().RegisterSelector(TEXT("CityEngine"), MakeShared< FDatasmithCityEngineMaterialSelector >())
21 Вызывает FDatasmithReferenceMaterialManager::Get().RegisterSelector(TEXT("StdMaterial"), MakeShared< FDatasmithStdMaterialSelector >())
```

<a id="sym-196079"></a>

## IDatasmithTranslatorModule::ShutdownModule

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/DatasmithTranslatorModule.cpp, строка 24 · function

```
void IDatasmithTranslatorModule::ShutdownModule()
```

AST · строки 24–33

```
26 Вызывает FDatasmithReferenceMaterialManager::Get().UnregisterSelector(TEXT("C4DTranslator"))
27 Вызывает FDatasmithReferenceMaterialManager::Get().UnregisterSelector(TEXT("Revit"))
28 Вызывает FDatasmithReferenceMaterialManager::Get().UnregisterSelector(TEXT("SketchUp"))
29 Вызывает FDatasmithReferenceMaterialManager::Get().UnregisterSelector(TEXT("CityEngine"))
30 Вызывает FDatasmithReferenceMaterialManager::Get().UnregisterSelector(TEXT("StdMaterial"))
32 Вызывает FDatasmithReferenceMaterialManager::Destroy()
```

<a id="sym-196080"></a>

## IMPLEMENT_MODULE

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/DatasmithTranslatorModule.cpp, строка 35 · prototype

```
IMPLEMENT_MODULE(IDatasmithTranslatorModule,DatasmithTranslator)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-196081"></a>

## FDatasmithC4DImporterMaterialSelector::FDatasmithC4DImporterMaterialSelector

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithC4DImporterMaterialSelector.cpp, строка 12 · function

```
FDatasmithC4DImporterMaterialSelector::FDatasmithC4DImporterMaterialSelector()
```

AST · строки 12–15

```
14 Вызывает ReferenceMaterial.FromSoftObjectPath( FSoftObjectPath("/DatasmithContent/Materials/C4DReference.C4DReference") )
```

<a id="sym-196082"></a>

## FDatasmithC4DImporterMaterialSelector::IsValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithC4DImporterMaterialSelector.cpp, строка 17 · function

```
bool FDatasmithC4DImporterMaterialSelector::IsValid() const
```

Возвращает результат ReferenceMaterial.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает ReferenceMaterial.IsValid()
```

<a id="sym-196083"></a>

## FDatasmithC4DImporterMaterialSelector::GetReferenceMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithC4DImporterMaterialSelector.cpp, строка 22 · function

```
const FDatasmithReferenceMaterial & FDatasmithC4DImporterMaterialSelector::GetReferenceMaterial(const TSharedPtr<IDatasmithMaterialInstanceElement> &) const
```

Границы Ctags · строки 22–25

```
24 Возвращает ReferenceMaterial
```

<a id="sym-196084"></a>

## FDatasmithC4DImporterMaterialSelector::FinalizeMaterialInstance

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithC4DImporterMaterialSelector.cpp, строка 27 · function

```
void FDatasmithC4DImporterMaterialSelector::FinalizeMaterialInstance(const TSharedPtr<IDatasmithMaterialInstanceElement> & InDatasmithMaterial,UMaterialInstanceConstant * MaterialInstance) const
```

AST · строки 27–46

```
29 Если (!InDatasmithMaterial.IsValid() || MaterialInstance == nullptr)
31   Завершает вызов без значения
35 Если (InDatasmithMaterial->GetMaterialType() == EDatasmithReferenceMaterialType::Transparent)
37   Записывает в MaterialInstance->BasePropertyOverrides.bOverride_BlendMode значение true
38   Записывает в MaterialInstance->BasePropertyOverrides.BlendMode значение BLEND_Translucent
41 Иначе
41   Если (InDatasmithMaterial->GetMaterialType() == EDatasmithReferenceMaterialType::CutOut)
43     Записывает в MaterialInstance->BasePropertyOverrides.bOverride_BlendMode значение true
44     Записывает в MaterialInstance->BasePropertyOverrides.BlendMode значение BLEND_Masked
```

<a id="sym-196085"></a>

## FDatasmithC4DImporterMaterialSelector::FDatasmithC4DImporterMaterialSelector

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithC4DImporterMaterialSelector.h, строка 16 · prototype

```
FDatasmithC4DImporterMaterialSelector::FDatasmithC4DImporterMaterialSelector()
```

[Разбор связанной реализации](symbols-0197.md#sym-196081)

<a id="sym-196086"></a>

## FDatasmithC4DImporterMaterialSelector::~FDatasmithC4DImporterMaterialSelector

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithC4DImporterMaterialSelector.h, строка 17 · prototype

```
FDatasmithC4DImporterMaterialSelector::~FDatasmithC4DImporterMaterialSelector()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-196087"></a>

## FDatasmithC4DImporterMaterialSelector::IsValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithC4DImporterMaterialSelector.h, строка 19 · prototype

```
bool FDatasmithC4DImporterMaterialSelector::IsValid() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196082)

<a id="sym-196088"></a>

## FDatasmithC4DImporterMaterialSelector::GetReferenceMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithC4DImporterMaterialSelector.h, строка 20 · prototype

```
const FDatasmithReferenceMaterial & FDatasmithC4DImporterMaterialSelector::GetReferenceMaterial(const TSharedPtr<IDatasmithMaterialInstanceElement> &) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196083)

<a id="sym-196089"></a>

## FDatasmithC4DImporterMaterialSelector::FinalizeMaterialInstance

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithC4DImporterMaterialSelector.h, строка 21 · prototype

```
void FDatasmithC4DImporterMaterialSelector::FinalizeMaterialInstance(const TSharedPtr<IDatasmithMaterialInstanceElement> & InDatasmithMaterial,UMaterialInstanceConstant * MaterialInstance) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196084)

<a id="sym-196090"></a>

## FDatasmithCityEngineMaterialSelector::FDatasmithCityEngineMaterialSelector

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithCityEngineMaterialSelector.cpp, строка 11 · function

```
FDatasmithCityEngineMaterialSelector::FDatasmithCityEngineMaterialSelector()
```

AST · строки 11–17

```
14 Вызывает ReferenceMaterial.FromSoftObjectPath( FSoftObjectPath("/DatasmithContent/Materials/CE_OpaqueReference.CE_OpaqueReference") )
15 Вызывает ReferenceMaterialTransparent.FromSoftObjectPath( FSoftObjectPath("/DatasmithContent/Materials/CE_OpacityReference.CE_OpacityReference") )
16 Вызывает ReferenceMaterialTransparentSimple.FromSoftObjectPath( FSoftObjectPath("/DatasmithContent/Materials/CE_OpacitySimpleReference.CE_OpacitySimpleReference") )
```

<a id="sym-196091"></a>

## FDatasmithCityEngineMaterialSelector::IsValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithCityEngineMaterialSelector.cpp, строка 19 · function

```
bool FDatasmithCityEngineMaterialSelector::IsValid() const
```

AST · строки 19–22

```
21 Возвращает ReferenceMaterial.IsValid() && ReferenceMaterialTransparent.IsValid() && ReferenceMaterialTransparentSimple.IsValid()
```

<a id="sym-196092"></a>

## FDatasmithCityEngineMaterialSelector::GetReferenceMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithCityEngineMaterialSelector.cpp, строка 24 · function

```
const FDatasmithReferenceMaterial & FDatasmithCityEngineMaterialSelector::GetReferenceMaterial(const TSharedPtr<IDatasmithMaterialInstanceElement> & InDatasmithMaterial) const
```

Границы Ctags · строки 24–60

```
26 Объявляет — EDatasmithReferenceMaterialType MaterialType = InDatasmithMaterial->GetMaterialType();
28 Если ( !IsValidMaterialType( MaterialType ) )
30   Записывает в MaterialType значение EDatasmithReferenceMaterialType::Auto
33 Объявляет — bool bIsTransparent = MaterialType == EDatasmithReferenceMaterialType::Transparent;
35 Если ( MaterialType == EDatasmithReferenceMaterialType::Auto )
37   Объявляет — const TSharedPtr< IDatasmithKeyValueProperty > OpacityProperty = InDatasmithMaterial->GetPropertyByName(TEXT("Opacity"));
38   Объявляет — const TSharedPtr< IDatasmithKeyValueProperty > OpacityMapProperty = InDatasmithMaterial->GetPropertyByName(TEXT("OpacityMap"));
40   Объявляет — float OpacityValue;
41   Записывает в bIsTransparent значение ( OpacityProperty.IsValid() && GetFloat( OpacityProperty, OpacityValue ) && OpacityValue < 1.f )
43   Объявляет — FString OpacityMap;
44   Записывает в bIsTransparent значение bIsTransparent || ( OpacityMapProperty.IsValid() && GetTexture( OpacityMapProperty, OpacityMap ) && !OpacityMap.IsEmpty() )
47 Если ( bIsTransparent )
49   Если ( InDatasmithMaterial->GetQuality() == EDatasmithReferenceMaterialQuality::Low )
51     Возвращает ReferenceMaterialTransparentSimple
53   Иначе
55     Возвращает ReferenceMaterialTransparent
59 Возвращает ReferenceMaterial
```

<a id="sym-196093"></a>

## FDatasmithCityEngineMaterialSelector::IsValidMaterialType

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithCityEngineMaterialSelector.cpp, строка 62 · function

```
bool FDatasmithCityEngineMaterialSelector::IsValidMaterialType(EDatasmithReferenceMaterialType InType) const
```

AST · строки 62–65

```
64 Возвращает InType == EDatasmithReferenceMaterialType::Auto || InType == EDatasmithReferenceMaterialType::Opaque || InType == EDatasmithReferenceMaterialType::Transparent
```

<a id="sym-196094"></a>

## FDatasmithCityEngineMaterialSelector::FDatasmithCityEngineMaterialSelector

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithCityEngineMaterialSelector.h, строка 15 · prototype

```
FDatasmithCityEngineMaterialSelector::FDatasmithCityEngineMaterialSelector()
```

[Разбор связанной реализации](symbols-0197.md#sym-196090)

<a id="sym-196095"></a>

## FDatasmithCityEngineMaterialSelector::IsValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithCityEngineMaterialSelector.h, строка 17 · prototype

```
bool FDatasmithCityEngineMaterialSelector::IsValid() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196091)

<a id="sym-196096"></a>

## FDatasmithCityEngineMaterialSelector::GetReferenceMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithCityEngineMaterialSelector.h, строка 18 · prototype

```
const FDatasmithReferenceMaterial & FDatasmithCityEngineMaterialSelector::GetReferenceMaterial(const TSharedPtr<IDatasmithMaterialInstanceElement> & InDatasmithMaterial) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196092)

<a id="sym-196097"></a>

## FDatasmithCityEngineMaterialSelector::IsValidMaterialType

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithCityEngineMaterialSelector.h, строка 21 · prototype

```
bool FDatasmithCityEngineMaterialSelector::IsValidMaterialType(EDatasmithReferenceMaterialType InType) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196093)

<a id="sym-196098"></a>

## FDatasmithReferenceMaterial::FDatasmithReferenceMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithReferenceMaterial.cpp, строка 9 · function

```
FDatasmithReferenceMaterial::FDatasmithReferenceMaterial()
```

AST · строки 9–12

```
10 Инициализирует — : Material( nullptr )
11 Пустое тело функции.
```

<a id="sym-196099"></a>

## FDatasmithReferenceMaterial::FromMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithReferenceMaterial.cpp, строка 14 · function

```
void FDatasmithReferenceMaterial::FromMaterial(UMaterialInterface * InMaterial)
```

AST · строки 14–52

```
16 Если ( InMaterial )
18   Объявляет — TArray< FGuid > ParameterIds;
20   Объявляет — TArray< FMaterialParameterInfo > VectorParameterInfo;
21   Вызывает InMaterial->GetAllVectorParameterInfo(VectorParameterInfo, ParameterIds)
22   Перебор — for ( const FMaterialParameterInfo& Info : VectorParameterInfo )
24     Вызывает VectorParams.Add( Info.Name.ToString() )
27   Объявляет — TArray< FMaterialParameterInfo > ScalarParameterInfo;
28   Вызывает InMaterial->GetAllScalarParameterInfo(ScalarParameterInfo, ParameterIds)
29   Перебор — for (const FMaterialParameterInfo& Info : ScalarParameterInfo)
31     Вызывает ScalarParams.Add(Info.Name.ToString())
34   Объявляет — TArray< FMaterialParameterInfo > TextureParameterInfo;
35   Вызывает InMaterial->GetAllTextureParameterInfo(TextureParameterInfo, ParameterIds)
36   Перебор — for (const FMaterialParameterInfo& Info : TextureParameterInfo)
38     Вызывает TextureParams.Add(Info.Name.ToString())
41   Ветка препроцессора — #if WITH_EDITORONLY_DATA
42     Объявляет — TArray< FMaterialParameterInfo > BoolParameterInfo;
43     Вызывает InMaterial->GetAllStaticSwitchParameterInfo(BoolParameterInfo, ParameterIds)
44     Перебор — for (const FMaterialParameterInfo& Info : BoolParameterInfo)
46       Вызывает BoolParams.Add(Info.Name.ToString())
51 Записывает в Material значение InMaterial
```

<a id="sym-196100"></a>

## FDatasmithReferenceMaterial::FromSoftObjectPath

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithReferenceMaterial.cpp, строка 54 · function

```
void FDatasmithReferenceMaterial::FromSoftObjectPath(const FSoftObjectPath & InObjectPath)
```

AST · строки 54–57

```
56 Вызывает FromMaterial( Cast< UMaterialInterface >(InObjectPath.TryLoad() ) )
```

<a id="sym-196101"></a>

## FDatasmithReferenceMaterialManager::~FDatasmithReferenceMaterialManager

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithReferenceMaterialManager.cpp, строка 9 · function

```
FDatasmithReferenceMaterialManager::~FDatasmithReferenceMaterialManager()
```

Передаёт управление Selectors.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 9–12

```
11 Вызывает Selectors.Empty()
```

<a id="sym-196102"></a>

## FDatasmithReferenceMaterialManager::Create

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithReferenceMaterialManager.cpp, строка 14 · function

```
void FDatasmithReferenceMaterialManager::Create()
```

AST · строки 14–17

```
16 Записывает в Instance значение MakeUnique< FDatasmithReferenceMaterialManager >()
```

<a id="sym-196103"></a>

## FDatasmithReferenceMaterialManager::Destroy

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithReferenceMaterialManager.cpp, строка 19 · function

```
void FDatasmithReferenceMaterialManager::Destroy()
```

Передаёт управление Instance.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает Instance.Reset()
```

<a id="sym-196104"></a>

## FDatasmithReferenceMaterialManager::Get

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithReferenceMaterialManager.cpp, строка 24 · function

```
FDatasmithReferenceMaterialManager & FDatasmithReferenceMaterialManager::Get()
```

Границы Ctags · строки 24–28

```
26 Вызывает check( Instance.IsValid() )
27 Возвращает *Instance.Get()
```

<a id="sym-196105"></a>

## FDatasmithReferenceMaterialManager::GetHostFromString

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithReferenceMaterialManager.cpp, строка 30 · function

```
FString FDatasmithReferenceMaterialManager::GetHostFromString(const FString & HostString)
```

AST · строки 30–48

```
32 Если ( HostString.Contains( TEXT("CityEngine") ) )
34   Возвращает TEXT("CityEngine")
36 Иначе
36   Если ( HostString.Contains( TEXT("Deltagen") ) )
38     Возвращает TEXT("Deltagen")
40   Иначе
40     Если ( HostString.Contains(TEXT("VRED") ) )
42       Возвращает TEXT("VRED")
44     Иначе
46       Возвращает HostString
```

<a id="sym-196106"></a>

## FDatasmithReferenceMaterialManager::RegisterSelector

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithReferenceMaterialManager.cpp, строка 50 · function

```
void FDatasmithReferenceMaterialManager::RegisterSelector(const TCHAR * Host,TSharedPtr<FDatasmithReferenceMaterialSelector> Selector)
```

AST · строки 50–53

```
52 Записывает в Selectors.FindOrAdd( Host ) значение Selector
```

<a id="sym-196107"></a>

## FDatasmithReferenceMaterialManager::UnregisterSelector

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithReferenceMaterialManager.cpp, строка 55 · function

```
void FDatasmithReferenceMaterialManager::UnregisterSelector(const TCHAR * Host)
```

Передаёт управление Selectors.Remove с аргументами  Host . Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает Selectors.Remove( Host )
```

<a id="sym-196108"></a>

## FDatasmithReferenceMaterialManager::GetSelector

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithReferenceMaterialManager.cpp, строка 60 · function

```
const TSharedPtr<FDatasmithReferenceMaterialSelector> FDatasmithReferenceMaterialManager::GetSelector(const TCHAR * Host) const
```

AST · строки 60–70

```
62 Если ( Selectors.Contains( Host ) )
64   Возвращает Selectors[ Host ]
66 Иначе
68   Возвращает MakeShared< FDatasmithReferenceMaterialSelector >()
```

<a id="sym-196109"></a>

## FDatasmithReferenceMaterialSelector::GetReferenceMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithReferenceMaterialSelector.cpp, строка 10 · function

```
const FDatasmithReferenceMaterial & FDatasmithReferenceMaterialSelector::GetReferenceMaterial(const TSharedPtr<IDatasmithMaterialInstanceElement> & InDatasmithMaterial) const
```

Границы Ctags · строки 10–13

```
12 Возвращает InvalidReferenceMaterial
```

<a id="sym-196110"></a>

## FDatasmithReferenceMaterialSelector::GetColor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithReferenceMaterialSelector.cpp, строка 15 · function

```
bool FDatasmithReferenceMaterialSelector::GetColor(const TSharedPtr<IDatasmithKeyValueProperty> & InMaterialProperty,FLinearColor & OutValue) const
```

AST · строки 15–23

```
17 Если (!InMaterialProperty.IsValid() || InMaterialProperty->GetPropertyType() != EDatasmithKeyValuePropertyType::Color )
19   Возвращает false
22 Возвращает OutValue.InitFromString( InMaterialProperty->GetValue() )
```

<a id="sym-196111"></a>

## FDatasmithReferenceMaterialSelector::GetFloat

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithReferenceMaterialSelector.cpp, строка 25 · function

```
bool FDatasmithReferenceMaterialSelector::GetFloat(const TSharedPtr<IDatasmithKeyValueProperty> & InMaterialProperty,float & OutValue) const
```

AST · строки 25–35

```
27 Если (!InMaterialProperty.IsValid() || InMaterialProperty->GetPropertyType() != EDatasmithKeyValuePropertyType::Float )
29   Возвращает false
32 Записывает в OutValue значение FCString::Atof( InMaterialProperty->GetValue() )
34 Возвращает true
```

<a id="sym-196112"></a>

## FDatasmithReferenceMaterialSelector::GetBool

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithReferenceMaterialSelector.cpp, строка 37 · function

```
bool FDatasmithReferenceMaterialSelector::GetBool(const TSharedPtr<IDatasmithKeyValueProperty> & InMaterialProperty,bool & OutValue) const
```

AST · строки 37–47

```
39 Если (!InMaterialProperty.IsValid() || InMaterialProperty->GetPropertyType() != EDatasmithKeyValuePropertyType::Bool )
41   Возвращает false
44 Записывает в OutValue значение FString( InMaterialProperty->GetValue() ).ToBool()
46 Возвращает true
```

<a id="sym-196113"></a>

## FDatasmithReferenceMaterialSelector::GetTexture

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithReferenceMaterialSelector.cpp, строка 49 · function

```
bool FDatasmithReferenceMaterialSelector::GetTexture(const TSharedPtr<IDatasmithKeyValueProperty> & InMaterialProperty,FString & OutValue) const
```

AST · строки 49–59

```
51 Если (!InMaterialProperty.IsValid() || InMaterialProperty->GetPropertyType() != EDatasmithKeyValuePropertyType::Texture )
53   Возвращает false
56 Записывает в OutValue значение InMaterialProperty->GetValue()
58 Возвращает true
```

<a id="sym-196114"></a>

## FDatasmithReferenceMaterialSelector::GetString

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithReferenceMaterialSelector.cpp, строка 61 · function

```
bool FDatasmithReferenceMaterialSelector::GetString(const TSharedPtr<IDatasmithKeyValueProperty> & InMaterialProperty,FString & OutValue) const
```

AST · строки 61–71

```
63 Если (!InMaterialProperty.IsValid() || InMaterialProperty->GetPropertyType() != EDatasmithKeyValuePropertyType::String )
65   Возвращает false
68 Записывает в OutValue значение InMaterialProperty->GetValue()
70 Возвращает true
```

<a id="sym-196115"></a>

## FDatasmithRevitMaterialSelector::FDatasmithRevitMaterialSelector

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithRevitMaterialSelector.cpp, строка 12 · function

```
FDatasmithRevitMaterialSelector::FDatasmithRevitMaterialSelector()
```

AST · строки 12–17

```
15 Вызывает ReferenceMaterial.FromSoftObjectPath( FSoftObjectPath("/DatasmithContent/Materials/RevitReference.RevitReference") )
16 Вызывает ReferenceMaterialDecal.FromSoftObjectPath(FSoftObjectPath("/DatasmithContent/Materials/StdDecal/M_StdDecal.M_StdDecal"))
```

<a id="sym-196116"></a>

## FDatasmithRevitMaterialSelector::IsValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithRevitMaterialSelector.cpp, строка 19 · function

```
bool FDatasmithRevitMaterialSelector::IsValid() const
```

Возвращает результат ReferenceMaterial.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает ReferenceMaterial.IsValid()
```

<a id="sym-196117"></a>

## FDatasmithRevitMaterialSelector::GetReferenceMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithRevitMaterialSelector.cpp, строка 24 · function

```
const FDatasmithReferenceMaterial & FDatasmithRevitMaterialSelector::GetReferenceMaterial(const TSharedPtr<IDatasmithMaterialInstanceElement> & InDatasmithMaterial) const
```

Границы Ctags · строки 24–32

```
26 Если (InDatasmithMaterial->GetMaterialType() == EDatasmithReferenceMaterialType::Decal)
28   Возвращает ReferenceMaterialDecal
31 Возвращает ReferenceMaterial
```

<a id="sym-196118"></a>

## FDatasmithRevitMaterialSelector::FinalizeMaterialInstance

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithRevitMaterialSelector.cpp, строка 34 · function

```
void FDatasmithRevitMaterialSelector::FinalizeMaterialInstance(const TSharedPtr<IDatasmithMaterialInstanceElement> & InDatasmithMaterial,UMaterialInstanceConstant * MaterialInstance) const
```

AST · строки 34–53

```
36 Если (!InDatasmithMaterial.IsValid() || MaterialInstance == nullptr)
38   Завершает вызов без значения
42 Если (InDatasmithMaterial->GetMaterialType() == EDatasmithReferenceMaterialType::Transparent)
44   Записывает в MaterialInstance->BasePropertyOverrides.bOverride_BlendMode значение true
45   Записывает в MaterialInstance->BasePropertyOverrides.BlendMode значение BLEND_Translucent
48 Иначе
48   Если (InDatasmithMaterial->GetMaterialType() == EDatasmithReferenceMaterialType::CutOut)
50     Записывает в MaterialInstance->BasePropertyOverrides.bOverride_BlendMode значение true
51     Записывает в MaterialInstance->BasePropertyOverrides.BlendMode значение BLEND_Masked
```

<a id="sym-196119"></a>

## FDatasmithRevitMaterialSelector::FDatasmithRevitMaterialSelector

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithRevitMaterialSelector.h, строка 15 · prototype

```
FDatasmithRevitMaterialSelector::FDatasmithRevitMaterialSelector()
```

[Разбор связанной реализации](symbols-0197.md#sym-196115)

<a id="sym-196120"></a>

## FDatasmithRevitMaterialSelector::~FDatasmithRevitMaterialSelector

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithRevitMaterialSelector.h, строка 16 · prototype

```
FDatasmithRevitMaterialSelector::~FDatasmithRevitMaterialSelector()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-196121"></a>

## FDatasmithRevitMaterialSelector::IsValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithRevitMaterialSelector.h, строка 18 · prototype

```
bool FDatasmithRevitMaterialSelector::IsValid() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196116)

<a id="sym-196122"></a>

## FDatasmithRevitMaterialSelector::GetReferenceMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithRevitMaterialSelector.h, строка 19 · prototype

```
const FDatasmithReferenceMaterial & FDatasmithRevitMaterialSelector::GetReferenceMaterial(const TSharedPtr<IDatasmithMaterialInstanceElement> & InDatasmithMaterial) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196117)

<a id="sym-196123"></a>

## FDatasmithRevitMaterialSelector::FinalizeMaterialInstance

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithRevitMaterialSelector.h, строка 20 · prototype

```
void FDatasmithRevitMaterialSelector::FinalizeMaterialInstance(const TSharedPtr<IDatasmithMaterialInstanceElement> & InDatasmithMaterial,UMaterialInstanceConstant * MaterialInstance) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196118)

<a id="sym-196124"></a>

## FDatasmithSketchUpMaterialSelector::FDatasmithSketchUpMaterialSelector

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithSketchupMaterialSelector.cpp, строка 12 · function

```
FDatasmithSketchUpMaterialSelector::FDatasmithSketchUpMaterialSelector()
```

AST · строки 12–16

```
15 Вызывает ReferenceMaterial.FromSoftObjectPath( FSoftObjectPath("/DatasmithContent/Materials/SketchupReference.SketchupReference") )
```

<a id="sym-196125"></a>

## FDatasmithSketchUpMaterialSelector::IsValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithSketchupMaterialSelector.cpp, строка 18 · function

```
bool FDatasmithSketchUpMaterialSelector::IsValid() const
```

Возвращает результат ReferenceMaterial.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает ReferenceMaterial.IsValid()
```

<a id="sym-196126"></a>

## FDatasmithSketchUpMaterialSelector::GetReferenceMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithSketchupMaterialSelector.cpp, строка 23 · function

```
const FDatasmithReferenceMaterial & FDatasmithSketchUpMaterialSelector::GetReferenceMaterial(const TSharedPtr<IDatasmithMaterialInstanceElement> &) const
```

Границы Ctags · строки 23–26

```
25 Возвращает ReferenceMaterial
```

<a id="sym-196127"></a>

## FDatasmithSketchUpMaterialSelector::FinalizeMaterialInstance

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithSketchupMaterialSelector.cpp, строка 28 · function

```
void FDatasmithSketchUpMaterialSelector::FinalizeMaterialInstance(const TSharedPtr<IDatasmithMaterialInstanceElement> & InDatasmithMaterial,UMaterialInstanceConstant * MaterialInstance) const
```

AST · строки 28–40

```
30 Если (!InDatasmithMaterial.IsValid() || MaterialInstance == nullptr)
32   Завершает вызов без значения
35 Если (InDatasmithMaterial->GetMaterialType() == EDatasmithReferenceMaterialType::Transparent)
37   Записывает в MaterialInstance->BasePropertyOverrides.bOverride_BlendMode значение true
38   Записывает в MaterialInstance->BasePropertyOverrides.BlendMode значение BLEND_Translucent
```

<a id="sym-196128"></a>

## FDatasmithSketchUpMaterialSelector::FDatasmithSketchUpMaterialSelector

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithSketchupMaterialSelector.h, строка 15 · prototype

```
FDatasmithSketchUpMaterialSelector::FDatasmithSketchUpMaterialSelector()
```

[Разбор связанной реализации](symbols-0197.md#sym-196124)

<a id="sym-196129"></a>

## FDatasmithSketchUpMaterialSelector::~FDatasmithSketchUpMaterialSelector

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithSketchupMaterialSelector.h, строка 16 · prototype

```
FDatasmithSketchUpMaterialSelector::~FDatasmithSketchUpMaterialSelector()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-196130"></a>

## FDatasmithSketchUpMaterialSelector::IsValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithSketchupMaterialSelector.h, строка 18 · prototype

```
bool FDatasmithSketchUpMaterialSelector::IsValid() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196125)

<a id="sym-196131"></a>

## FDatasmithSketchUpMaterialSelector::GetReferenceMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithSketchupMaterialSelector.h, строка 19 · prototype

```
const FDatasmithReferenceMaterial & FDatasmithSketchUpMaterialSelector::GetReferenceMaterial(const TSharedPtr<IDatasmithMaterialInstanceElement> &) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196126)

<a id="sym-196132"></a>

## FDatasmithSketchUpMaterialSelector::FinalizeMaterialInstance

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithSketchupMaterialSelector.h, строка 20 · prototype

```
void FDatasmithSketchUpMaterialSelector::FinalizeMaterialInstance(const TSharedPtr<IDatasmithMaterialInstanceElement> & InDatasmithMaterial,UMaterialInstanceConstant * MaterialInstance) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196127)

<a id="sym-196133"></a>

## FDatasmithStdMaterialSelector::FDatasmithStdMaterialSelector

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithStdMaterialSelector.cpp, строка 12 · function

```
FDatasmithStdMaterialSelector::FDatasmithStdMaterialSelector()
```

AST · строки 12–18

```
15 Вызывает ReferenceMaterialOpaque.FromSoftObjectPath( FSoftObjectPath("/DatasmithContent/Materials/StdOpaque/M_StdOpaque.M_StdOpaque") )
16 Вызывает ReferenceMaterialTranslucent.FromSoftObjectPath( FSoftObjectPath("/DatasmithContent/Materials/StdTranslucent/M_StdTranslucent.M_StdTranslucent") )
17 Вызывает ReferenceMaterialEmissive.FromSoftObjectPath( FSoftObjectPath("/DatasmithContent/Materials/StdEmissive/M_StdEmissive.M_StdEmissive") )
```

<a id="sym-196134"></a>

## FDatasmithStdMaterialSelector::IsValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithStdMaterialSelector.cpp, строка 20 · function

```
bool FDatasmithStdMaterialSelector::IsValid() const
```

AST · строки 20–23

```
22 Возвращает ReferenceMaterialOpaque.IsValid() && ReferenceMaterialTranslucent.IsValid() && ReferenceMaterialEmissive.IsValid()
```

<a id="sym-196135"></a>

## FDatasmithStdMaterialSelector::GetReferenceMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithStdMaterialSelector.cpp, строка 25 · function

```
const FDatasmithReferenceMaterial & FDatasmithStdMaterialSelector::GetReferenceMaterial(const TSharedPtr<IDatasmithMaterialInstanceElement> & InDatasmithMaterial) const
```

Границы Ctags · строки 25–36

```
27 Выбор ветви — switch (InDatasmithMaterial->GetMaterialType())
29   Ветка EDatasmithReferenceMaterialType::Transparent
30     Возвращает ReferenceMaterialTranslucent
31   Ветка EDatasmithReferenceMaterialType::Emissive
32     Возвращает ReferenceMaterialEmissive
33   Ветка default
34     Возвращает ReferenceMaterialOpaque
```

<a id="sym-196136"></a>

## FDatasmithStdMaterialSelector::FDatasmithStdMaterialSelector

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithStdMaterialSelector.h, строка 15 · prototype

```
FDatasmithStdMaterialSelector::FDatasmithStdMaterialSelector()
```

[Разбор связанной реализации](symbols-0197.md#sym-196133)

<a id="sym-196137"></a>

## FDatasmithStdMaterialSelector::~FDatasmithStdMaterialSelector

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithStdMaterialSelector.h, строка 16 · prototype

```
FDatasmithStdMaterialSelector::~FDatasmithStdMaterialSelector()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-196138"></a>

## FDatasmithStdMaterialSelector::IsValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithStdMaterialSelector.h, строка 18 · prototype

```
bool FDatasmithStdMaterialSelector::IsValid() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196134)

<a id="sym-196139"></a>

## FDatasmithStdMaterialSelector::GetReferenceMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithStdMaterialSelector.h, строка 19 · prototype

```
const FDatasmithReferenceMaterial & FDatasmithStdMaterialSelector::GetReferenceMaterial(const TSharedPtr<IDatasmithMaterialInstanceElement> & InDatasmithMaterial) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196135)

<a id="sym-196140"></a>

## FDatasmithStdMaterialSelector::FinalizeMaterialInstance

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/ReferenceMaterials/DatasmithStdMaterialSelector.h, строка 20 · function

```
void FDatasmithStdMaterialSelector::FinalizeMaterialInstance(const TSharedPtr<IDatasmithMaterialInstanceElement> & InDatasmithMaterial,UMaterialInstanceConstant * MaterialInstance) const
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-196141"></a>

## DatasmithMeshHelper::GetPolygonCount

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/Utility/DatasmithMeshHelper.cpp, строка 19 · function

```
int32 DatasmithMeshHelper::GetPolygonCount(const FMeshDescription & Mesh)
```

AST · строки 19–22

```
21 Возвращает Mesh.Polygons().Num()
```

<a id="sym-196142"></a>

## DatasmithMeshHelper::GetTriangleCount

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/Utility/DatasmithMeshHelper.cpp, строка 24 · function

```
int32 DatasmithMeshHelper::GetTriangleCount(const FMeshDescription & Mesh)
```

AST · строки 24–27

```
26 Возвращает Mesh.Triangles().Num()
```

<a id="sym-196143"></a>

## DatasmithMeshHelper::ExtractVertexPositions

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/Utility/DatasmithMeshHelper.cpp, строка 29 · function

```
void DatasmithMeshHelper::ExtractVertexPositions(const FMeshDescription & Mesh,TArray<FVector3f> & OutPositions)
```

Передаёт управление FDatasmithMeshUtils::ExtractVertexPositions с аргументами Mesh, OutPositions. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает FDatasmithMeshUtils::ExtractVertexPositions(Mesh, OutPositions)
```

<a id="sym-196144"></a>

## DatasmithMeshHelper::PrepareAttributeForStaticMesh

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/Utility/DatasmithMeshHelper.cpp, строка 34 · function

```
void DatasmithMeshHelper::PrepareAttributeForStaticMesh(FMeshDescription & Mesh)
```

AST · строки 34–37

```
36 Вызывает FStaticMeshAttributes(Mesh).Register()
```

<a id="sym-196145"></a>

## DatasmithMeshHelper::IsTriangleDegenerated

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/Utility/DatasmithMeshHelper.cpp, строка 39 · function

```
bool DatasmithMeshHelper::IsTriangleDegenerated(const FMeshDescription & Mesh,const FTriangleID TriangleID)
```

AST · строки 39–45

```
41 Объявляет — TVertexAttributesConstRef<FVector3f> VertexPositions = Mesh.GetVertexPositions();
42 Объявляет — TArrayView<const FVertexID> TriangleVerts = Mesh.GetTriangleVertices(TriangleID);
43 Объявляет — float NormalLengthSquare = ((VertexPositions[TriangleVerts[1]] - VertexPositions[TriangleVerts[2]]) ^ (VertexPositions[TriangleVerts[0]] - VertexPositions[TriangleVerts[2]])).SizeSquared();
44 Возвращает NormalLengthSquare < SMALL_NUMBER
```

<a id="sym-196146"></a>

## DatasmithMeshHelper::RemoveEmptyPolygonGroups

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/Utility/DatasmithMeshHelper.cpp, строка 48 · function

```
void DatasmithMeshHelper::RemoveEmptyPolygonGroups(FMeshDescription & Mesh)
```

AST · строки 48–65

```
50 Объявляет — bool bRemovedSection = false;
51 Перебор — for (const FPolygonGroupID PolygonGroupID : Mesh.PolygonGroups().GetElementIDs())
53   Если (Mesh.GetNumPolygonGroupPolygons(PolygonGroupID) == 0)
55     Вызывает Mesh.DeletePolygonGroup(PolygonGroupID)
56     Записывает в bRemovedSection значение true
60 Если (bRemovedSection)
62   Объявляет — FElementIDRemappings Remappings;
63   Вызывает Mesh.Compact(Remappings)
```

<a id="sym-196147"></a>

## DatasmithMeshHelper::InitMeshDescription

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/Utility/DatasmithMeshHelper.cpp, строка 68 · function

```
FMeshDescription * DatasmithMeshHelper::InitMeshDescription(UStaticMesh * StaticMesh,int32 LodIndex)
```

AST · строки 68–81

```
70 Если (!ensure(StaticMesh))
72   Возвращает nullptr
75 Цикл с условием — while (!StaticMesh->IsSourceModelValid(LodIndex))
77   Вызывает StaticMesh->AddSourceModel()
80 Возвращает StaticMesh->CreateMeshDescription(LodIndex)
```

<a id="sym-196148"></a>

## DatasmithMeshHelper::FillUStaticMesh

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/Utility/DatasmithMeshHelper.cpp, строка 83 · function

```
void DatasmithMeshHelper::FillUStaticMesh(UStaticMesh * StaticMesh,int32 LodIndex,FRawMesh & RawMesh,const TMap<int32,FName> * InMaterialMapInverse)
```

AST · строки 83–102

```
85 Объявляет — FMeshDescription MeshDescription;
86 Вызывает PrepareAttributeForStaticMesh(MeshDescription)
87 Если (InMaterialMapInverse == nullptr)
90   Объявляет — TMap<FName, int32> MaterialMap;
91   Объявляет — TMap<int32, FName> MaterialMapInverse;
93   Вызывает BuildMaterialMappingFromStaticMesh(StaticMesh, MaterialMap, MaterialMapInverse)
94   Вызывает FStaticMeshOperations::ConvertFromRawMesh(RawMesh, MeshDescription, MaterialMapInverse)
96 Иначе
98   Вызывает FStaticMeshOperations::ConvertFromRawMesh(RawMesh, MeshDescription, *InMaterialMapInverse)
101 Вызывает FillUStaticMesh(StaticMesh, LodIndex, MoveTemp(MeshDescription))
```

<a id="sym-196149"></a>

## DatasmithMeshHelper::FillUStaticMesh

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/Utility/DatasmithMeshHelper.cpp, строка 104 · function

```
void DatasmithMeshHelper::FillUStaticMesh(UStaticMesh * StaticMesh,int32 LodIndex,FDatasmithMesh & DsMesh)
```

AST · строки 104–112

```
106 Объявляет — FMeshDescription MeshDescription;
107 Вызывает PrepareAttributeForStaticMesh(MeshDescription)
108 Если (FDatasmithMeshUtils::ToMeshDescription(DsMesh, MeshDescription))
110   Вызывает FillUStaticMesh(StaticMesh, LodIndex, MoveTemp(MeshDescription))
```

<a id="sym-196150"></a>

## DatasmithMeshHelper::FillUStaticMesh

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/Utility/DatasmithMeshHelper.cpp, строка 114 · function

```
void DatasmithMeshHelper::FillUStaticMesh(UStaticMesh * StaticMesh,int LodIndex,FMeshDescription && MeshDescription)
```

AST · строки 114–127

```
116 Если ( !IsMeshValid( MeshDescription ) )
118   Завершает вызов без значения
121 Объявляет — FMeshDescription* OriginalMeshDescription = InitMeshDescription(StaticMesh, LodIndex);
122 Если (ensure(OriginalMeshDescription))
125   Записывает в *OriginalMeshDescription значение MoveTemp(MeshDescription)
```

<a id="sym-196151"></a>

## DatasmithMeshHelper::FillUStaticMeshByCopy

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/Utility/DatasmithMeshHelper.cpp, строка 129 · function

```
void DatasmithMeshHelper::FillUStaticMeshByCopy(UStaticMesh * StaticMesh,int LodIndex,FMeshDescription MeshDescription)
```

AST · строки 129–132

```
131 Вызывает FillUStaticMesh(StaticMesh, LodIndex, MoveTemp(MeshDescription))
```

<a id="sym-196152"></a>

## DatasmithMeshHelper::PrepareStaticMaterials

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/Utility/DatasmithMeshHelper.cpp, строка 134 · function

```
void DatasmithMeshHelper::PrepareStaticMaterials(UStaticMesh * StaticMesh,int32 MaterialCount)
```

AST · строки 134–155

```
136 Если (!ensure(StaticMesh))
138   Завершает вызов без значения
141 Записывает в MaterialCount значение FMath::Max(MaterialCount, 1)
144 Если (MaterialCount != StaticMesh->GetStaticMaterials().Num())
146   Вызывает StaticMesh->GetStaticMaterials().Empty(MaterialCount)
148   Цикл — for (int MaterialIndex = 0; MaterialIndex < MaterialCount; MaterialIndex++)
150     Вызывает StaticMesh->GetSectionInfoMap().Set(0, MaterialIndex, FMeshSectionInfo(MaterialIndex))
151     Объявляет — FName SlotName = DefaultSlotName(MaterialIndex);
152     Вызывает StaticMesh->GetStaticMaterials().Add(FStaticMaterial(nullptr, SlotName, SlotName))
```

<a id="sym-196153"></a>

## DatasmithMeshHelper::BuildMaterialMappingFromStaticMesh

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/Utility/DatasmithMeshHelper.cpp, строка 157 · function

```
void DatasmithMeshHelper::BuildMaterialMappingFromStaticMesh(UStaticMesh * StaticMesh,TMap<FName,int32> & MaterialMap,TMap<int32,FName> & MaterialMapInverse)
```

AST · строки 157–175

```
159 Если (!ensure(StaticMesh))
161   Завершает вызов без значения
164 Объявляет — int32 MatCount = StaticMesh->GetStaticMaterials().Num();
165 Вызывает ensure(MatCount)
166 Вызывает MaterialMap.Empty(MatCount)
167 Вызывает MaterialMapInverse.Empty(MatCount)
169 Цикл — for ( int32 MaterialIndex = 0; MaterialIndex < MatCount; ++MaterialIndex )
171   Объявляет — FName& MatName = StaticMesh->GetStaticMaterials()[MaterialIndex].ImportedMaterialSlotName;
172   Вызывает MaterialMap.Add(MatName, MaterialIndex)
173   Вызывает MaterialMapInverse.Add(MaterialIndex, MatName)
```

<a id="sym-196154"></a>

## DatasmithMeshHelper::HashMeshLOD

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/Utility/DatasmithMeshHelper.cpp, строка 177 · function

```
void DatasmithMeshHelper::HashMeshLOD(UStaticMesh * StaticMesh,int32 LodIndex,FMD5 & MD5)
```

AST · строки 177–187

```
179 Если (ensure(StaticMesh))
181   Объявляет — const FMeshDescription* Mesh = StaticMesh->GetMeshDescription(LodIndex);
182   Если (ensure(Mesh))
184     Вызывает HashMeshDescription(*Mesh, MD5)
```

<a id="sym-196155"></a>

## DatasmithMeshHelper::HashMeshDescription

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/Utility/DatasmithMeshHelper.cpp, строка 190 · function

```
void DatasmithMeshHelper::HashMeshDescription(const FMeshDescription & Mesh,FMD5 & MD5)
```

AST · строки 190–210

```
192 Объявляет — auto HashAttributeSet = [](FMD5& InMD5, const FAttributesSetBase& AttributeSet) { TArray<FName> OutAttributeNames; AttributeSet.GetAttributeNames(OutAttributeNames); for (const FName& AttributeName: OutAttributeNames) { int32 AttributeHash = AttributeSet.GetHash(AttributeName); InMD5.Update((uint8*)&AttributeHash, sizeof(AttributeHash)); // #ueent_todo better hash function... // see FDatasmithFBXSceneMesh::GetHash } };
205 Вызывает HashAttributeSet(MD5, Mesh.VertexAttributes())
206 Вызывает HashAttributeSet(MD5, Mesh.VertexInstanceAttributes())
207 Вызывает HashAttributeSet(MD5, Mesh.EdgeAttributes())
208 Вызывает HashAttributeSet(MD5, Mesh.PolygonAttributes())
209 Вызывает HashAttributeSet(MD5, Mesh.PolygonGroupAttributes())
```

<a id="sym-196156"></a>

## DatasmithMeshHelper::HashMeshDescription::__anonbf9769480102

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/Utility/DatasmithMeshHelper.cpp, строка 193 · function

```
DatasmithMeshHelper::HashMeshDescription::__anonbf9769480102(FMD5& InMD5, const FAttributesSetBase& AttributeSet)
```

Лямбда AST · строки 193–203

```
192 Захват лямбды — []
194 Объявляет — TArray<FName> OutAttributeNames;
195 Вызывает AttributeSet.GetAttributeNames(OutAttributeNames)
196 Перебор — for (const FName& AttributeName: OutAttributeNames)
198   Объявляет — int32 AttributeHash = AttributeSet.GetHash(AttributeName);
199   Вызывает InMD5.Update((uint8*)&AttributeHash, sizeof(AttributeHash))
```

<a id="sym-196157"></a>

## DatasmithMeshHelper::DefaultSlotName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/Utility/DatasmithMeshHelper.cpp, строка 212 · function

```
FName DatasmithMeshHelper::DefaultSlotName(int32 MaterialIndex)
```

AST · строки 212–215

```
214 Возвращает FName( *FString::FromInt(MaterialIndex) )
```

<a id="sym-196158"></a>

## DatasmithMeshHelper::GetNumUVChannel

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/Utility/DatasmithMeshHelper.cpp, строка 217 · function

```
int32 DatasmithMeshHelper::GetNumUVChannel(const FMeshDescription & Mesh)
```

AST · строки 217–221

```
219 Объявляет — TVertexInstanceAttributesConstRef<FVector2f> UVChannels = FStaticMeshConstAttributes(Mesh).GetVertexInstanceUVs();
220 Возвращает UVChannels.GetNumChannels()
```

<a id="sym-196159"></a>

## DatasmithMeshHelper::HasUVChannel

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/Utility/DatasmithMeshHelper.cpp, строка 223 · function

```
bool DatasmithMeshHelper::HasUVChannel(const FMeshDescription & Mesh,int32 ChannelIndex)
```

AST · строки 223–226

```
225 Возвращает ChannelIndex >= 0 && ChannelIndex < GetNumUVChannel(Mesh)
```

<a id="sym-196160"></a>

## DatasmithMeshHelper::HasUVData

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/Utility/DatasmithMeshHelper.cpp, строка 228 · function

```
bool DatasmithMeshHelper::HasUVData(const FMeshDescription & Mesh,int32 ChannelIndex)
```

AST · строки 228–243

```
230 Если (HasUVChannel(Mesh, ChannelIndex))
232   Объявляет — TVertexInstanceAttributesConstRef<FVector2f> UVChannels = FStaticMeshConstAttributes(Mesh).GetVertexInstanceUVs();
233   Объявляет — const FVector2f DefValue = UVChannels.GetDefaultValue();
234   Перебор — for (FVertexInstanceID InstanceID : Mesh.VertexInstances().GetElementIDs())
236     Если (UVChannels.Get(InstanceID, ChannelIndex) != DefValue)
238       Возвращает true
242 Возвращает false
```

<a id="sym-196161"></a>

## DatasmithMeshHelper::RequireUVChannel

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/Utility/DatasmithMeshHelper.cpp, строка 245 · function

```
bool DatasmithMeshHelper::RequireUVChannel(FMeshDescription & Mesh,int32 ChannelIndex)
```

AST · строки 245–258

```
247 Если (ChannelIndex < 0 || ChannelIndex >= MAX_MESH_TEXTURE_COORDS_MD)
249   Возвращает false
252 Если (!HasUVChannel(Mesh, ChannelIndex))
254   Объявляет — TVertexInstanceAttributesRef<FVector2f> UVChannels = FStaticMeshAttributes(Mesh).GetVertexInstanceUVs();
255   Вызывает UVChannels.SetNumChannels(ChannelIndex + 1)
257 Возвращает true
```

<a id="sym-196162"></a>

## DatasmithMeshHelper::CreateDefaultUVs

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/Utility/DatasmithMeshHelper.cpp, строка 260 · function

```
void DatasmithMeshHelper::CreateDefaultUVs(FDatasmithMesh & DatasmithMesh)
```

Передаёт управление FDatasmithMeshUtils::CreateDefaultUVsWithLOD с аргументами DatasmithMesh. Сам вызов записан как отдельная инструкция.

AST · строки 260–263

```
262 Вызывает FDatasmithMeshUtils::CreateDefaultUVsWithLOD(DatasmithMesh)
```

<a id="sym-196163"></a>

## DatasmithMeshHelper::CreateDefaultUVs

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/Utility/DatasmithMeshHelper.cpp, строка 265 · function

```
void DatasmithMeshHelper::CreateDefaultUVs(FMeshDescription & MeshDescription)
```

AST · строки 265–289

```
267 Объявляет — FBox MeshBoundingBox = MeshDescription.ComputeBoundingBox();
268 Объявляет — FUVMapParameters UVParameters(MeshBoundingBox.GetCenter(), FQuat::Identity, MeshBoundingBox.GetSize(), FVector::OneVector, FVector2D::UnitVector);
269 Объявляет — TMap<FVertexInstanceID, FVector2D> TexCoords;
270 Вызывает FStaticMeshOperations::GenerateBoxUV(MeshDescription, UVParameters, TexCoords)
272 Объявляет — TVertexInstanceAttributesRef<FVector2f> UVs = FStaticMeshAttributes(MeshDescription).GetVertexInstanceUVs();
273 Если (UVs.GetNumChannels() == 0)
275   Вызывает UVs.SetNumChannels(1)
278 Перебор — for (const FVertexInstanceID VertexInstanceID : MeshDescription.VertexInstances().GetElementIDs())
280   Если (const FVector2D* UVCoord = TexCoords.Find(VertexInstanceID))
282     Вызывает UVs.Set(VertexInstanceID, 0, FVector2f(*UVCoord))
284   Иначе
286     Вызывает ensureMsgf(false, TEXT("Tried to apply UV data that did not match the MeshDescription."))
```

<a id="sym-196164"></a>

## DatasmithMeshHelper::IsMeshValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Private/Utility/DatasmithMeshHelper.cpp, строка 291 · function

```
bool DatasmithMeshHelper::IsMeshValid(const FMeshDescription & Mesh,FVector3f BuildScale)
```

AST · строки 291–320

```
293 Объявляет — TVertexAttributesConstRef<FVector3f> VertexPositions = Mesh.GetVertexPositions();
294 Объявляет — FVector3f RawNormalScale(BuildScale.Y*BuildScale.Z, BuildScale.X*BuildScale.Z, BuildScale.X*BuildScale.Y);
296 Перебор — for (const FTriangleID TriangleID : Mesh.Triangles().GetElementIDs())
298   Объявляет — TArrayView<const FVertexID> VertexIDs = Mesh.GetTriangleVertices(TriangleID);
299   Объявляет — FVector3f Corners[3] = { VertexPositions[VertexIDs[0]], VertexPositions[VertexIDs[1]], VertexPositions[VertexIDs[2]] };
306   Объявляет — FVector3f RawNormal = (Corners[1] - Corners[2]) ^ (Corners[0] - Corners[2]);
307   Обновляет RawNormal операцией *= с RawNormalScale
308   Объявляет — float FourSquaredTriangleArea = RawNormal.SizeSquared();
312   Если (FourSquaredTriangleArea > 0.0f)
314     Возвращает true
319 Возвращает false
```

<a id="sym-196165"></a>

## FDatasmithSceneSource::SetSourceFile

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithSceneSource.h, строка 19 · prototype

```
void FDatasmithSceneSource::SetSourceFile(const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0197.md#sym-196058)

Комментарий исходника

```
Set the path of the source
@param InFilename New file path
```

<a id="sym-196166"></a>

## FDatasmithSceneSource::GetSourceFile

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithSceneSource.h, строка 25 · function

```
const FString & FDatasmithSceneSource::GetSourceFile() const
```

Границы Ctags · строки 25–25

```
25 Возвращает FilePath
```

<a id="sym-196167"></a>

## FDatasmithSceneSource::GetSourceFileExtension

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithSceneSource.h, строка 31 · function

```
const FString & FDatasmithSceneSource::GetSourceFileExtension() const
```

Границы Ctags · строки 31–31

```
31 Возвращает FileExtension
```

<a id="sym-196168"></a>

## FDatasmithSceneSource::SetSceneName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithSceneSource.h, строка 38 · prototype

```
void FDatasmithSceneSource::SetSceneName(const FString & InSceneName)
```

[Разбор связанной реализации](symbols-0197.md#sym-196059)

Комментарий исходника

```
Set a custom name for this scene.
This overrides the default name deduced form the source file
@param InSceneName New name
```

<a id="sym-196169"></a>

## FDatasmithSceneSource::GetSceneName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithSceneSource.h, строка 43 · prototype

```
const FString & FDatasmithSceneSource::GetSceneName() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196060)

Комментарий исходника

```
@return the scene name
```

<a id="sym-196170"></a>

## FDatasmithSceneGuard::FDatasmithSceneGuard

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslatableSource.h, строка 19 · prototype

```
FDatasmithSceneGuard::FDatasmithSceneGuard(const TSharedPtr<IDatasmithTranslator> & Translator,const TSharedRef<IDatasmithScene> & Scene,bool & bOutLoadOk)
```

[Разбор связанной реализации](symbols-0197.md#sym-196061)

<a id="sym-196171"></a>

## FDatasmithSceneGuard::~FDatasmithSceneGuard

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslatableSource.h, строка 21 · prototype

```
FDatasmithSceneGuard::~FDatasmithSceneGuard()
```

[Разбор связанной реализации](symbols-0197.md#sym-196062)

<a id="sym-196172"></a>

## FDatasmithTranslatableSceneSource::FDatasmithTranslatableSceneSource

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslatableSource.h, строка 33 · prototype

```
FDatasmithTranslatableSceneSource::FDatasmithTranslatableSceneSource(const FDatasmithSceneSource & Source)
```

[Разбор связанной реализации](symbols-0197.md#sym-196063)

<a id="sym-196173"></a>

## FDatasmithTranslatableSceneSource::~FDatasmithTranslatableSceneSource

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslatableSource.h, строка 34 · prototype

```
FDatasmithTranslatableSceneSource::~FDatasmithTranslatableSceneSource()
```

[Разбор связанной реализации](symbols-0197.md#sym-196067)

<a id="sym-196174"></a>

## FDatasmithTranslatableSceneSource::IsTranslatable

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslatableSource.h, строка 36 · prototype

```
bool FDatasmithTranslatableSceneSource::IsTranslatable() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196064)

<a id="sym-196175"></a>

## FDatasmithTranslatableSceneSource::Translate

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslatableSource.h, строка 38 · prototype

```
bool FDatasmithTranslatableSceneSource::Translate(TSharedRef<IDatasmithScene> Scene)
```

[Разбор связанной реализации](symbols-0197.md#sym-196065)

<a id="sym-196176"></a>

## FDatasmithTranslatableSceneSource::GetTranslator

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslatableSource.h, строка 40 · prototype

```
TSharedPtr<IDatasmithTranslator> FDatasmithTranslatableSceneSource::GetTranslator() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196066)

<a id="sym-196177"></a>

## FFileFormatInfo::FFileFormatInfo

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslator.h, строка 22 · function

```
FFileFormatInfo::FFileFormatInfo(const TCHAR * InExtension,const TCHAR * InDescription)
```

AST · строки 22–24

```
23 Инициализирует — :Extension(InExtension), Description(InDescription)
24 Пустое тело функции.
```

<a id="sym-196178"></a>

## IDatasmithTranslator::~IDatasmithTranslator

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslator.h, строка 47 · prototype

```
IDatasmithTranslator::~IDatasmithTranslator()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-196179"></a>

## IDatasmithTranslator::GetFName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslator.h, строка 49 · prototype

```
FName IDatasmithTranslator::GetFName() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196180"></a>

## IDatasmithTranslator::Initialize

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslator.h, строка 55 · function

```
void IDatasmithTranslator::Initialize(FDatasmithTranslatorCapabilities & OutCapabilities)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-196181"></a>

## IDatasmithTranslator::IsSourceSupported

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslator.h, строка 63 · function

```
bool IDatasmithTranslator::IsSourceSupported(const FDatasmithSceneSource & Source)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–63

```
63 Возвращает true
```

<a id="sym-196182"></a>

## IDatasmithTranslator::SetSource

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslator.h, строка 70 · function

```
void IDatasmithTranslator::SetSource(const FDatasmithSceneSource & Source)
```

Выполняет присваивание SceneSource из Source. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–70

```
70 Записывает в SceneSource значение Source
```

<a id="sym-196183"></a>

## IDatasmithTranslator::GetSource

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslator.h, строка 75 · function

```
const FDatasmithSceneSource & IDatasmithTranslator::GetSource() const
```

Границы Ctags · строки 75–75

```
75 Возвращает SceneSource
```

<a id="sym-196184"></a>

## IDatasmithTranslator::LoadScene

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslator.h, строка 84 · function

```
bool IDatasmithTranslator::LoadScene(TSharedRef<IDatasmithScene> OutScene)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 84–84

```
84 Возвращает false
```

<a id="sym-196185"></a>

## IDatasmithTranslator::UnloadScene

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslator.h, строка 89 · function

```
void IDatasmithTranslator::UnloadScene()
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-196186"></a>

## IDatasmithTranslator::LoadStaticMesh

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslator.h, строка 98 · function

```
bool IDatasmithTranslator::LoadStaticMesh(const TSharedRef<IDatasmithMeshElement> MeshElement,FDatasmithMeshElementPayload & OutMeshPayload)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 98–98

```
98 Возвращает false
```

<a id="sym-196187"></a>

## IDatasmithTranslator::LoadCloth

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslator.h, строка 109 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool IDatasmithTranslator::LoadCloth(const TSharedRef<IDatasmithClothElement> ClothElement,FDatasmithClothElementPayload & OutClothPayload)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 109–109

```
109 Возвращает false
```

<a id="sym-196188"></a>

## IDatasmithTranslator::LoadLevelSequence

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslator.h, строка 119 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool IDatasmithTranslator::LoadLevelSequence(const TSharedRef<IDatasmithLevelSequenceElement> LevelSequenceElement,FDatasmithLevelSequencePayload & OutLevelSequencePayload)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 119–119

```
119 Возвращает false
```

<a id="sym-196189"></a>

## IDatasmithTranslator::GetSceneImportOptions

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslator.h, строка 127 · function

```
void IDatasmithTranslator::GetSceneImportOptions(TArray<TObjectPtr<UDatasmithOptionsBase>> & Options)
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-196190"></a>

## IDatasmithTranslator::GetSceneImportOptions

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslator.h, строка 129 · function

```
void IDatasmithTranslator::GetSceneImportOptions(TArray<TStrongObjectPtr<UDatasmithOptionsBase>> & Options)
```

AST · строки 129–129

```
129 Пустое тело функции.
```

<a id="sym-196191"></a>

## IDatasmithTranslator::SetSceneImportOptions

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslator.h, строка 136 · function

```
void IDatasmithTranslator::SetSceneImportOptions(const TArray<TObjectPtr<UDatasmithOptionsBase>> & Options)
```

AST · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-196192"></a>

## IDatasmithTranslator::SetSceneImportOptions

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslator.h, строка 138 · function

```
void IDatasmithTranslator::SetSceneImportOptions(TArray<TStrongObjectPtr<UDatasmithOptionsBase>> & Options)
```

AST · строки 138–138

```
138 Пустое тело функции.
```

<a id="sym-196193"></a>

## Datasmith::Details::RegisterTranslatorImpl

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslator.h, строка 154 · prototype

```
void Datasmith::Details::RegisterTranslatorImpl(const FTranslatorRegisterInformation & Info)
```

[Разбор связанной реализации](symbols-0197.md#sym-196068)

<a id="sym-196194"></a>

## Datasmith::Details::UnregisterTranslatorImpl

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslator.h, строка 155 · prototype

```
void Datasmith::Details::UnregisterTranslatorImpl(const FTranslatorRegisterInformation & Info)
```

[Разбор связанной реализации](symbols-0197.md#sym-196069)

<a id="sym-196195"></a>

## Datasmith::RegisterTranslator

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslator.h, строка 160 · function

```
void Datasmith::RegisterTranslator()
```

AST · строки 160–167

```
162 Объявляет — FTranslatorRegisterInformation RegInfo;
163 Объявляет — ImplType Instance;
164 Записывает в RegInfo.TranslatorName значение Instance.GetFName()
165 Записывает в RegInfo.SpawnFunction значение []{ return MakeShared<ImplType>(); }
166 Вызывает Details::RegisterTranslatorImpl(RegInfo)
```

<a id="sym-196196"></a>

## Datasmith::RegisterTranslator::__anon1727c3eb0102

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslator.h, строка 165 · function

```
Datasmith::RegisterTranslator::__anon1727c3eb0102
```

Лямбда AST · строки 165–165

```
165 Захват лямбды — []
165 Возвращает MakeShared<ImplType>()
```

<a id="sym-196197"></a>

## Datasmith::UnregisterTranslator

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslator.h, строка 170 · function

```
void Datasmith::UnregisterTranslator()
```

AST · строки 170–176

```
172 Объявляет — FTranslatorRegisterInformation RegInfo;
173 Объявляет — ImplType Instance;
174 Записывает в RegInfo.TranslatorName значение Instance.GetFName()
175 Вызывает Details::UnregisterTranslatorImpl(RegInfo)
```

<a id="sym-196198"></a>

## Datasmith::MakeOptionsPtr

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslator.h, строка 179 · function

```
UOptionClass * Datasmith::MakeOptionsPtr()
```

AST · строки 179–182

```
181 Возвращает NewObject<UOptionClass>(GetTransientPackage(), UOptionClass::StaticClass())
```

<a id="sym-196199"></a>

## Datasmith::MakeOptions

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslator.h, строка 185 · function

```
TStrongObjectPtr<UOptionClass> Datasmith::MakeOptions()
```

AST · строки 185–189

```
187 Объявляет — TStrongObjectPtr<UOptionClass> Option(MakeOptionsPtr<UOptionClass>());
188 Возвращает Option
```

<a id="sym-196200"></a>

## Datasmith::MakeOptionsObjectPtr

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslator.h, строка 192 · function

```
TObjectPtr<UOptionClass> Datasmith::MakeOptionsObjectPtr()
```

AST · строки 192–195

```
194 Возвращает NewObject<UOptionClass>(GetTransientPackage(), UOptionClass::StaticClass())
```

<a id="sym-196201"></a>

## Datasmith::GetXMLFileSchema

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslator.h, строка 197 · prototype

```
FString Datasmith::GetXMLFileSchema(const FString & XmlFilePath)
```

[Разбор связанной реализации](symbols-0197.md#sym-196070)

<a id="sym-196202"></a>

## Datasmith::CheckXMLSchema

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslator.h, строка 200 · function

```
bool Datasmith::CheckXMLSchema(const FString & FileXmlSchema,ValueType Format)
```

AST · строки 200–203

```
202 Возвращает (FileXmlSchema == Format)
```

<a id="sym-196203"></a>

## Datasmith::CheckXMLSchema

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslator.h, строка 206 · function

```
bool Datasmith::CheckXMLSchema(const FString & FileXmlSchema,ValueType Format,ValueTypes...OtherFormats)
```

AST · строки 206–213

```
208 Если (FileXmlSchema == Format)
210   Возвращает true
212 Возвращает CheckXMLSchema(FileXmlSchema, OtherFormats...)
```

<a id="sym-196204"></a>

## Datasmith::CheckXMLFileSchema

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslator.h, строка 219 · function

```
bool Datasmith::CheckXMLFileSchema(const FString & XmlFilePath,ValueTypes &...SupportedSchema)
```

AST · строки 219–223

```
221 Объявляет — FString FileXmlSchema = GetXMLFileSchema(XmlFilePath);
222 Возвращает CheckXMLSchema(FileXmlSchema, SupportedSchema...)
```

<a id="sym-196205"></a>

## FDatasmithTranslatorManager::FDatasmithTranslatorManager

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslatorManager.h, строка 13 · prototype

```
FDatasmithTranslatorManager::FDatasmithTranslatorManager()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-196206"></a>

## FDatasmithTranslatorManager::Get

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslatorManager.h, строка 16 · prototype

```
FDatasmithTranslatorManager & FDatasmithTranslatorManager::Get()
```

[Разбор связанной реализации](symbols-0197.md#sym-196071)

Комментарий исходника

```
Gather all viable translators
```

<a id="sym-196207"></a>

## FDatasmithTranslatorManager::GetSupportedFormats

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslatorManager.h, строка 19 · prototype

```
const TArray<FString> & FDatasmithTranslatorManager::GetSupportedFormats() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196072)

Комментарий исходника

```
Get the list of "ext;description" formats
```

<a id="sym-196208"></a>

## FDatasmithTranslatorManager::SelectFirstCompatible

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslatorManager.h, строка 26 · prototype

```
TSharedPtr<IDatasmithTranslator> FDatasmithTranslatorManager::SelectFirstCompatible(const FDatasmithSceneSource & Source)
```

[Разбор связанной реализации](symbols-0197.md#sym-196073)

Комментарий исходника

```
Based on source file extension, select a suitable Translator
@param Source	import source
@return			First Translator capable of handling the given file
```

<a id="sym-196209"></a>

## FDatasmithTranslatorManager::Register

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslatorManager.h, строка 33 · prototype

```
void FDatasmithTranslatorManager::Register(const Datasmith::FTranslatorRegisterInformation & Info)
```

[Разбор связанной реализации](symbols-0197.md#sym-196074)

Комментарий исходника

```
Register an implementation.(Only registered Implementations are usable.)
@note: Do not use directly, use Datasmith::RegisterTranslator<>() function instead
@param Info required informations to dynamically handle various Translators
```

<a id="sym-196210"></a>

## FDatasmithTranslatorManager::Unregister

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslatorManager.h, строка 40 · prototype

```
void FDatasmithTranslatorManager::Unregister(FName TranslatorName)
```

[Разбор связанной реализации](symbols-0197.md#sym-196075)

Комментарий исходника

```
Revert a call to Register.
@note: Do not use directly, use Datasmith::UnregisterTranslator<>() function instead
@param TranslatorName Name of the registered Translator to remove.
```

<a id="sym-196211"></a>

## FDatasmithTranslatorManager::InvalidateCache

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslatorManager.h, строка 43 · prototype

```
void FDatasmithTranslatorManager::InvalidateCache()
```

[Разбор связанной реализации](symbols-0197.md#sym-196077)

<a id="sym-196212"></a>

## IDatasmithTranslatorModule::Get

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslatorModule.h, строка 15 · function

```
IDatasmithTranslatorModule & IDatasmithTranslatorModule::Get()
```

Границы Ctags · строки 15–18

```
17 Возвращает FModuleManager::LoadModuleChecked< IDatasmithTranslatorModule >(DATASMITHTRANSLATOR_MODULE_NAME)
```

<a id="sym-196213"></a>

## IDatasmithTranslatorModule::IsAvailable

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslatorModule.h, строка 20 · function

```
bool IDatasmithTranslatorModule::IsAvailable()
```

AST · строки 20–23

```
22 Возвращает FModuleManager::Get().IsModuleLoaded(DATASMITHTRANSLATOR_MODULE_NAME)
```

<a id="sym-196214"></a>

## IDatasmithTranslatorModule::StartupModule

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslatorModule.h, строка 25 · prototype

```
void IDatasmithTranslatorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0197.md#sym-196078)

<a id="sym-196215"></a>

## IDatasmithTranslatorModule::ShutdownModule

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/DatasmithTranslatorModule.h, строка 27 · prototype

```
void IDatasmithTranslatorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0197.md#sym-196079)

<a id="sym-196216"></a>

## FDatasmithReferenceMaterial::FDatasmithReferenceMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/ReferenceMaterials/DatasmithReferenceMaterial.h, строка 17 · prototype

```
FDatasmithReferenceMaterial::FDatasmithReferenceMaterial()
```

[Разбор связанной реализации](symbols-0197.md#sym-196098)

<a id="sym-196217"></a>

## FDatasmithReferenceMaterial::FromMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/ReferenceMaterials/DatasmithReferenceMaterial.h, строка 19 · prototype

```
void FDatasmithReferenceMaterial::FromMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0197.md#sym-196099)

<a id="sym-196218"></a>

## FDatasmithReferenceMaterial::FromSoftObjectPath

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/ReferenceMaterials/DatasmithReferenceMaterial.h, строка 20 · prototype

```
void FDatasmithReferenceMaterial::FromSoftObjectPath(const FSoftObjectPath & InObjectPath)
```

[Разбор связанной реализации](symbols-0197.md#sym-196100)

<a id="sym-196219"></a>

## FDatasmithReferenceMaterial::GetMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/ReferenceMaterials/DatasmithReferenceMaterial.h, строка 22 · function

```
UMaterialInterface * FDatasmithReferenceMaterial::GetMaterial() const
```

AST · строки 22–22

```
22 Возвращает Material
```

<a id="sym-196220"></a>

## FDatasmithReferenceMaterial::IsValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/ReferenceMaterials/DatasmithReferenceMaterial.h, строка 24 · function

```
bool FDatasmithReferenceMaterial::IsValid() const
```

Результат определяет оператор != для левого операнда Material и правого операнда nullptr.

AST · строки 24–24

```
24 Возвращает Material != nullptr
```

<a id="sym-196221"></a>

## FDatasmithReferenceMaterialManager::FDatasmithReferenceMaterialManager

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/ReferenceMaterials/DatasmithReferenceMaterialManager.h, строка 13 · prototype

```
FDatasmithReferenceMaterialManager::FDatasmithReferenceMaterialManager()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-196222"></a>

## FDatasmithReferenceMaterialManager::~FDatasmithReferenceMaterialManager

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/ReferenceMaterials/DatasmithReferenceMaterialManager.h, строка 14 · prototype

```
FDatasmithReferenceMaterialManager::~FDatasmithReferenceMaterialManager()
```

[Разбор связанной реализации](symbols-0197.md#sym-196101)

<a id="sym-196223"></a>

## FDatasmithReferenceMaterialManager::Create

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/ReferenceMaterials/DatasmithReferenceMaterialManager.h, строка 16 · prototype

```
void FDatasmithReferenceMaterialManager::Create()
```

[Разбор связанной реализации](symbols-0197.md#sym-196102)

<a id="sym-196224"></a>

## FDatasmithReferenceMaterialManager::Destroy

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/ReferenceMaterials/DatasmithReferenceMaterialManager.h, строка 17 · prototype

```
void FDatasmithReferenceMaterialManager::Destroy()
```

[Разбор связанной реализации](symbols-0197.md#sym-196103)

<a id="sym-196225"></a>

## FDatasmithReferenceMaterialManager::Get

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/ReferenceMaterials/DatasmithReferenceMaterialManager.h, строка 18 · prototype

```
FDatasmithReferenceMaterialManager & FDatasmithReferenceMaterialManager::Get()
```

[Разбор связанной реализации](symbols-0197.md#sym-196104)

<a id="sym-196226"></a>

## FDatasmithReferenceMaterialManager::GetHostFromString

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/ReferenceMaterials/DatasmithReferenceMaterialManager.h, строка 20 · prototype

```
FString FDatasmithReferenceMaterialManager::GetHostFromString(const FString & HostString)
```

[Разбор связанной реализации](symbols-0197.md#sym-196105)

<a id="sym-196227"></a>

## FDatasmithReferenceMaterialManager::RegisterSelector

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/ReferenceMaterials/DatasmithReferenceMaterialManager.h, строка 22 · prototype

```
void FDatasmithReferenceMaterialManager::RegisterSelector(const TCHAR * Host,TSharedPtr<FDatasmithReferenceMaterialSelector> Selector)
```

[Разбор связанной реализации](symbols-0197.md#sym-196106)

<a id="sym-196228"></a>

## FDatasmithReferenceMaterialManager::UnregisterSelector

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/ReferenceMaterials/DatasmithReferenceMaterialManager.h, строка 23 · prototype

```
void FDatasmithReferenceMaterialManager::UnregisterSelector(const TCHAR * Host)
```

[Разбор связанной реализации](symbols-0197.md#sym-196107)

<a id="sym-196229"></a>

## FDatasmithReferenceMaterialManager::GetSelector

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/ReferenceMaterials/DatasmithReferenceMaterialManager.h, строка 25 · prototype

```
const TSharedPtr<FDatasmithReferenceMaterialSelector> FDatasmithReferenceMaterialManager::GetSelector(const TCHAR * Host) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196108)

<a id="sym-196230"></a>

## FDatasmithReferenceMaterialSelector::~FDatasmithReferenceMaterialSelector

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/ReferenceMaterials/DatasmithReferenceMaterialSelector.h, строка 15 · prototype

```
FDatasmithReferenceMaterialSelector::~FDatasmithReferenceMaterialSelector()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-196231"></a>

## FDatasmithReferenceMaterialSelector::IsValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/ReferenceMaterials/DatasmithReferenceMaterialSelector.h, строка 17 · function

```
bool FDatasmithReferenceMaterialSelector::IsValid() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–17

```
17 Возвращает false
```

<a id="sym-196232"></a>

## FDatasmithReferenceMaterialSelector::GetReferenceMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/ReferenceMaterials/DatasmithReferenceMaterialSelector.h, строка 18 · prototype

```
const FDatasmithReferenceMaterial & FDatasmithReferenceMaterialSelector::GetReferenceMaterial(const TSharedPtr<IDatasmithMaterialInstanceElement> & InDatasmithMaterial) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196109)

<a id="sym-196233"></a>

## FDatasmithReferenceMaterialSelector::FinalizeMaterialInstance

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/ReferenceMaterials/DatasmithReferenceMaterialSelector.h, строка 19 · function

```
void FDatasmithReferenceMaterialSelector::FinalizeMaterialInstance(const TSharedPtr<IDatasmithMaterialInstanceElement> & InDatasmithMaterial,UMaterialInstanceConstant * MaterialInstance) const
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-196234"></a>

## FDatasmithReferenceMaterialSelector::GetColor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/ReferenceMaterials/DatasmithReferenceMaterialSelector.h, строка 21 · prototype

```
bool FDatasmithReferenceMaterialSelector::GetColor(const TSharedPtr<IDatasmithKeyValueProperty> & InMaterialProperty,FLinearColor & OutValue) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196110)

<a id="sym-196235"></a>

## FDatasmithReferenceMaterialSelector::GetFloat

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/ReferenceMaterials/DatasmithReferenceMaterialSelector.h, строка 22 · prototype

```
bool FDatasmithReferenceMaterialSelector::GetFloat(const TSharedPtr<IDatasmithKeyValueProperty> & InMaterialProperty,float & OutValue) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196111)

<a id="sym-196236"></a>

## FDatasmithReferenceMaterialSelector::GetBool

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/ReferenceMaterials/DatasmithReferenceMaterialSelector.h, строка 23 · prototype

```
bool FDatasmithReferenceMaterialSelector::GetBool(const TSharedPtr<IDatasmithKeyValueProperty> & InMaterialProperty,bool & OutValue) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196112)

<a id="sym-196237"></a>

## FDatasmithReferenceMaterialSelector::GetTexture

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/ReferenceMaterials/DatasmithReferenceMaterialSelector.h, строка 24 · prototype

```
bool FDatasmithReferenceMaterialSelector::GetTexture(const TSharedPtr<IDatasmithKeyValueProperty> & InMaterialProperty,FString & OutValue) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196113)

<a id="sym-196238"></a>

## FDatasmithReferenceMaterialSelector::GetString

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/ReferenceMaterials/DatasmithReferenceMaterialSelector.h, строка 25 · prototype

```
bool FDatasmithReferenceMaterialSelector::GetString(const TSharedPtr<IDatasmithKeyValueProperty> & InMaterialProperty,FString & OutValue) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196114)

<a id="sym-196239"></a>

## DatasmithMeshHelper::GetPolygonCount

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/Utility/DatasmithMeshHelper.h, строка 25 · prototype

```
int32 DatasmithMeshHelper::GetPolygonCount(const FMeshDescription & Mesh)
```

[Разбор связанной реализации](symbols-0197.md#sym-196141)

Комментарий исходника

```
Number of polygon in the given Mesh

@param Mesh      Source mesh
@return int32    number of polys
```

<a id="sym-196240"></a>

## DatasmithMeshHelper::GetTriangleCount

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/Utility/DatasmithMeshHelper.h, строка 33 · prototype

```
int32 DatasmithMeshHelper::GetTriangleCount(const FMeshDescription & Mesh)
```

[Разбор связанной реализации](symbols-0197.md#sym-196142)

Комментарий исходника

```
Number of triangles in the given Mesh

@param Mesh      Source mesh
@return int32    number of triangles
```

<a id="sym-196241"></a>

## DatasmithMeshHelper::ExtractVertexPositions

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/Utility/DatasmithMeshHelper.h, строка 43 · prototype

```
void DatasmithMeshHelper::ExtractVertexPositions(const FMeshDescription & Mesh,TArray<FVector3f> & OutPositions)
```

[Разбор связанной реализации](symbols-0197.md#sym-196143)

Комментарий исходника

```
Build a copy of all positions.
Can be used to build a convexHull, a bounding box, etc...

@param Mesh
@param Positions
@return DATASMITHIMPORTER_API void
```

<a id="sym-196242"></a>

## DatasmithMeshHelper::PrepareAttributeForStaticMesh

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/Utility/DatasmithMeshHelper.h, строка 51 · prototype

```
void DatasmithMeshHelper::PrepareAttributeForStaticMesh(FMeshDescription & Mesh)
```

[Разбор связанной реализации](symbols-0197.md#sym-196144)

Комментарий исходника

```
Register all attributes required to correctly interact with StaticMesh.
@note: Delegates to FStaticMesh the registering of standard attributes

@param Mesh   MeshDescription to prepare for StaticMesh usage
```

<a id="sym-196243"></a>

## DatasmithMeshHelper::IsTriangleDegenerated

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/Utility/DatasmithMeshHelper.h, строка 60 · prototype

```
bool DatasmithMeshHelper::IsTriangleDegenerated(const FMeshDescription & Mesh,const FMeshTriangle & MeshTriangle)
```

Комментарий исходника

```
Test if a triangle is extremely small or if its corners are aligned.

@param Mesh		    Source mesh that contains the tested triangle
@param MeshTriangle	Triangle in that mesh
@return bool         True for degenerated triangles, false otherwise
```

<a id="sym-196244"></a>

## DatasmithMeshHelper::RemoveEmptyPolygonGroups

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/Utility/DatasmithMeshHelper.h, строка 67 · prototype

```
void DatasmithMeshHelper::RemoveEmptyPolygonGroups(FMeshDescription & Mesh)
```

[Разбор связанной реализации](symbols-0197.md#sym-196146)

Комментарий исходника

```
Remove any empty polygon groups in the mesh description and compact it if needed.

@param Mesh		    The source mesh
```

<a id="sym-196245"></a>

## DatasmithMeshHelper::FillUStaticMesh

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/Utility/DatasmithMeshHelper.h, строка 78 · prototype

```
void DatasmithMeshHelper::FillUStaticMesh(UStaticMesh * StaticMesh,int32 LodIndex,FRawMesh & RawMesh,const TMap<int32,FName> * InMaterialMapInverse=nullptr)
```

[Разбор связанной реализации](symbols-0197.md#sym-196148)

Комментарий исходника

```
Write mesh data on a UStaticMesh.
RawMesh will be converted to MeshDescription beforehand.

@param StaticMesh    Destination StaticMesh
@param LodIndex      Destination index in the StaticMesh
@param Mesh          Source data to write into the StaticMesh
```

<a id="sym-196246"></a>

## DatasmithMeshHelper::FillUStaticMesh

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/Utility/DatasmithMeshHelper.h, строка 79 · prototype

```
void DatasmithMeshHelper::FillUStaticMesh(UStaticMesh * StaticMesh,int32 LodIndex,FDatasmithMesh & DSMesh)
```

[Разбор связанной реализации](symbols-0197.md#sym-196149)

<a id="sym-196247"></a>

## DatasmithMeshHelper::FillUStaticMeshByCopy

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/Utility/DatasmithMeshHelper.h, строка 80 · prototype

```
void DatasmithMeshHelper::FillUStaticMeshByCopy(UStaticMesh * StaticMesh,int LodIndex,FMeshDescription MeshDescription)
```

[Разбор связанной реализации](symbols-0197.md#sym-196151)

<a id="sym-196248"></a>

## DatasmithMeshHelper::FillUStaticMesh

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/Utility/DatasmithMeshHelper.h, строка 81 · prototype

```
void DatasmithMeshHelper::FillUStaticMesh(UStaticMesh * StaticMesh,int LodIndex,FMeshDescription && MeshDescription)
```

[Разбор связанной реализации](symbols-0197.md#sym-196150)

<a id="sym-196249"></a>

## DatasmithMeshHelper::PrepareStaticMaterials

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/Utility/DatasmithMeshHelper.h, строка 88 · prototype

```
void DatasmithMeshHelper::PrepareStaticMaterials(UStaticMesh * StaticMesh,int32 MaterialCount)
```

[Разбор связанной реализации](symbols-0197.md#sym-196152)

Комментарий исходника

```
Make sure the StaticMesh can host all used materials

@param				    StaticMesh Mesh to prepare
@param MaterialCount     Number of slot required
```

<a id="sym-196250"></a>

## DatasmithMeshHelper::BuildMaterialMappingFromStaticMesh

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/Utility/DatasmithMeshHelper.h, строка 99 · prototype

```
void DatasmithMeshHelper::BuildMaterialMappingFromStaticMesh(UStaticMesh * StaticMesh,TMap<FName,int32> & MaterialMap,TMap<int32,FName> & MaterialMapInverse)
```

[Разбор связанной реализации](symbols-0197.md#sym-196153)

Комментарий исходника

```
Used in FRawMesh <-> FMeshDescription context, create the SlotName <-> MaterialIndex mapping
MaterialIndex in range [0, StaticMaterials.Num()-1]
SlotName extracted from, StaticMaterials.ImportedMaterialSlotName

@param StaticMesh            Source of the mapping information
@param MaterialMap	        map SlotName to MaterialIndex
@param MaterialMapInverse    map a MaterialIndex to SlotName
```

<a id="sym-196251"></a>

## DatasmithMeshHelper::HashMeshLOD

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/Utility/DatasmithMeshHelper.h, строка 109 · prototype

```
void DatasmithMeshHelper::HashMeshLOD(UStaticMesh * StaticMesh,int32 LodIndex,FMD5 & MD5)
```

[Разбор связанной реализации](symbols-0197.md#sym-196154)

Комментарий исходника

```
Hash a Mesh at specified LOD index in a StaticMesh

@param StaticMesh    Source Mesh set
@param LodIndex      LOD index of the Mesh to hash
@param MD5           Hash to update
@return DATASMITHIMPORTER_API void
```

<a id="sym-196252"></a>

## DatasmithMeshHelper::HashMeshDescription

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/Utility/DatasmithMeshHelper.h, строка 118 · prototype

```
void DatasmithMeshHelper::HashMeshDescription(const FMeshDescription & Mesh,FMD5 & MD5)
```

[Разбор связанной реализации](symbols-0197.md#sym-196155)

Комментарий исходника

```
Hash a MeshDescription

@param Mesh  MeshDescription to hash
@param MD5   Hash to update
```

<a id="sym-196253"></a>

## DatasmithMeshHelper::DefaultSlotName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/Utility/DatasmithMeshHelper.h, строка 125 · prototype

```
FName DatasmithMeshHelper::DefaultSlotName(int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-0197.md#sym-196157)

Комментарий исходника

```
Generate a default FName to name a material slot based on the index

@param MaterialIndex index of the slot to name
```

<a id="sym-196254"></a>

## DatasmithMeshHelper::GetNumUVChannel

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/Utility/DatasmithMeshHelper.h, строка 127 · prototype

```
int32 DatasmithMeshHelper::GetNumUVChannel(const FMeshDescription & Mesh)
```

[Разбор связанной реализации](symbols-0197.md#sym-196158)

<a id="sym-196255"></a>

## DatasmithMeshHelper::HasUVChannel

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/Utility/DatasmithMeshHelper.h, строка 128 · prototype

```
bool DatasmithMeshHelper::HasUVChannel(const FMeshDescription & Mesh,int32 ChannelIndex)
```

[Разбор связанной реализации](symbols-0197.md#sym-196159)

<a id="sym-196256"></a>

## DatasmithMeshHelper::HasUVData

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/Utility/DatasmithMeshHelper.h, строка 130 · prototype

```
bool DatasmithMeshHelper::HasUVData(const FMeshDescription & Mesh,int32 ChannelIndex)
```

[Разбор связанной реализации](symbols-0197.md#sym-196160)

<a id="sym-196257"></a>

## DatasmithMeshHelper::RequireUVChannel

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/Utility/DatasmithMeshHelper.h, строка 132 · prototype

```
bool DatasmithMeshHelper::RequireUVChannel(FMeshDescription & Mesh,int32 ChannelIndex)
```

[Разбор связанной реализации](symbols-0197.md#sym-196161)

<a id="sym-196258"></a>

## DatasmithMeshHelper::CreateDefaultUVs

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/Utility/DatasmithMeshHelper.h, строка 139 · prototype

```
void DatasmithMeshHelper::CreateDefaultUVs(FDatasmithMesh & DatasmithMesh)
```

[Разбор связанной реализации](symbols-0197.md#sym-196162)

Комментарий исходника

```
Generate simple UV data at channel 0.

@param DatasmithMesh		The DatasmithMesh in which the UV data will be created.
```

<a id="sym-196259"></a>

## DatasmithMeshHelper::CreateDefaultUVs

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/Utility/DatasmithMeshHelper.h, строка 146 · prototype

```
void DatasmithMeshHelper::CreateDefaultUVs(FMeshDescription & MeshDescription)
```

[Разбор связанной реализации](symbols-0197.md#sym-196163)

Комментарий исходника

```
Generate simple UV data at channel 0.

@param MeshDescription	The MeshDescription in which the UV data will be created.
```

<a id="sym-196260"></a>

## DatasmithMeshHelper::IsMeshValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/Public/Utility/DatasmithMeshHelper.h, строка 155 · prototype

```
bool DatasmithMeshHelper::IsMeshValid(const FMeshDescription & Mesh,FVector3f BuildScale=FVector3f::OneVector)
```

[Разбор связанной реализации](symbols-0197.md#sym-196164)

Комментарий исходника

```
Verify that at least one triangle in that mesh is not degenerated

@param Mesh
@param BuildScale
@return DATASMITHIMPORTER_API bool
```

<a id="sym-196261"></a>

## UE::DatasmithImporter::FAutoReimportInfo::FAutoReimportInfo

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/AutoReimportManager.cpp, строка 20 · function

```
UE::DatasmithImporter::FAutoReimportInfo::FAutoReimportInfo(UObject * InTargetObject,const TSharedRef<FExternalSource> & InExternalSource,FDelegateHandle InImportDelegateHandle)
```

AST · строки 20–25

```
21 Инициализирует — : TargetObject(InTargetObject) , ExternalSource(InExternalSource) , ImportDelegateHandle(InImportDelegateHandle) , bChangedDuringPIE(false)
25 Пустое тело функции.
```

<a id="sym-196262"></a>

## UE::DatasmithImporter::FAutoReimportManager::Tick

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/AutoReimportManager.cpp, строка 33 · function

```
void UE::DatasmithImporter::FAutoReimportManager::Tick(float DeltaTime)
```

AST · строки 33–87

```
35 Если (!CanTriggerReimport())
37   Завершает вызов без значения
44 Объявляет — TSet<TSharedRef<FExternalSource>> PendingReimportSet;
45 Объявляет — TSharedPtr<FExternalSource> EnqueuedSourceToReimport;
46 Цикл с условием — while (PendingReimportQueue.Dequeue(EnqueuedSourceToReimport))
48   Вызывает PendingReimportSet.Add(EnqueuedSourceToReimport.ToSharedRef())
51 Перебор — for (const TSharedRef<FExternalSource>& ExternalSourceToReimport : PendingReimportSet)
53   Вызывает TriggerAutoReimportOnExternalSource(ExternalSourceToReimport)
57 Объявляет — TSharedPtr<FExternalSource> InvalidedSourcePtr;
58 Цикл с условием — while (PendingInvalidateQueue.Dequeue(InvalidedSourcePtr))
60   Объявляет — TSharedRef<FExternalSource> InvalidedSource(InvalidedSourcePtr.ToSharedRef());
61   Объявляет — TArray<TSharedRef<FAutoReimportInfo>> AutoReimportInfoList;
62   Вызывает AutoReimportExternalSourcesMap.MultiFind(InvalidedSource, AutoReimportInfoList)
63   Вызывает AutoReimportExternalSourcesMap.Remove(InvalidedSource)
65   Перебор — for (const TSharedRef<FAutoReimportInfo>& AutoReimportInfo : AutoReimportInfoList)
67     Объявляет — UObject* Asset = AutoReimportInfo->TargetObject.Get();
71     Вызывает AutoReimportObjectsMap.Remove(Asset)
72     Вызывает PendingAutoReimportObjects.Add(Asset)
78 Объявляет — TArray<TSoftObjectPtr<UObject>> AutoReimportObjectListCopy(PendingAutoReimportObjects.Array());
79 Перебор — for (const TSoftObjectPtr<UObject>& Object : AutoReimportObjectListCopy)
81   Если (Object.IsValid())
83     Вызывает EnableAssetAutoReimport(Object.Get())
```

<a id="sym-196263"></a>

## UE::DatasmithImporter::FAutoReimportManager::GetStatId

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/AutoReimportManager.cpp, строка 89 · function

```
TStatId UE::DatasmithImporter::FAutoReimportManager::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAutoReimportManager, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAutoReimportManager, STATGROUP_Tickables)
```

<a id="sym-196264"></a>

## UE::DatasmithImporter::FAutoReimportManager::CanTriggerReimport

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/AutoReimportManager.cpp, строка 95 · function

```
bool UE::DatasmithImporter::FAutoReimportManager::CanTriggerReimport() const
```

AST · строки 95–106

```
97 Если (!ensure(IsInGameThread()) || UE::IsSavingPackage(nullptr) || IsGarbageCollecting() || (GIsEditor && FApp::IsGame()))
102   Возвращает false
105 Возвращает true
```

<a id="sym-196265"></a>

## UE::DatasmithImporter::FAutoReimportManager::IsAssetAutoReimportEnabled

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/AutoReimportManager.cpp, строка 108 · function

```
bool UE::DatasmithImporter::FAutoReimportManager::IsAssetAutoReimportEnabled(UObject * InAsset) const
```

AST · строки 108–111

```
110 Возвращает AutoReimportObjectsMap.Contains(InAsset) || PendingAutoReimportObjects.Contains(InAsset)
```

<a id="sym-196266"></a>

## UE::DatasmithImporter::FAutoReimportManager::SetAssetAutoReimport

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/AutoReimportManager.cpp, строка 113 · function

```
bool UE::DatasmithImporter::FAutoReimportManager::SetAssetAutoReimport(UObject * InAsset,bool bEnabled)
```

AST · строки 113–116

```
115 Возвращает bEnabled ? EnableAssetAutoReimport(InAsset) : DisableAssetAutoReimport(InAsset)
```

<a id="sym-196267"></a>

## UE::DatasmithImporter::FAutoReimportManager::OnExternalSourceInvalidated

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/AutoReimportManager.cpp, строка 118 · function

```
void UE::DatasmithImporter::FAutoReimportManager::OnExternalSourceInvalidated(const TSharedRef<FExternalSource> & ExternalSource)
```

Передаёт управление PendingInvalidateQueue.Enqueue с аргументами ExternalSource. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает PendingInvalidateQueue.Enqueue(ExternalSource)
```

<a id="sym-196268"></a>

## UE::DatasmithImporter::FAutoReimportManager::EnableAssetAutoReimport

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/AutoReimportManager.cpp, строка 123 · function

```
bool UE::DatasmithImporter::FAutoReimportManager::EnableAssetAutoReimport(UObject * InAsset)
```

AST · строки 123–159

```
126 Объявляет — FAssetData AssetData(InAsset);
127 Объявляет — const FSourceUri Uri = FSourceUri::FromAssetData(AssetData);
129 Если (Uri.IsValid() && !AutoReimportObjectsMap.Contains(InAsset))
131   Если (TSharedPtr<FExternalSource> ExternalSource = IExternalSourceModule::GetOrCreateExternalSource(Uri))
135     Объявляет — FDelegateHandle DelegateHandle = ExternalSource->OnExternalSourceChanged.AddRaw(this, &FAutoReimportManager::OnExternalSourceChanged);
137     Объявляет — TSharedRef<FExternalSource> ExternalSourceRef = ExternalSource.ToSharedRef();
138     Объявляет — TSharedRef<FAutoReimportInfo> AutoReimportInfo = MakeShared<FAutoReimportInfo>(InAsset, ExternalSourceRef, DelegateHandle);
140     Вызывает AutoReimportObjectsMap.Add(InAsset, AutoReimportInfo)
141     Вызывает AutoReimportExternalSourcesMap.Add(ExternalSourceRef, AutoReimportInfo)
143     Вызывает ExternalSource->AsyncLoad()
144     Вызывает PendingAutoReimportObjects.Remove(InAsset)
145     Возвращает true
147   Иначе
149     Объявляет — bool bIsAlreadySet = false;
150     Вызывает PendingAutoReimportObjects.Add(InAsset, &bIsAlreadySet)
151     Если (!bIsAlreadySet)
153       Возвращает true
158 Возвращает false
```

<a id="sym-196269"></a>

## UE::DatasmithImporter::FAutoReimportManager::DisableAssetAutoReimport

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/AutoReimportManager.cpp, строка 161 · function

```
bool UE::DatasmithImporter::FAutoReimportManager::DisableAssetAutoReimport(UObject * InAsset)
```

AST · строки 161–179

```
164 Если (const TSharedRef<FAutoReimportInfo>* AutoReimportInfoPtr = AutoReimportObjectsMap.Find(InAsset))
167   Объявляет — const TSharedRef<FAutoReimportInfo> AutoReimportInfo(*AutoReimportInfoPtr);
169   Вызывает AutoReimportInfo->ExternalSource->OnExternalSourceChanged.Remove(AutoReimportInfo->ImportDelegateHandle)
170   Вызывает AutoReimportObjectsMap.Remove(InAsset)
171   Вызывает AutoReimportExternalSourcesMap.RemoveSingle(AutoReimportInfo->ExternalSource, AutoReimportInfo)
173 Иначе
175   Вызывает PendingAutoReimportObjects.Remove(InAsset)
178 Возвращает true
```

<a id="sym-196270"></a>

## UE::DatasmithImporter::FAutoReimportManager::UpdateModifiedRegisteredAsset

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/AutoReimportManager.cpp, строка 181 · function

```
void UE::DatasmithImporter::FAutoReimportManager::UpdateModifiedRegisteredAsset(UObject * InAsset)
```

AST · строки 181–207

```
183 Если (!IsAssetAutoReimportEnabled(InAsset))
186   Завершает вызов без значения
189 Объявляет — const FAssetData AssetData(InAsset);
190 Объявляет — const FSourceUri Uri = FSourceUri::FromAssetData(AssetData);
191 Объявляет — const TSharedPtr<FExternalSource> UpdatedExternalSource = Uri.IsValid() ? IExternalSourceModule::GetOrCreateExternalSource(Uri) : nullptr;
192 Если (!UpdatedExternalSource)
195   Вызывает DisableAssetAutoReimport(InAsset)
196   Завершает вызов без значения
199 Объявляет — const bool bHasDirectLinkSourceChanged = AutoReimportObjectsMap.FindChecked(InAsset)->ExternalSource != UpdatedExternalSource;
200 Если (bHasDirectLinkSourceChanged)
204   Вызывает DisableAssetAutoReimport(InAsset)
205   Вызывает EnableAssetAutoReimport(InAsset)
```

<a id="sym-196271"></a>

## UE::DatasmithImporter::FAutoReimportManager::OnExternalSourceChanged

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/AutoReimportManager.cpp, строка 209 · function

```
void UE::DatasmithImporter::FAutoReimportManager::OnExternalSourceChanged(const TSharedRef<FExternalSource> & ExternalSource)
```

Передаёт управление PendingReimportQueue.Enqueue с аргументами ExternalSource. Сам вызов записан как отдельная инструкция.

AST · строки 209–213

```
212 Вызывает PendingReimportQueue.Enqueue(ExternalSource)
```

<a id="sym-196272"></a>

## UE::DatasmithImporter::FAutoReimportManager::TriggerAutoReimportOnExternalSource

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/AutoReimportManager.cpp, строка 215 · function

```
void UE::DatasmithImporter::FAutoReimportManager::TriggerAutoReimportOnExternalSource(const TSharedRef<FExternalSource> & ExternalSource)
```

AST · строки 215–231

```
217 Объявляет — TArray<TSharedRef<FAutoReimportInfo>> AutoReimportInfos;
218 Вызывает AutoReimportExternalSourcesMap.MultiFind(ExternalSource, AutoReimportInfos)
219 Если (AutoReimportInfos.Num() == 0)
221   Завершает вызов без значения
224 Перебор — for (const TSharedRef<FAutoReimportInfo>& AutoReimportInfo : AutoReimportInfos)
226   Если (UObject* Asset = AutoReimportInfo->TargetObject.Get())
228     Вызывает TriggerAutoReimportOnAsset(AutoReimportInfo->TargetObject.Get())
```

<a id="sym-196273"></a>

## UE::DatasmithImporter::FAutoReimportManager::TriggerAutoReimportOnAsset

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/AutoReimportManager.cpp, строка 233 · function

```
void UE::DatasmithImporter::FAutoReimportManager::TriggerAutoReimportOnAsset(UObject * Asset)
```

AST · строки 233–251

```
235 Объявляет — const FAssetData AssetData(Asset);
236 Объявляет — const FSourceUri Uri = FSourceUri::FromAssetData(AssetData);
239 Если (Uri.IsValid())
241   Ветка препроцессора — #if WITH_EDITOR
242     Вызывает FReimportManager::Instance()->Reimport(Asset, /*bAskForNewFileIfMissing*/ false, /*bShowNotification*/ true, /*PreferredReimportFile*/ TEXT(""), /*SpecifiedReimportHandler */ nullptr, /*SourceFileIndex*/ INDEX_NONE, /*bForceNewFile*/ false, /*bAutomated*/ true)
243     Ветка препроцессора — #else
247 Иначе
249   Вызывает DisableAssetAutoReimport(Asset)
```

<a id="sym-196274"></a>

## UE::DatasmithImporter::FAutoReimportManager::Tick

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/AutoReimportManager.h, строка 25 · prototype

```
void UE::DatasmithImporter::FAutoReimportManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0197.md#sym-196262)

Комментарий исходника

```
Begin FTickableGameObject Interface
```

<a id="sym-196275"></a>

## UE::DatasmithImporter::FAutoReimportManager::IsTickable

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/AutoReimportManager.h, строка 26 · function

```
bool UE::DatasmithImporter::FAutoReimportManager::IsTickable() const
```

AST · строки 26–26

```
26 Возвращает PendingAutoReimportObjects.Num() > 0 || !PendingReimportQueue.IsEmpty() || !PendingInvalidateQueue.IsEmpty()
```

<a id="sym-196276"></a>

## UE::DatasmithImporter::FAutoReimportManager::GetStatId

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/AutoReimportManager.h, строка 27 · prototype

```
TStatId UE::DatasmithImporter::FAutoReimportManager::GetStatId() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196263)

<a id="sym-196277"></a>

## UE::DatasmithImporter::FAutoReimportManager::IsTickableWhenPaused

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/AutoReimportManager.h, строка 28 · function

```
bool UE::DatasmithImporter::FAutoReimportManager::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-196278"></a>

## UE::DatasmithImporter::FAutoReimportManager::IsTickableInEditor

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/AutoReimportManager.h, строка 29 · function

```
bool UE::DatasmithImporter::FAutoReimportManager::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-196279"></a>

## UE::DatasmithImporter::FAutoReimportManager::IsAssetAutoReimportEnabled

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/AutoReimportManager.h, строка 32 · prototype

```
bool UE::DatasmithImporter::FAutoReimportManager::IsAssetAutoReimportEnabled(UObject * InAsset) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196265)

<a id="sym-196280"></a>

## UE::DatasmithImporter::FAutoReimportManager::SetAssetAutoReimport

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/AutoReimportManager.h, строка 34 · prototype

```
bool UE::DatasmithImporter::FAutoReimportManager::SetAssetAutoReimport(UObject * InAsset,bool bEnabled)
```

[Разбор связанной реализации](symbols-0197.md#sym-196266)

<a id="sym-196281"></a>

## UE::DatasmithImporter::FAutoReimportManager::OnExternalSourceInvalidated

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/AutoReimportManager.h, строка 36 · prototype

```
void UE::DatasmithImporter::FAutoReimportManager::OnExternalSourceInvalidated(const TSharedRef<FExternalSource> & ExternalSource)
```

[Разбор связанной реализации](symbols-0197.md#sym-196267)

<a id="sym-196282"></a>

## UE::DatasmithImporter::FAutoReimportManager::UpdateModifiedRegisteredAsset

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/AutoReimportManager.h, строка 42 · prototype

```
void UE::DatasmithImporter::FAutoReimportManager::UpdateModifiedRegisteredAsset(UObject * InAsset)
```

[Разбор связанной реализации](symbols-0197.md#sym-196270)

Комментарий исходника

```
Update the internal registration a given asset registered for auto-reimport.
Modified assets may no longer have a DirectLink source and we must keep track of such changes.
```

<a id="sym-196283"></a>

## UE::DatasmithImporter::FAutoReimportManager::CanTriggerReimport

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/AutoReimportManager.h, строка 46 · prototype

```
bool UE::DatasmithImporter::FAutoReimportManager::CanTriggerReimport() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196264)

<a id="sym-196284"></a>

## UE::DatasmithImporter::FAutoReimportManager::EnableAssetAutoReimport

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/AutoReimportManager.h, строка 48 · prototype

```
bool UE::DatasmithImporter::FAutoReimportManager::EnableAssetAutoReimport(UObject * InAsset)
```

[Разбор связанной реализации](symbols-0197.md#sym-196268)

<a id="sym-196285"></a>

## UE::DatasmithImporter::FAutoReimportManager::DisableAssetAutoReimport

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/AutoReimportManager.h, строка 50 · prototype

```
bool UE::DatasmithImporter::FAutoReimportManager::DisableAssetAutoReimport(UObject * InAsset)
```

[Разбор связанной реализации](symbols-0197.md#sym-196269)

<a id="sym-196286"></a>

## UE::DatasmithImporter::FAutoReimportManager::OnExternalSourceChanged

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/AutoReimportManager.h, строка 52 · prototype

```
void UE::DatasmithImporter::FAutoReimportManager::OnExternalSourceChanged(const TSharedRef<FExternalSource> & ExternalSource)
```

[Разбор связанной реализации](symbols-0197.md#sym-196271)

<a id="sym-196287"></a>

## UE::DatasmithImporter::FAutoReimportManager::TriggerAutoReimportOnExternalSource

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/AutoReimportManager.h, строка 54 · prototype

```
void UE::DatasmithImporter::FAutoReimportManager::TriggerAutoReimportOnExternalSource(const TSharedRef<FExternalSource> & ExternalSource)
```

[Разбор связанной реализации](symbols-0197.md#sym-196272)

<a id="sym-196288"></a>

## UE::DatasmithImporter::FAutoReimportManager::TriggerAutoReimportOnAsset

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/AutoReimportManager.h, строка 56 · prototype

```
void UE::DatasmithImporter::FAutoReimportManager::TriggerAutoReimportOnAsset(UObject * Asset)
```

[Разбор связанной реализации](symbols-0197.md#sym-196273)

<a id="sym-196289"></a>

## UE::DatasmithImporter::FDirectLinkAssetObserver::FDirectLinkAssetObserver

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkAssetObserver.cpp, строка 15 · function

```
UE::DatasmithImporter::FDirectLinkAssetObserver::FDirectLinkAssetObserver(FDirectLinkManager & InManager)
```

AST · строки 15–25

```
16 Инициализирует — : Manager(InManager)
18 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get();
19 Вызывает AssetRegistry.OnAssetRemoved().AddRaw(this, &FDirectLinkAssetObserver::AssetRemovedEvent)
20 Вызывает AssetRegistry.OnAssetUpdated().AddRaw(this, &FDirectLinkAssetObserver::AssetUpdatedEvent)
22 Ветка препроцессора — #if WITH_EDITOR
23   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddRaw(this, &FDirectLinkAssetObserver::OnObjectPropertyChanged)
```

<a id="sym-196290"></a>

## UE::DatasmithImporter::FDirectLinkAssetObserver::~FDirectLinkAssetObserver

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkAssetObserver.cpp, строка 27 · function

```
UE::DatasmithImporter::FDirectLinkAssetObserver::~FDirectLinkAssetObserver()
```

AST · строки 27–39

```
29 Если (FModuleManager::Get().IsModuleLoaded(AssetRegistryConstants::ModuleName))
31   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get();
32   Вызывает AssetRegistry.OnAssetRemoved().RemoveAll(this)
33   Вызывает AssetRegistry.OnAssetUpdated().RemoveAll(this)
36 Ветка препроцессора — #if WITH_EDITOR
37   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
```

<a id="sym-196291"></a>

## UE::DatasmithImporter::FDirectLinkAssetObserver::AssetRemovedEvent

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkAssetObserver.cpp, строка 41 · function

```
void UE::DatasmithImporter::FDirectLinkAssetObserver::AssetRemovedEvent(const FAssetData & AssetData)
```

AST · строки 41–53

```
43 Объявляет — const FAssetTagValueRef ValueRef = AssetData.TagsAndValues.FindTag(FSourceUri::GetAssetDataTag());
45 Если (ValueRef.IsSet() && ValueRef.GetValue().StartsWith(FDirectLinkUriResolver::GetDirectLinkScheme()))
47   Объявляет — UObject* DirectLinkAsset = AssetData.GetAsset();
48   Если (DirectLinkAsset)
50     Вызывает Manager.SetAssetAutoReimport(DirectLinkAsset, false)
```

<a id="sym-196292"></a>

## UE::DatasmithImporter::FDirectLinkAssetObserver::AssetUpdatedEvent

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkAssetObserver.cpp, строка 55 · function

```
void UE::DatasmithImporter::FDirectLinkAssetObserver::AssetUpdatedEvent(const FAssetData & AssetData)
```

AST · строки 55–64

```
57 Если (AssetData.IsAssetLoaded())
59   Если (UObject* UpdatedAsset = AssetData.GetAsset())
61     Вызывает Manager.UpdateModifiedRegisteredAsset(UpdatedAsset)
```

<a id="sym-196293"></a>

## UE::DatasmithImporter::FDirectLinkAssetObserver::OnObjectPropertyChanged

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkAssetObserver.cpp, строка 66 · function

```
void UE::DatasmithImporter::FDirectLinkAssetObserver::OnObjectPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление Manager.UpdateModifiedRegisteredAsset с аргументами ObjectBeingModified. Сам вызов записан как отдельная инструкция.

AST · строки 66–70

```
69 Вызывает Manager.UpdateModifiedRegisteredAsset(ObjectBeingModified)
```

<a id="sym-196294"></a>

## UE::DatasmithImporter::FDirectLinkAssetObserver::FDirectLinkAssetObserver

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkAssetObserver.h, строка 20 · prototype

```
UE::DatasmithImporter::FDirectLinkAssetObserver::FDirectLinkAssetObserver(FDirectLinkManager & Manager)
```

[Разбор связанной реализации](symbols-0197.md#sym-196289)

<a id="sym-196295"></a>

## UE::DatasmithImporter::FDirectLinkAssetObserver::~FDirectLinkAssetObserver

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkAssetObserver.h, строка 22 · prototype

```
UE::DatasmithImporter::FDirectLinkAssetObserver::~FDirectLinkAssetObserver()
```

[Разбор связанной реализации](symbols-0197.md#sym-196290)

<a id="sym-196296"></a>

## UE::DatasmithImporter::FDirectLinkAssetObserver::AssetRemovedEvent

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkAssetObserver.h, строка 25 · prototype

```
void UE::DatasmithImporter::FDirectLinkAssetObserver::AssetRemovedEvent(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0197.md#sym-196291)

<a id="sym-196297"></a>

## UE::DatasmithImporter::FDirectLinkAssetObserver::AssetUpdatedEvent

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkAssetObserver.h, строка 27 · prototype

```
void UE::DatasmithImporter::FDirectLinkAssetObserver::AssetUpdatedEvent(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0197.md#sym-196292)

<a id="sym-196298"></a>

## UE::DatasmithImporter::FDirectLinkAssetObserver::OnObjectPropertyChanged

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkAssetObserver.h, строка 29 · prototype

```
void UE::DatasmithImporter::FDirectLinkAssetObserver::OnObjectPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0197.md#sym-196293)

<a id="sym-196299"></a>

## UDirectLinkExtensionBlueprintLibrary::GetAvailableDirectLinkSourcesUri

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkExtensionBlueprintLibrary.cpp, строка 11 · function

```
TArray<FString> UDirectLinkExtensionBlueprintLibrary::GetAvailableDirectLinkSourcesUri()
```

AST · строки 11–25

```
13 Объявляет — using namespace UE::DatasmithImporter;
15 Объявляет — TArray<FString> SourceUris;
16 Объявляет — const IDirectLinkManager& Manager = IDirectLinkExtensionModule::Get().GetManager();
17 Объявляет — const TArray<TSharedRef<FDirectLinkExternalSource>> ExternalSources = Manager.GetExternalSourceList();
19 Перебор — for (const TSharedRef<FDirectLinkExternalSource>& ExternalSource : ExternalSources)
21   Вызывает SourceUris.Add(ExternalSource->GetSourceUri().ToString())
24 Возвращает SourceUris
```

<a id="sym-196300"></a>

## UDirectLinkExtensionBlueprintLibrary::ParseDirectLinkSourceUri

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkExtensionBlueprintLibrary.cpp, строка 27 · function

```
bool UDirectLinkExtensionBlueprintLibrary::ParseDirectLinkSourceUri(const FString & SourceUriString,FString & OutComputerName,FString & OutEndpointName,FString & OutExecutableName,FString & OutSourceName)
```

AST · строки 27–43

```
29 Объявляет — using namespace UE::DatasmithImporter;
31 Объявляет — const FSourceUri SourceUri(SourceUriString);
32 Если (TOptional<FDirectLinkSourceDescription> SourceDescription = FDirectLinkUriResolver::TryParseDirectLinkUri(SourceUri))
34   Записывает в OutComputerName значение SourceDescription->ComputerName
35   Записывает в OutEndpointName значение SourceDescription->EndpointName
36   Записывает в OutExecutableName значение SourceDescription->ExecutableName
37   Записывает в OutSourceName значение SourceDescription->SourceName
39   Возвращает true
42 Возвращает false
```

<a id="sym-196301"></a>

## UE::DatasmithImporter::FDirectLinkExtensionModule::StartupModule

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkExtensionModule.cpp, строка 21 · function

```
void UE::DatasmithImporter::FDirectLinkExtensionModule::StartupModule()
```

AST · строки 21–27

```
24 Вызывает FDirectLinkManager::GetInstance()
25 Объявляет — IUriManager& UriManager = IExternalSourceModule::Get().GetManager();
26 Вызывает UriManager.RegisterResolver(DirectLinkUriResolverName, MakeShared<FDirectLinkUriResolver>())
```

<a id="sym-196302"></a>

## UE::DatasmithImporter::FDirectLinkExtensionModule::ShutdownModule

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkExtensionModule.cpp, строка 29 · function

```
void UE::DatasmithImporter::FDirectLinkExtensionModule::ShutdownModule()
```

AST · строки 29–38

```
31 Если (IExternalSourceModule::IsAvailable())
33   Объявляет — IUriManager& UriManager = IExternalSourceModule::Get().GetManager();
34   Вызывает UriManager.UnregisterResolver(DirectLinkUriResolverName)
37 Вызывает FDirectLinkManager::ResetInstance()
```

<a id="sym-196303"></a>

## UE::DatasmithImporter::FDirectLinkExtensionModule::GetManager

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkExtensionModule.cpp, строка 40 · function

```
IDirectLinkManager & UE::DatasmithImporter::FDirectLinkExtensionModule::GetManager() const
```

Возвращает результат FDirectLinkManager::GetInstance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 40–43

```
42 Возвращает FDirectLinkManager::GetInstance()
```

<a id="sym-196304"></a>

## UE::DatasmithImporter::FDirectLinkExtensionModule::OverwriteUriResolver

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkExtensionModule.cpp, строка 45 · function

```
void UE::DatasmithImporter::FDirectLinkExtensionModule::OverwriteUriResolver(const TSharedRef<UE::DatasmithImporter::IUriResolver> & UriResolver)
```

AST · строки 45–53

```
47 Объявляет — IUriManager& UriManager = IExternalSourceModule::Get().GetManager();
50 Вызывает UriManager.UnregisterResolver(DirectLinkUriResolverName)
52 Вызывает UriManager.RegisterResolver(DirectLinkUriResolverName, UriResolver)
```

<a id="sym-196305"></a>

## IMPLEMENT_MODULE

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkExtensionModule.cpp, строка 58 · prototype

```
IMPLEMENT_MODULE(UE::DatasmithImporter::FDirectLinkExtensionModule,DirectLinkExtension)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-196306"></a>

## UE::DatasmithImporter::FInternalDirectLinkSceneReceiverWrapper::FInternalDirectLinkSceneReceiverWrapper

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkExternalSource.cpp, строка 27 · function

```
UE::DatasmithImporter::FInternalDirectLinkSceneReceiverWrapper::FInternalDirectLinkSceneReceiverWrapper(const TSharedRef<DirectLink::ISceneReceiver> & InSceneReceiver,const TSharedRef<FDirectLinkExternalSource> & InDirectLinkExternalSource)
```

AST · строки 27–30

```
28 Инициализирует — : SceneReceiver(InSceneReceiver) , DirectLinkExternalSource(InDirectLinkExternalSource)
30 Пустое тело функции.
```

<a id="sym-196307"></a>

## UE::DatasmithImporter::FInternalDirectLinkSceneReceiverWrapper::FinalSnapshot

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkExternalSource.cpp, строка 32 · function

```
void UE::DatasmithImporter::FInternalDirectLinkSceneReceiverWrapper::FinalSnapshot(const DirectLink::FSceneSnapshot & SceneSnapshot)
```

AST · строки 32–46

```
34 Вызывает SceneReceiver->FinalSnapshot(SceneSnapshot)
35 Если (TSharedPtr<FDirectLinkExternalSource> PinnedExternalSource = DirectLinkExternalSource.Pin())
37   Если (TSharedPtr<IDatasmithScene> Scene = PinnedExternalSource->GetDatasmithScene())
40     Вызывает PinnedExternalSource->TranslatorLoadScene(Scene.ToSharedRef())
43   Записывает в PinnedExternalSource->CachedHash значение GenerateSceneSnapshotHash(SceneSnapshot)
44   Вызывает PinnedExternalSource->TriggerOnExternalSourceChanged()
```

<a id="sym-196308"></a>

## UE::DatasmithImporter::FInternalDirectLinkSceneReceiverWrapper::GenerateSceneSnapshotHash

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkExternalSource.cpp, строка 50 · function

```
FMD5Hash UE::DatasmithImporter::FInternalDirectLinkSceneReceiverWrapper::GenerateSceneSnapshotHash(const DirectLink::FSceneSnapshot & SceneSnapshot)
```

AST · строки 50–66

```
52 Объявляет — using namespace DirectLink;
53 Объявляет — FMD5Hash Hash;
54 Объявляет — FMD5 SceneMD5Hash;
56 Вызывает SceneMD5Hash.Update((uint8*)&SceneSnapshot.SceneId, sizeof(FSceneGraphId))
57 Перебор — for (const TPair<FSceneGraphId, TSharedRef<FElementSnapshot>>& ElementPair : SceneSnapshot.Elements)
59   Объявляет — FElementHash ElementHash(ElementPair.Value->GetHash());
60   Вызывает SceneMD5Hash.Update((uint8*)&ElementPair.Key, sizeof(FSceneGraphId))
61   Вызывает SceneMD5Hash.Update((uint8*)&ElementHash, sizeof(FElementHash))
64 Вызывает Hash.Set(SceneMD5Hash)
65 Возвращает Hash
```

<a id="sym-196309"></a>

## UE::DatasmithImporter::FDirectLinkExternalSource::~FDirectLinkExternalSource

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkExternalSource.cpp, строка 72 · function

```
UE::DatasmithImporter::FDirectLinkExternalSource::~FDirectLinkExternalSource()
```

AST · строки 72–75

```
74 Вызывает ensureMsgf(!DestinationHandle.IsValid(), TEXT("Invalidate() was not called before the FDirectLinkExternalSource destruction. This may have left dangling pointers in the Endpoint."))
```

<a id="sym-196310"></a>

## UE::DatasmithImporter::FDirectLinkExternalSource::GetCapabilities

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkExternalSource.cpp, строка 77 · function

```
FExternalSourceCapabilities UE::DatasmithImporter::FDirectLinkExternalSource::GetCapabilities() const
```

AST · строки 77–83

```
79 Объявляет — FExternalSourceCapabilities Capabilities;
80 Записывает в Capabilities.bSupportAsynchronousLoading значение true
82 Возвращает Capabilities
```

<a id="sym-196311"></a>

## UE::DatasmithImporter::FDirectLinkExternalSource::Initialize

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkExternalSource.cpp, строка 85 · function

```
void UE::DatasmithImporter::FDirectLinkExternalSource::Initialize(const FString & InSourceName,const FGuid & InSourceHandle,const FGuid & InDestinationHandle)
```

AST · строки 85–90

```
87 Записывает в SourceName значение InSourceName
88 Записывает в SourceHandle значение InSourceHandle
89 Записывает в DestinationHandle значение InDestinationHandle
```

<a id="sym-196312"></a>

## UE::DatasmithImporter::FDirectLinkExternalSource::OpenStream

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkExternalSource.cpp, строка 92 · function

```
bool UE::DatasmithImporter::FDirectLinkExternalSource::OpenStream()
```

AST · строки 92–106

```
94 Объявляет — using namespace DirectLink;
96 Если (SourceHandle.IsValid() && DestinationHandle.IsValid())
98   Объявляет — const FEndpoint::EOpenStreamResult Result = FDirectLinkManager::GetInstance().GetEndpoint().OpenStream(SourceHandle, DestinationHandle);
100   Записывает в bIsStreamOpen значение Result == FEndpoint::EOpenStreamResult::Opened || Result == FEndpoint::EOpenStreamResult::AlreadyOpened
102   Возвращает bIsStreamOpen
105 Возвращает false
```

<a id="sym-196313"></a>

## UE::DatasmithImporter::FDirectLinkExternalSource::CloseStream

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkExternalSource.cpp, строка 108 · function

```
void UE::DatasmithImporter::FDirectLinkExternalSource::CloseStream()
```

AST · строки 108–115

```
110 Если (SourceHandle.IsValid() && DestinationHandle.IsValid())
112   Вызывает FDirectLinkManager::GetInstance().GetEndpoint().CloseStream(SourceHandle, DestinationHandle)
113   Записывает в bIsStreamOpen значение false
```

<a id="sym-196314"></a>

## UE::DatasmithImporter::FDirectLinkExternalSource::Invalidate

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkExternalSource.cpp, строка 117 · function

```
void UE::DatasmithImporter::FDirectLinkExternalSource::Invalidate()
```

AST · строки 117–124

```
119 Вызывает CloseStream()
120 Вызывает FDirectLinkManager::GetInstance().GetEndpoint().RemoveDestination(DestinationHandle)
122 Вызывает ClearOnExternalSourceLoadedDelegates()
123 Вызывает DestinationHandle.Invalidate()
```

<a id="sym-196315"></a>

## UE::DatasmithImporter::FDirectLinkExternalSource::GetSceneReceiver

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkExternalSource.cpp, строка 126 · function

```
TSharedPtr<DirectLink::ISceneReceiver> UE::DatasmithImporter::FDirectLinkExternalSource::GetSceneReceiver(const DirectLink::IConnectionRequestHandler::FSourceInformation & Source)
```

AST · строки 126–137

```
128 Если (!InternalSceneReceiver)
130   Если (TSharedPtr<DirectLink::ISceneReceiver> SceneReceiver = GetSceneReceiverInternal(Source))
132     Записывает в InternalSceneReceiver значение MakeShared<FInternalDirectLinkSceneReceiverWrapper>(SceneReceiver.ToSharedRef(), StaticCastSharedRef<FDirectLinkExternalSource>(AsShared()))
136 Возвращает InternalSceneReceiver
```

<a id="sym-196316"></a>

## UE::DatasmithImporter::FDirectLinkExternalSource::StartAsyncLoad

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkExternalSource.cpp, строка 139 · function

```
bool UE::DatasmithImporter::FDirectLinkExternalSource::StartAsyncLoad()
```

AST · строки 139–153

```
141 Если (!IsAvailable())
143   Возвращает false
146 Если (!IsStreamOpen())
148   Возвращает OpenStream()
152 Возвращает true
```

<a id="sym-196317"></a>

## DEFINE_LOG_CATEGORY

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogDirectLinkManager)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-196318"></a>

## UE::DatasmithImporter::FDirectLinkAutoReconnectManager::FDirectLinkAutoReconnectManager

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.cpp, строка 25 · function

```
UE::DatasmithImporter::FDirectLinkAutoReconnectManager::FDirectLinkAutoReconnectManager(FDirectLinkManager & InManager)
```

AST · строки 25–36

```
26 Инициализирует — : Manager(InManager) , bShouldRun(true)
29 Если (const UDirectLinkExtensionSettings* DefaultSettings = GetDefault<UDirectLinkExtensionSettings>())
31   Записывает в bAutoReconnectEnabled значение DefaultSettings->bAutoReconnect
32   Записывает в ReconnectionDelayInSeconds значение DefaultSettings->ReconnectionDelayInSeconds
35 Вызывает FCoreDelegates::OnPreExit.AddRaw(this, &FDirectLinkAutoReconnectManager::Stop)
```

<a id="sym-196319"></a>

## UE::DatasmithImporter::FDirectLinkAutoReconnectManager::~FDirectLinkAutoReconnectManager

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.cpp, строка 38 · function

```
UE::DatasmithImporter::FDirectLinkAutoReconnectManager::~FDirectLinkAutoReconnectManager()
```

AST · строки 38–46

```
40 Вызывает FCoreDelegates::OnPreExit.RemoveAll(this)
41 Если (CompletedFuture.IsValid())
43   Вызывает Stop()
44   Вызывает CompletedFuture.Wait()
```

<a id="sym-196320"></a>

## UE::DatasmithImporter::FDirectLinkAutoReconnectManager::Start

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.cpp, строка 48 · function

```
bool UE::DatasmithImporter::FDirectLinkAutoReconnectManager::Start()
```

AST · строки 48–59

```
50 Если (bAutoReconnectEnabled && (!CompletedFuture.IsValid() || CompletedFuture.IsReady()))
52   Записывает в bShouldRun значение true
53   Записывает в CompletedFuture значение Async(EAsyncExecution::ThreadPool, [this]() { Run(); })
55   Возвращает true
58 Возвращает false
```

<a id="sym-196321"></a>

## UE::DatasmithImporter::FDirectLinkAutoReconnectManager::Start::__anond890915a0102

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.cpp, строка 53 · function

```
UE::DatasmithImporter::FDirectLinkAutoReconnectManager::Start::__anond890915a0102()
```

Лямбда AST · строки 53–53

```
53 Захват лямбды — [this]
53 Вызывает Run()
```

<a id="sym-196322"></a>

## UE::DatasmithImporter::FDirectLinkAutoReconnectManager::Stop

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.cpp, строка 61 · function

```
void UE::DatasmithImporter::FDirectLinkAutoReconnectManager::Stop()
```

Выполняет присваивание bShouldRun из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–64

```
63 Записывает в bShouldRun значение false
```

<a id="sym-196323"></a>

## UE::DatasmithImporter::FDirectLinkAutoReconnectManager::Run

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.cpp, строка 66 · function

```
void UE::DatasmithImporter::FDirectLinkAutoReconnectManager::Run()
```

AST · строки 66–96

```
68 Объявляет — const float CurrentTime = FPlatformTime::Seconds();
69 Объявляет — const float TimeSinceLastTry = CurrentTime - LastTryTime;
71 Если (TimeSinceLastTry < ReconnectionDelayInSeconds)
73   Вызывает FPlatformProcess::Sleep(ReconnectionDelayInSeconds - TimeSinceLastTry)
76 Объявляет — bool bHasSourceToReconnect = false;
78 Объявляет — FWriteScopeLock ReconnectionScopeLock(Manager.ReconnectionListLock);
79 Цикл — for (int32 Index = Manager.ExternalSourcesToReconnect.Num() - 1; Index >= 0; --Index)
81   Если (Manager.ExternalSourcesToReconnect[Index]->OpenStream())
83     Вызывает Manager.ExternalSourcesToReconnect.RemoveAtSwap(Index)
86 Записывает в bHasSourceToReconnect значение Manager.ExternalSourcesToReconnect.Num() > 0
89 Записывает в LastTryTime значение FPlatformTime::Seconds()
91 Если (bShouldRun && bHasSourceToReconnect)
94   Записывает в CompletedFuture значение Async(EAsyncExecution::ThreadPool, [this]() { Run(); })
```

<a id="sym-196324"></a>

## UE::DatasmithImporter::FDirectLinkAutoReconnectManager::Run::__anond890915a0202

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.cpp, строка 94 · function

```
UE::DatasmithImporter::FDirectLinkAutoReconnectManager::Run::__anond890915a0202()
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — [this]
94 Вызывает Run()
```

<a id="sym-196325"></a>

## UE::DatasmithImporter::FDirectLinkManager::FDirectLinkManager

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.cpp, строка 98 · function

```
UE::DatasmithImporter::FDirectLinkManager::FDirectLinkManager()
```

AST · строки 98–107

```
99 Инициализирует — : Endpoint(MakeUnique<DirectLink::FEndpoint>(TEXT("UE5-Editor"))) , AssetObserver(MakeUnique<FDirectLinkAssetObserver>(*this)) , ReconnectionManager(MakeUnique<FDirectLinkAutoReconnectManager>(*this)) , AutoReimportManger(MakeShared<FAutoReimportManager>())
104 Вызывает Endpoint->AddEndpointObserver(this)
106 Вызывает ensureMsgf(!Instance, TEXT("There can only be one instance of FDirectLinkManager."))
```

<a id="sym-196326"></a>

## UE::DatasmithImporter::FDirectLinkManager::~FDirectLinkManager

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.cpp, строка 109 · prototype

```
UE::DatasmithImporter::FDirectLinkManager::~FDirectLinkManager()
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-196327"></a>

## UE::DatasmithImporter::FDirectLinkManager::Clear

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.cpp, строка 111 · function

```
void UE::DatasmithImporter::FDirectLinkManager::Clear()
```

AST · строки 111–120

```
113 Вызывает Endpoint->RemoveEndpointObserver(this)
116 Перебор — for (const TPair<DirectLink::FSourceHandle, TSharedRef<FDirectLinkExternalSource>>& UriExternalSourcePair : DirectLinkSourceToExternalSourceMap)
118   Вызывает UriExternalSourcePair.Value->Invalidate()
```

<a id="sym-196328"></a>

## UE::DatasmithImporter::FDirectLinkManager::GetOrCreateExternalSource

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.cpp, строка 122 · function

```
TSharedPtr<FDirectLinkExternalSource> UE::DatasmithImporter::FDirectLinkManager::GetOrCreateExternalSource(const DirectLink::FSourceHandle & SourceHandle)
```

AST · строки 122–162

```
124 Если (TSharedRef<FDirectLinkExternalSource>* ExternalSourceEntry = DirectLinkSourceToExternalSourceMap.Find(SourceHandle))
127   Возвращает *ExternalSourceEntry
129 Иначе
129   Если (RegisteredExternalSourcesInfo.Num() > 0)
131     Объявляет — DirectLink::FRawInfo::FDataPointInfo* SourceDataPointInfo;
133     Объявляет — FRWScopeLock ScopeLock(RawInfoLock, FRWScopeLockType::SLT_ReadOnly);
134     Записывает в SourceDataPointInfo значение RawInfoCache.DataPointsInfo.Find(SourceHandle)
136     Объявляет — FSourceUri ExternalSourceUri(GetUriFromSourceHandle(SourceHandle));
138     Если (SourceDataPointInfo && ExternalSourceUri.IsValid())
140       Объявляет — const FString& SourceName = SourceDataPointInfo->Name;
141       Объявляет — const FString ExternalSourceName = FString::Printf(TEXT("%s_%s_ExternalSource"), *SourceName, *SourceHandle.ToString());
142       Объявляет — const DirectLink::IConnectionRequestHandler::FSourceInformation SourceInfo{ SourceHandle };
144       Перебор — for (const FDirectLinkExternalSourceRegisterInformation& RegisteredInfo : RegisteredExternalSourcesInfo)
146         Объявляет — TSharedRef<FDirectLinkExternalSource> SpawnedExternalSource = RegisteredInfo.SpawnFunction(ExternalSourceUri);
148         Если (SpawnedExternalSource->CanOpenNewConnection(SourceInfo))
150           Объявляет — const FGuid DestinationHandle = Endpoint->AddDestination(ExternalSourceName, DirectLink::EVisibility::Private, SpawnedExternalSource);
151           Вызывает SpawnedExternalSource->Initialize(SourceName, SourceHandle, DestinationHandle)
153           Вызывает DirectLinkSourceToExternalSourceMap.Add(SourceHandle, SpawnedExternalSource)
155           Возвращает SpawnedExternalSource
161 Возвращает nullptr
```

<a id="sym-196329"></a>

## UE::DatasmithImporter::FDirectLinkManager::GetOrCreateExternalSource

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.cpp, строка 164 · function

```
TSharedPtr<FDirectLinkExternalSource> UE::DatasmithImporter::FDirectLinkManager::GetOrCreateExternalSource(const FSourceUri & Uri)
```

AST · строки 164–193

```
166 Объявляет — DirectLink::FSourceHandle SourceHandle;
167 Объявляет — TSharedPtr<FDirectLinkExternalSource> ExternalSource;
169 Если (TOptional<FDirectLinkSourceDescription> SourceDescription = FDirectLinkUriResolver::TryParseDirectLinkUri(Uri))
172   Если (SourceDescription->SourceId)
174     Записывает в SourceHandle значение SourceDescription->SourceId.GetValue()
175     Если (SourceHandle.IsValid())
177       Записывает в ExternalSource значение GetOrCreateExternalSource(SourceHandle)
182   Если (!ExternalSource)
184     Записывает в SourceHandle значение ResolveSourceHandleFromDescription(SourceDescription.GetValue())
185     Если (SourceHandle.IsValid())
187       Записывает в ExternalSource значение GetOrCreateExternalSource(SourceHandle)
192 Возвращает ExternalSource
```

<a id="sym-196330"></a>

## UE::DatasmithImporter::FDirectLinkManager::ResolveSourceHandleFromDescription

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.cpp, строка 195 · function

```
DirectLink::FSourceHandle UE::DatasmithImporter::FDirectLinkManager::ResolveSourceHandleFromDescription(const FDirectLinkSourceDescription & SourceDescription) const
```

AST · строки 195–219

```
197 Объявляет — FRWScopeLock ScopeLock(RawInfoLock, FRWScopeLockType::SLT_ReadOnly);
199 Перебор — for (const auto& EndpointKeyValue : RawInfoCache.EndpointsInfo)
202   Если (EndpointKeyValue.Value.ComputerName == SourceDescription.ComputerName && EndpointKeyValue.Value.ExecutableName == SourceDescription.ExecutableName && EndpointKeyValue.Value.Name == SourceDescription.EndpointName)
206     Перебор — for (const DirectLink::FRawInfo::FDataPointId& SourceInfo : EndpointKeyValue.Value.Sources)
208       Если (SourceInfo.Name == SourceDescription.SourceName)
211         Возвращает SourceInfo.Id
218 Возвращает DirectLink::FSourceHandle()
```

<a id="sym-196331"></a>

## UE::DatasmithImporter::FDirectLinkManager::OnStateChanged

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.cpp, строка 221 · function

```
void UE::DatasmithImporter::FDirectLinkManager::OnStateChanged(const DirectLink::FRawInfo & RawInfo)
```

AST · строки 221–231

```
224 Объявляет — FRWScopeLock ScopeLock(RawInfoLock, FRWScopeLockType::SLT_Write);
225 Записывает в RawInfoCache значение RawInfo
228 Вызывает UpdateSourceCache()
230 Вызывает CancelEmptySourcesLoading()
```

<a id="sym-196332"></a>

## UE::DatasmithImporter::FDirectLinkManager::UpdateSourceCache

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.cpp, строка 233 · function

```
void UE::DatasmithImporter::FDirectLinkManager::UpdateSourceCache()
```

AST · строки 233–313

```
235 Объявляет — FRWScopeLock ScopeLock(RawInfoLock, FRWScopeLockType::SLT_ReadOnly);
238 Объявляет — TSet<DirectLink::FSourceHandle> InvalidExternalSourceIds;
239 Вызывает DirectLinkSourceToExternalSourceMap.GetKeys(InvalidExternalSourceIds)
241 Перебор — for (const TPair<FMessageAddress, DirectLink::FRawInfo::FEndpointInfo>& EndpointInfoPair : RawInfoCache.EndpointsInfo)
243   Если (!EndpointInfoPair.Value.bIsLocal)
245     Переходит к следующей итерации — continue;
248   Перебор — for (const DirectLink::FRawInfo::FDataPointId& DataPointId : EndpointInfoPair.Value.Sources)
250     Если (DataPointId.bIsPublic)
252       Если (GetOrCreateExternalSource(DataPointId.Id))
255         Вызывает InvalidExternalSourceIds.Remove(DataPointId.Id)
262 Объявляет — TSet<DirectLink::FDestinationHandle> ActiveStreamsSources;
263 Перебор — for (const DirectLink::FRawInfo::FStreamInfo& StreamInfo : RawInfoCache.StreamsInfo)
265   Если (!(StreamInfo.ConnectionState == DirectLink::EStreamConnectionState::Active || StreamInfo.ConnectionState == DirectLink::EStreamConnectionState::RequestSent))
268     Переходит к следующей итерации — continue;
271   Если (TSharedRef<FDirectLinkExternalSource>* ExternalSource = DirectLinkSourceToExternalSourceMap.Find(StreamInfo.Source))
273     Вызывает ActiveStreamsSources.Add(StreamInfo.Source)
278 Объявляет — FWriteScopeLock ReconnectionScopeLock(ReconnectionListLock);
280 Цикл — for (int32 SourceIndex = ExternalSourcesToReconnect.Num() - 1; SourceIndex >= 0; --SourceIndex)
283   Если (InvalidExternalSourceIds.Contains(ExternalSourcesToReconnect[SourceIndex]->GetSourceHandle()))
285     Вызывает ExternalSourcesToReconnect.RemoveAtSwap(SourceIndex)
289 Перебор — for (const TPair<FGuid, TSharedRef<FDirectLinkExternalSource>>& ExternalSourceKeyValue : DirectLinkSourceToExternalSourceMap)
291   Объявляет — const TSharedRef<FDirectLinkExternalSource>& ExternalSource = ExternalSourceKeyValue.Value;
293   Если (ExternalSource->IsStreamOpen() && !ActiveStreamsSources.Contains(ExternalSourceKeyValue.Key))
296     Вызывает ExternalSource->CloseStream()
298     Если (!ExternalSource->OpenStream())
301       Вызывает ExternalSourcesToReconnect.Add(ExternalSource)
302       Вызывает ReconnectionManager->Start()
309 Перебор — for (const DirectLink::FSourceHandle& SourceHandle : InvalidExternalSourceIds)
311   Вызывает InvalidateSource(SourceHandle)
```

<a id="sym-196333"></a>

## UE::DatasmithImporter::FDirectLinkManager::CancelEmptySourcesLoading

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.cpp, строка 315 · function

```
void UE::DatasmithImporter::FDirectLinkManager::CancelEmptySourcesLoading() const
```

AST · строки 315–341

```
317 Объявляет — FRWScopeLock ScopeLock(RawInfoLock, FRWScopeLockType::SLT_ReadOnly);
319 Перебор — for (const DirectLink::FRawInfo::FStreamInfo& StreamInfo : RawInfoCache.StreamsInfo)
321   Если (const TSharedRef<FDirectLinkExternalSource>* ExternalSourcePtr = DirectLinkSourceToExternalSourceMap.Find(StreamInfo.Source))
323     Объявляет — const TSharedRef<FDirectLinkExternalSource>& ExternalSource = *ExternalSourcePtr;
328     Объявляет — const bool bStreamIsEmpty = StreamInfo.ConnectionState == DirectLink::EStreamConnectionState::Active && !StreamInfo.CommunicationStatus.IsTransmitting() && StreamInfo.CommunicationStatus.TaskTotal == 0;
332     Если (bStreamIsEmpty && ExternalSource->IsAsyncLoading() && !ExternalSource->GetDatasmithScene().IsValid())
336       Вызывает ExternalSource->CancelAsyncLoad()
337       Вызывает UE_LOGF(LogDirectLinkManager, Warning, "The DirectLink source \"%ls\" could not be loaded: Nothing to synchronize. Make sure to do a DirectLink sync in your exporter.", *ExternalSource->GetSourceName())
```

<a id="sym-196334"></a>

## UE::DatasmithImporter::FDirectLinkManager::RegisterDirectLinkExternalSource

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.cpp, строка 343 · function

```
void UE::DatasmithImporter::FDirectLinkManager::RegisterDirectLinkExternalSource(FDirectLinkExternalSourceRegisterInformation && RegisterInformation)
```

AST · строки 343–346

```
345 Вызывает RegisteredExternalSourcesInfo.Add(MoveTemp(RegisterInformation))
```

<a id="sym-196335"></a>

## UE::DatasmithImporter::FDirectLinkManager::UnregisterDirectLinkExternalSource

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.cpp, строка 348 · function

```
void UE::DatasmithImporter::FDirectLinkManager::UnregisterDirectLinkExternalSource(FName InName)
```

AST · строки 348–358

```
350 Цикл — for (int32 InfoIndex = RegisteredExternalSourcesInfo.Num() - 1; InfoIndex >= 0; --InfoIndex)
352   Если (RegisteredExternalSourcesInfo[InfoIndex].Name == InName)
354     Вызывает RegisteredExternalSourcesInfo.RemoveAtSwap(InfoIndex)
355     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-196336"></a>

## UE::DatasmithImporter::FDirectLinkManager::GetEndpoint

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.cpp, строка 360 · function

```
DirectLink::FEndpoint & UE::DatasmithImporter::FDirectLinkManager::GetEndpoint()
```

Границы Ctags · строки 360–363

```
362 Возвращает *Endpoint.Get()
```

<a id="sym-196337"></a>

## UE::DatasmithImporter::FDirectLinkManager::InvalidateSource

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.cpp, строка 365 · function

```
void UE::DatasmithImporter::FDirectLinkManager::InvalidateSource(const DirectLink::FSourceHandle & InvalidSourceHandle)
```

AST · строки 365–372

```
367 Объявляет — TSharedRef<FDirectLinkExternalSource> DirectLinkExternalSource = DirectLinkSourceToExternalSourceMap.FindAndRemoveChecked(InvalidSourceHandle);
369 Вызывает AutoReimportManger->OnExternalSourceInvalidated(DirectLinkExternalSource)
371 Вызывает DirectLinkExternalSource->Invalidate()
```

<a id="sym-196338"></a>

## UE::DatasmithImporter::FDirectLinkManager::GetExternalSourceList

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.cpp, строка 374 · function

```
TArray<TSharedRef<FDirectLinkExternalSource>> UE::DatasmithImporter::FDirectLinkManager::GetExternalSourceList() const
```

AST · строки 374–379

```
376 Объявляет — TArray<TSharedRef<FDirectLinkExternalSource>> ExternalSources;
377 Вызывает DirectLinkSourceToExternalSourceMap.GenerateValueArray(ExternalSources)
378 Возвращает ExternalSources
```

<a id="sym-196339"></a>

## UE::DatasmithImporter::FDirectLinkManager::GetUriFromSourceHandle

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.cpp, строка 381 · function

```
FSourceUri UE::DatasmithImporter::FDirectLinkManager::GetUriFromSourceHandle(const DirectLink::FSourceHandle & SourceHandle)
```

AST · строки 381–399

```
383 Объявляет — FRWScopeLock ScopeLock(RawInfoLock, FRWScopeLockType::SLT_ReadOnly);
385 Если (const DirectLink::FRawInfo::FDataPointInfo* SourceInfo = RawInfoCache.DataPointsInfo.Find(SourceHandle))
387   Объявляет — const FString SourceName(SourceInfo->Name);
388   Если (DirectLink::FRawInfo::FEndpointInfo* EndpointInfo = RawInfoCache.EndpointsInfo.Find(SourceInfo->EndpointAddress))
390     Объявляет — const FString EndpointName(EndpointInfo->Name);
391     Объявляет — const FString UriPath(EndpointInfo->ComputerName / EndpointInfo->ExecutableName / EndpointInfo->Name / SourceName);
392     Объявляет — TMap<FString, FString> UriQuery = { {FDirectLinkUriResolver::GetSourceIdPropertyName(), LexToString(SourceHandle)} };
394     Возвращает FSourceUri(FDirectLinkUriResolver::GetDirectLinkScheme(), UriPath, UriQuery)
398 Возвращает FSourceUri()
```

<a id="sym-196340"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.h, строка 20 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDirectLinkManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-196341"></a>

## UE::DatasmithImporter::FDirectLinkAutoReconnectManager::FDirectLinkAutoReconnectManager

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.h, строка 32 · prototype

```
UE::DatasmithImporter::FDirectLinkAutoReconnectManager::FDirectLinkAutoReconnectManager(FDirectLinkManager & InManager)
```

[Разбор связанной реализации](symbols-0197.md#sym-196318)

<a id="sym-196342"></a>

## UE::DatasmithImporter::FDirectLinkAutoReconnectManager::~FDirectLinkAutoReconnectManager

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.h, строка 34 · prototype

```
UE::DatasmithImporter::FDirectLinkAutoReconnectManager::~FDirectLinkAutoReconnectManager()
```

[Разбор связанной реализации](symbols-0197.md#sym-196319)

<a id="sym-196343"></a>

## UE::DatasmithImporter::FDirectLinkAutoReconnectManager::Start

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.h, строка 36 · prototype

```
bool UE::DatasmithImporter::FDirectLinkAutoReconnectManager::Start()
```

[Разбор связанной реализации](symbols-0197.md#sym-196320)

<a id="sym-196344"></a>

## UE::DatasmithImporter::FDirectLinkAutoReconnectManager::Stop

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.h, строка 38 · prototype

```
void UE::DatasmithImporter::FDirectLinkAutoReconnectManager::Stop()
```

[Разбор связанной реализации](symbols-0197.md#sym-196322)

<a id="sym-196345"></a>

## UE::DatasmithImporter::FDirectLinkAutoReconnectManager::Run

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.h, строка 41 · prototype

```
void UE::DatasmithImporter::FDirectLinkAutoReconnectManager::Run()
```

[Разбор связанной реализации](symbols-0197.md#sym-196323)

<a id="sym-196346"></a>

## UE::DatasmithImporter::FDirectLinkManager::~FDirectLinkManager

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.h, строка 60 · prototype

```
UE::DatasmithImporter::FDirectLinkManager::~FDirectLinkManager()
```

[Разбор связанной реализации](symbols-0197.md#sym-196326)

<a id="sym-196347"></a>

## UE::DatasmithImporter::FDirectLinkManager::GetInstance

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.h, строка 65 · function

```
FDirectLinkManager & UE::DatasmithImporter::FDirectLinkManager::GetInstance()
```

Границы Ctags · строки 65–73

```
67 Если (!Instance)
69   Записывает в Instance значение TUniquePtr<FDirectLinkManager>(new FDirectLinkManager())
69   Операция — ;
70   Вызывает check(Instance)
72 Возвращает *Instance
```

<a id="sym-196348"></a>

## UE::DatasmithImporter::FDirectLinkManager::ResetInstance

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.h, строка 75 · function

```
void UE::DatasmithImporter::FDirectLinkManager::ResetInstance()
```

AST · строки 75–82

```
77 Если (Instance)
79   Вызывает Instance->Clear()
81 Вызывает Instance.Reset()
```

<a id="sym-196349"></a>

## UE::DatasmithImporter::FDirectLinkManager::OnStateChanged

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.h, строка 85 · prototype

```
void UE::DatasmithImporter::FDirectLinkManager::OnStateChanged(const DirectLink::FRawInfo & RawInfo)
```

[Разбор связанной реализации](symbols-0197.md#sym-196331)

Комментарий исходника

```
IEndpointObserver interface begin
```

<a id="sym-196350"></a>

## UE::DatasmithImporter::FDirectLinkManager::GetOrCreateExternalSource

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.h, строка 89 · prototype

```
TSharedPtr<FDirectLinkExternalSource> UE::DatasmithImporter::FDirectLinkManager::GetOrCreateExternalSource(const DirectLink::FSourceHandle & SourceHandle)
```

[Разбор связанной реализации](symbols-0197.md#sym-196328)

Комментарий исходника

```
IDirectLinkManager interface begin
```

<a id="sym-196351"></a>

## UE::DatasmithImporter::FDirectLinkManager::GetOrCreateExternalSource

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.h, строка 90 · prototype

```
TSharedPtr<FDirectLinkExternalSource> UE::DatasmithImporter::FDirectLinkManager::GetOrCreateExternalSource(const FSourceUri & Uri)
```

[Разбор связанной реализации](symbols-0197.md#sym-196329)

<a id="sym-196352"></a>

## UE::DatasmithImporter::FDirectLinkManager::GetEndpoint

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.h, строка 91 · prototype

```
DirectLink::FEndpoint & UE::DatasmithImporter::FDirectLinkManager::GetEndpoint()
```

[Разбор связанной реализации](symbols-0197.md#sym-196336)

<a id="sym-196353"></a>

## UE::DatasmithImporter::FDirectLinkManager::GetUriFromSourceHandle

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.h, строка 92 · prototype

```
FSourceUri UE::DatasmithImporter::FDirectLinkManager::GetUriFromSourceHandle(const DirectLink::FSourceHandle & SourceHandle)
```

[Разбор связанной реализации](symbols-0197.md#sym-196339)

<a id="sym-196354"></a>

## UE::DatasmithImporter::FDirectLinkManager::IsAssetAutoReimportEnabled

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.h, строка 94 · function

```
bool UE::DatasmithImporter::FDirectLinkManager::IsAssetAutoReimportEnabled(UObject * InAsset) const
```

Возвращает результат AutoReimportManger->IsAssetAutoReimportEnabled с аргументами InAsset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает AutoReimportManger->IsAssetAutoReimportEnabled(InAsset)
```

<a id="sym-196355"></a>

## UE::DatasmithImporter::FDirectLinkManager::SetAssetAutoReimport

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.h, строка 95 · function

```
bool UE::DatasmithImporter::FDirectLinkManager::SetAssetAutoReimport(UObject * InAsset,bool bEnabled)
```

Возвращает результат AutoReimportManger->SetAssetAutoReimport с аргументами InAsset, bEnabled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает AutoReimportManger->SetAssetAutoReimport(InAsset, bEnabled)
```

<a id="sym-196356"></a>

## UE::DatasmithImporter::FDirectLinkManager::IsAssetAutoReimportEnabled

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.h, строка 97 · function

```
bool UE::DatasmithImporter::FDirectLinkManager::IsAssetAutoReimportEnabled(UObject * InAsset) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–97

```
97 Возвращает false
```

<a id="sym-196357"></a>

## UE::DatasmithImporter::FDirectLinkManager::SetAssetAutoReimport

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.h, строка 98 · function

```
bool UE::DatasmithImporter::FDirectLinkManager::SetAssetAutoReimport(UObject * InAsset,bool bEnabled)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 98–98

```
98 Возвращает false
```

<a id="sym-196358"></a>

## UE::DatasmithImporter::FDirectLinkManager::GetExternalSourceList

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.h, строка 100 · prototype

```
TArray<TSharedRef<FDirectLinkExternalSource>> UE::DatasmithImporter::FDirectLinkManager::GetExternalSourceList() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196338)

<a id="sym-196359"></a>

## UE::DatasmithImporter::FDirectLinkManager::UnregisterDirectLinkExternalSource

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.h, строка 101 · prototype

```
void UE::DatasmithImporter::FDirectLinkManager::UnregisterDirectLinkExternalSource(FName InName)
```

[Разбор связанной реализации](symbols-0197.md#sym-196335)

<a id="sym-196360"></a>

## UE::DatasmithImporter::FDirectLinkManager::RegisterDirectLinkExternalSource

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.h, строка 103 · prototype

```
void UE::DatasmithImporter::FDirectLinkManager::RegisterDirectLinkExternalSource(FDirectLinkExternalSourceRegisterInformation && ExternalSourceClass)
```

[Разбор связанной реализации](symbols-0197.md#sym-196334)

<a id="sym-196361"></a>

## UE::DatasmithImporter::FDirectLinkManager::UpdateModifiedRegisteredAsset

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.h, строка 112 · function

```
void UE::DatasmithImporter::FDirectLinkManager::UpdateModifiedRegisteredAsset(UObject * InAsset)
```

Передаёт управление AutoReimportManger->UpdateModifiedRegisteredAsset с аргументами InAsset. Сам вызов записан как отдельная инструкция.

AST · строки 112–112

```
112 Вызывает AutoReimportManger->UpdateModifiedRegisteredAsset(InAsset)
```

<a id="sym-196362"></a>

## UE::DatasmithImporter::FDirectLinkManager::FDirectLinkManager

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.h, строка 116 · prototype

```
UE::DatasmithImporter::FDirectLinkManager::FDirectLinkManager()
```

[Разбор связанной реализации](symbols-0197.md#sym-196325)

<a id="sym-196363"></a>

## UE::DatasmithImporter::FDirectLinkManager::Clear

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.h, строка 121 · prototype

```
void UE::DatasmithImporter::FDirectLinkManager::Clear()
```

[Разбор связанной реализации](symbols-0197.md#sym-196327)

Комментарий исходника

```
Should be called before destructing the FDirectLinkManager.
```

<a id="sym-196364"></a>

## UE::DatasmithImporter::FDirectLinkManager::InvalidateSource

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.h, строка 127 · prototype

```
void UE::DatasmithImporter::FDirectLinkManager::InvalidateSource(const DirectLink::FSourceHandle & InvalidSourceHandle)
```

[Разбор связанной реализации](symbols-0197.md#sym-196337)

Комментарий исходника

```
Remove a DirectLink source from cache and invalidate its associated DirectLinkExternalSource object.
@param InvalidSourceId	The SourceHandle of the invalid DirectLink source.
```

<a id="sym-196365"></a>

## UE::DatasmithImporter::FDirectLinkManager::ResolveSourceHandleFromDescription

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.h, строка 134 · prototype

```
DirectLink::FSourceHandle UE::DatasmithImporter::FDirectLinkManager::ResolveSourceHandleFromDescription(const FDirectLinkSourceDescription & SourceDescription) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196330)

Комментарий исходника

```
Return the first SourceHandle matching the description of the source without. Does not use the source id in the description.
@param SourceDescription	The Description of the DirectLink source.
@return	The DirectLink SourceHandle corresponding to the description. If no match was found the FSourceHandle is invalid.
```

<a id="sym-196366"></a>

## UE::DatasmithImporter::FDirectLinkManager::UpdateSourceCache

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.h, строка 139 · prototype

```
void UE::DatasmithImporter::FDirectLinkManager::UpdateSourceCache()
```

[Разбор связанной реализации](symbols-0197.md#sym-196332)

Комментарий исходника

```
Update internal cache. Create FDirectLinkExternalSource for new DirectLink source and remove expired ones.
```

<a id="sym-196367"></a>

## UE::DatasmithImporter::FDirectLinkManager::CancelEmptySourcesLoading

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkManager.h, строка 141 · prototype

```
void UE::DatasmithImporter::FDirectLinkManager::CancelEmptySourcesLoading() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196333)

<a id="sym-196368"></a>

## UE::DatasmithImporter::FDirectLinkUriResolver::GetOrCreateExternalSource

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkUriResolver.cpp, строка 13 · function

```
TSharedPtr<FExternalSource> UE::DatasmithImporter::FDirectLinkUriResolver::GetOrCreateExternalSource(const FSourceUri & Uri) const
```

AST · строки 13–17

```
15 Объявляет — IDirectLinkManager& DirectLinkManager = IDirectLinkExtensionModule::Get().GetManager();
16 Возвращает DirectLinkManager.GetOrCreateExternalSource(Uri)
```

<a id="sym-196369"></a>

## UE::DatasmithImporter::FDirectLinkUriResolver::CanResolveUri

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkUriResolver.cpp, строка 19 · function

```
bool UE::DatasmithImporter::FDirectLinkUriResolver::CanResolveUri(const FSourceUri & Uri) const
```

AST · строки 19–22

```
21 Возвращает Uri.HasScheme(GetDirectLinkScheme())
```

<a id="sym-196370"></a>

## UE::DatasmithImporter::FDirectLinkUriResolver::TryParseDirectLinkUri

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkUriResolver.cpp, строка 24 · function

```
TOptional<FDirectLinkSourceDescription> UE::DatasmithImporter::FDirectLinkUriResolver::TryParseDirectLinkUri(const FSourceUri & Uri)
```

AST · строки 24–53

```
26 Если (Uri.HasScheme(GetDirectLinkScheme()))
28   Объявляет — const FString UriPath(Uri.GetPath());
29   Объявляет — TArray<FString> PathStrings;
32   Если (UriPath.ParseIntoArray(PathStrings, TEXT("/")) == 4)
34     Объявляет — FDirectLinkSourceDescription SourceDescription;
35     Записывает в SourceDescription.ComputerName значение MoveTemp(PathStrings[0])
36     Записывает в SourceDescription.ExecutableName значение MoveTemp(PathStrings[1])
37     Записывает в SourceDescription.EndpointName значение MoveTemp(PathStrings[2])
38     Записывает в SourceDescription.SourceName значение MoveTemp(PathStrings[3])
40     Объявляет — TMap<FString, FString> QueryKeyValues = Uri.GetQueryMap();
41     Если (const FString* SourceIdString = QueryKeyValues.Find(GetSourceIdPropertyName()))
43       Объявляет — FGuid SourceId;
44       Вызывает LexFromString(SourceId, **SourceIdString)
45       Вызывает SourceDescription.SourceId.Emplace(MoveTemp(SourceId))
48     Возвращает TOptional<FDirectLinkSourceDescription>(MoveTemp(SourceDescription))
52 Возвращает TOptional<FDirectLinkSourceDescription>()
```

<a id="sym-196371"></a>

## UE::DatasmithImporter::FDirectLinkUriResolver::GetDirectLinkScheme

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkUriResolver.cpp, строка 55 · function

```
const FString & UE::DatasmithImporter::FDirectLinkUriResolver::GetDirectLinkScheme()
```

Границы Ctags · строки 55–59

```
57 Объявляет — static FString Scheme(TEXT("directlink"));
58 Возвращает Scheme
```

<a id="sym-196372"></a>

## UE::DatasmithImporter::FDirectLinkUriResolver::GetSourceIdPropertyName

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkUriResolver.cpp, строка 61 · function

```
const FString & UE::DatasmithImporter::FDirectLinkUriResolver::GetSourceIdPropertyName()
```

Границы Ctags · строки 61–65

```
63 Объявляет — static FString SourceIdName(TEXT("SourceId"));
64 Возвращает SourceIdName
```

<a id="sym-196373"></a>

## UE::DatasmithImporter::FDirectLinkUriResolverTests::RunTest

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Private/DirectLinkUriResolver.cpp, строка 71 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDirectLinkUriResolverTests,"Editor.Import.Datasmith.ExternalSource.DirectLink URI Parsing",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool UE::DatasmithImporter::FDirectLinkUriResolverTests::RunTest(const FString & Parameters)
```

AST · строки 71–136

```
73 Объявляет — const FString ComputerName = TEXT("FooComputer");
74 Объявляет — const FString ExecutableName = TEXT("BarDCC");
75 Объявляет — const FString EndpointName = TEXT("DatasmithExporter");
76 Объявляет — const FString SourceName = TEXT("DummySource");
77 Объявляет — const FGuid RandomGuid = FGuid::NewGuid();
80 Объявляет — const FSourceUri ValidUri = FSourceUri(FDirectLinkUriResolver::GetDirectLinkScheme(), ComputerName / ExecutableName / EndpointName / SourceName);
81 Объявляет — TOptional<FDirectLinkSourceDescription> ParsedSourceDescription = FDirectLinkUriResolver::TryParseDirectLinkUri(ValidUri);
82 Если (!ParsedSourceDescription.IsSet())
84   Вызывает AddError(TEXT("Could not parse valid directlink source URI"))
85   Возвращает false
87 Иначе
87   Если (ParsedSourceDescription->ComputerName != ComputerName || ParsedSourceDescription->ExecutableName != ExecutableName || ParsedSourceDescription->EndpointName != EndpointName || ParsedSourceDescription->SourceName != SourceName)
92     Вызывает AddError(TEXT("Could not parse valid directlink source URI path"))
93     Возвращает false
95   Иначе
95     Если (ParsedSourceDescription->SourceId.IsSet())
97       Вызывает AddError(TEXT("Parsed a SourceId when there was none"))
98       Возвращает false
103 Объявляет — TMap<FString, FString> UriQuery{ {FDirectLinkUriResolver::GetSourceIdPropertyName(), LexToString(RandomGuid)} };
104 Объявляет — const FSourceUri ValidUriWithSourceId = FSourceUri(FDirectLinkUriResolver::GetDirectLinkScheme(), ComputerName / ExecutableName / EndpointName / SourceName, UriQuery);
105 Объявляет — TOptional<FDirectLinkSourceDescription> ParsedSourceDescription = FDirectLinkUriResolver::TryParseDirectLinkUri(ValidUriWithSourceId);
106 Если (!ParsedSourceDescription.IsSet())
108   Вызывает AddError(TEXT("Could not parse valid directlink source URI with SourceId"))
109   Возвращает false
111 Иначе
111   Если (!ParsedSourceDescription->SourceId.IsSet() || ParsedSourceDescription->SourceId.GetValue() != RandomGuid)
114     Вызывает AddError(TEXT("Could not parse source id"))
115     Возвращает false
120 Объявляет — const FSourceUri InvalidUriInvalidPath = FSourceUri(FDirectLinkUriResolver::GetDirectLinkScheme(), FString() / FString() / FString() / FString());
121 Если (TOptional<FDirectLinkSourceDescription> ParsedSourceDescription = FDirectLinkUriResolver::TryParseDirectLinkUri(InvalidUriInvalidPath))
123   Вызывает AddError(TEXT("DirectLink URI parsing did not fail on invalid path."))
124   Возвращает false
127 Объявляет — const FSourceUri InvalidUriEmptyPath = FSourceUri(FDirectLinkUriResolver::GetDirectLinkScheme(), FString());
128 Если (TOptional<FDirectLinkSourceDescription> ParsedSourceDescription = FDirectLinkUriResolver::TryParseDirectLinkUri(InvalidUriEmptyPath))
130   Вызывает AddError(TEXT("DirectLink URI parsing did not fail on empty path."))
131   Возвращает false
135 Возвращает true
```

<a id="sym-196374"></a>

## UDirectLinkExtensionBlueprintLibrary::GetAvailableDirectLinkSourcesUri

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkExtensionBlueprintLibrary.h, строка 18 · prototype

```
TArray<FString> UDirectLinkExtensionBlueprintLibrary::GetAvailableDirectLinkSourcesUri()
```

[Разбор связанной реализации](symbols-0197.md#sym-196299)

<a id="sym-196375"></a>

## UDirectLinkExtensionBlueprintLibrary::ParseDirectLinkSourceUri

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkExtensionBlueprintLibrary.h, строка 21 · prototype

```
bool UDirectLinkExtensionBlueprintLibrary::ParseDirectLinkSourceUri(const FString & SourceUriString,FString & OutComputerName,FString & OutEndpointName,FString & OutExecutableName,FString & OutSourceName)
```

[Разбор связанной реализации](symbols-0197.md#sym-196300)

<a id="sym-196376"></a>

## IDirectLinkExtensionModule::Get

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkExtensionModule.h, строка 30 · function

```
IDirectLinkExtensionModule & IDirectLinkExtensionModule::Get()
```

Границы Ctags · строки 30–33

```
32 Возвращает FModuleManager::LoadModuleChecked<IDirectLinkExtensionModule>(DIRECTLINKEXTENSION_MODULE_NAME)
```

<a id="sym-196377"></a>

## IDirectLinkExtensionModule::IsAvailable

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkExtensionModule.h, строка 40 · function

```
bool IDirectLinkExtensionModule::IsAvailable()
```

AST · строки 40–43

```
42 Возвращает FModuleManager::Get().IsModuleLoaded(DIRECTLINKEXTENSION_MODULE_NAME)
```

<a id="sym-196378"></a>

## IDirectLinkExtensionModule::GetEndpoint

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkExtensionModule.h, строка 45 · function

```
DirectLink::FEndpoint & IDirectLinkExtensionModule::GetEndpoint()
```

Границы Ctags · строки 45–48

```
47 Возвращает Get().GetManager().GetEndpoint()
```

<a id="sym-196379"></a>

## IDirectLinkExtensionModule::OverwriteUriResolver

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkExtensionModule.h, строка 53 · prototype

```
void IDirectLinkExtensionModule::OverwriteUriResolver(const TSharedRef<UE::DatasmithImporter::IUriResolver> & UriResolver)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196380"></a>

## IDirectLinkExtensionModule::GetManager

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkExtensionModule.h, строка 58 · prototype

```
UE::DatasmithImporter::IDirectLinkManager & IDirectLinkExtensionModule::GetManager() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196381"></a>

## UE::DatasmithImporter::FDirectLinkExternalSource::FDirectLinkExternalSource

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkExternalSource.h, строка 27 · function

```
UE::DatasmithImporter::FDirectLinkExternalSource::FDirectLinkExternalSource(const FSourceUri & InSourceUri)
```

AST · строки 27–29

```
28 Инициализирует — : FExternalSource(InSourceUri)
29 Пустое тело функции.
```

<a id="sym-196382"></a>

## UE::DatasmithImporter::FDirectLinkExternalSource::~FDirectLinkExternalSource

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkExternalSource.h, строка 31 · prototype

```
UE::DatasmithImporter::FDirectLinkExternalSource::~FDirectLinkExternalSource()
```

[Разбор связанной реализации](symbols-0197.md#sym-196309)

<a id="sym-196383"></a>

## UE::DatasmithImporter::FDirectLinkExternalSource::GetSourceName

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkExternalSource.h, строка 34 · function

```
FString UE::DatasmithImporter::FDirectLinkExternalSource::GetSourceName() const
```

AST · строки 34–34

```
34 Возвращает SourceName
```

<a id="sym-196384"></a>

## UE::DatasmithImporter::FDirectLinkExternalSource::IsAvailable

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkExternalSource.h, строка 35 · function

```
bool UE::DatasmithImporter::FDirectLinkExternalSource::IsAvailable() const
```

Возвращает результат SourceHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает SourceHandle.IsValid()
```

<a id="sym-196385"></a>

## UE::DatasmithImporter::FDirectLinkExternalSource::IsOutOfSync

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkExternalSource.h, строка 36 · function

```
bool UE::DatasmithImporter::FDirectLinkExternalSource::IsOutOfSync() const
```

AST · строки 36–36

```
36 Возвращает !(IsStreamOpen() && GetDatasmithScene())
```

<a id="sym-196386"></a>

## UE::DatasmithImporter::FDirectLinkExternalSource::GetSourceHash

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkExternalSource.h, строка 37 · function

```
FMD5Hash UE::DatasmithImporter::FDirectLinkExternalSource::GetSourceHash() const
```

AST · строки 37–37

```
37 Возвращает CachedHash
```

<a id="sym-196387"></a>

## UE::DatasmithImporter::FDirectLinkExternalSource::GetCapabilities

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkExternalSource.h, строка 38 · prototype

```
FExternalSourceCapabilities UE::DatasmithImporter::FDirectLinkExternalSource::GetCapabilities() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196310)

<a id="sym-196388"></a>

## UE::DatasmithImporter::FDirectLinkExternalSource::LoadImpl

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkExternalSource.h, строка 40 · function

```
TSharedPtr<IDatasmithScene> UE::DatasmithImporter::FDirectLinkExternalSource::LoadImpl()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 40–40

```
40 Возвращает nullptr
```

<a id="sym-196389"></a>

## UE::DatasmithImporter::FDirectLinkExternalSource::StartAsyncLoad

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkExternalSource.h, строка 41 · prototype

```
bool UE::DatasmithImporter::FDirectLinkExternalSource::StartAsyncLoad()
```

[Разбор связанной реализации](symbols-0197.md#sym-196316)

<a id="sym-196390"></a>

## UE::DatasmithImporter::FDirectLinkExternalSource::CanOpenNewConnection

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkExternalSource.h, строка 46 · prototype

```
bool UE::DatasmithImporter::FDirectLinkExternalSource::CanOpenNewConnection(const DirectLink::IConnectionRequestHandler::FSourceInformation & Source)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196391"></a>

## UE::DatasmithImporter::FDirectLinkExternalSource::GetSceneReceiver

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkExternalSource.h, строка 47 · prototype

```
TSharedPtr<DirectLink::ISceneReceiver> UE::DatasmithImporter::FDirectLinkExternalSource::GetSceneReceiver(const DirectLink::IConnectionRequestHandler::FSourceInformation & Source)
```

[Разбор связанной реализации](symbols-0197.md#sym-196315)

<a id="sym-196392"></a>

## UE::DatasmithImporter::FDirectLinkExternalSource::Initialize

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkExternalSource.h, строка 53 · prototype

```
void UE::DatasmithImporter::FDirectLinkExternalSource::Initialize(const FString & InSourceName,const FGuid & InSourceHandle,const FGuid & InDestinationHandle)
```

[Разбор связанной реализации](symbols-0197.md#sym-196311)

Комментарий исходника

```
Initialize the FDirectLinkExternalSource after its creation.
```

<a id="sym-196393"></a>

## UE::DatasmithImporter::FDirectLinkExternalSource::OpenStream

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkExternalSource.h, строка 59 · prototype

```
bool UE::DatasmithImporter::FDirectLinkExternalSource::OpenStream()
```

[Разбор связанной реализации](symbols-0197.md#sym-196312)

Комментарий исходника

```
Try to open a DirectLink stream to the source.
@return True if the operation was successful.
```

<a id="sym-196394"></a>

## UE::DatasmithImporter::FDirectLinkExternalSource::CloseStream

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkExternalSource.h, строка 61 · prototype

```
void UE::DatasmithImporter::FDirectLinkExternalSource::CloseStream()
```

[Разбор связанной реализации](symbols-0197.md#sym-196313)

<a id="sym-196395"></a>

## UE::DatasmithImporter::FDirectLinkExternalSource::IsStreamOpen

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkExternalSource.h, строка 63 · function

```
bool UE::DatasmithImporter::FDirectLinkExternalSource::IsStreamOpen() const
```

AST · строки 63–63

```
63 Возвращает bIsStreamOpen
```

<a id="sym-196396"></a>

## UE::DatasmithImporter::FDirectLinkExternalSource::Invalidate

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkExternalSource.h, строка 68 · prototype

```
void UE::DatasmithImporter::FDirectLinkExternalSource::Invalidate()
```

[Разбор связанной реализации](symbols-0197.md#sym-196314)

Комментарий исходника

```
Clear all delegates and make this FDirectLinkExternalSource stale and unavailable.
```

<a id="sym-196397"></a>

## UE::DatasmithImporter::FDirectLinkExternalSource::GetSourceHandle

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkExternalSource.h, строка 70 · function

```
const FGuid & UE::DatasmithImporter::FDirectLinkExternalSource::GetSourceHandle() const
```

Границы Ctags · строки 70–70

```
70 Возвращает SourceHandle
```

<a id="sym-196398"></a>

## UE::DatasmithImporter::FDirectLinkExternalSource::GetDestinationHandle

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkExternalSource.h, строка 72 · function

```
const FGuid & UE::DatasmithImporter::FDirectLinkExternalSource::GetDestinationHandle() const
```

Границы Ctags · строки 72–72

```
72 Возвращает DestinationHandle
```

<a id="sym-196399"></a>

## UE::DatasmithImporter::FDirectLinkExternalSource::GetSceneReceiverInternal

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkExternalSource.h, строка 78 · prototype

```
TSharedPtr<DirectLink::ISceneReceiver> UE::DatasmithImporter::FDirectLinkExternalSource::GetSceneReceiverInternal(const DirectLink::IConnectionRequestHandler::FSourceInformation & Source)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196400"></a>

## UE::DatasmithImporter::FDirectLinkUriResolver::GetOrCreateExternalSource

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkUriResolver.h, строка 31 · prototype

```
TSharedPtr<FExternalSource> UE::DatasmithImporter::FDirectLinkUriResolver::GetOrCreateExternalSource(const FSourceUri & Uri) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196368)

Комментарий исходника

```
IUriResolver interface begin
```

<a id="sym-196401"></a>

## UE::DatasmithImporter::FDirectLinkUriResolver::CanResolveUri

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkUriResolver.h, строка 32 · prototype

```
bool UE::DatasmithImporter::FDirectLinkUriResolver::CanResolveUri(const FSourceUri & Uri) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196369)

<a id="sym-196402"></a>

## UE::DatasmithImporter::FDirectLinkUriResolver::GetScheme

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkUriResolver.h, строка 33 · function

```
FName UE::DatasmithImporter::FDirectLinkUriResolver::GetScheme() const
```

AST · строки 33–33

```
33 Возвращает FName(GetDirectLinkScheme())
```

<a id="sym-196403"></a>

## UE::DatasmithImporter::FDirectLinkUriResolver::BrowseExternalSource

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkUriResolver.h, строка 35 · function

```
TSharedPtr<FExternalSource> UE::DatasmithImporter::FDirectLinkUriResolver::BrowseExternalSource(const FSourceUri & DefaultSourceUri) const
```

AST · строки 35–38

```
37 Возвращает {}
```

<a id="sym-196404"></a>

## UE::DatasmithImporter::FDirectLinkUriResolver::TryParseDirectLinkUri

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkUriResolver.h, строка 46 · prototype

```
TOptional<FDirectLinkSourceDescription> UE::DatasmithImporter::FDirectLinkUriResolver::TryParseDirectLinkUri(const FSourceUri & Uri)
```

[Разбор связанной реализации](symbols-0197.md#sym-196370)

Комментарий исходника

```
Try to parse the DirectLink source description components from an URI. 
Return an unset TOptional if the parsing failed.
```

<a id="sym-196405"></a>

## UE::DatasmithImporter::FDirectLinkUriResolver::GetDirectLinkScheme

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkUriResolver.h, строка 51 · prototype

```
const FString & UE::DatasmithImporter::FDirectLinkUriResolver::GetDirectLinkScheme()
```

[Разбор связанной реализации](symbols-0197.md#sym-196371)

Комментарий исходника

```
Return the scheme used for DirectLink URIs : "directlink"
```

<a id="sym-196406"></a>

## UE::DatasmithImporter::FDirectLinkUriResolver::GetSourceIdPropertyName

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/DirectLinkUriResolver.h, строка 56 · prototype

```
const FString & UE::DatasmithImporter::FDirectLinkUriResolver::GetSourceIdPropertyName()
```

[Разбор связанной реализации](symbols-0197.md#sym-196372)

Комментарий исходника

```
Return the string "SourceId" used in URI queries for specifying the handle of the directlink source.
```

<a id="sym-196407"></a>

## UE::DatasmithImporter::IDirectLinkManager::~IDirectLinkManager

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/IDirectLinkManager.h, строка 35 · prototype

```
UE::DatasmithImporter::IDirectLinkManager::~IDirectLinkManager()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-196408"></a>

## UE::DatasmithImporter::IDirectLinkManager::GetOrCreateExternalSource

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/IDirectLinkManager.h, строка 44 · prototype

```
TSharedPtr<FDirectLinkExternalSource> UE::DatasmithImporter::IDirectLinkManager::GetOrCreateExternalSource(const DirectLink::FSourceHandle & SourceHandle)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196409"></a>

## UE::DatasmithImporter::IDirectLinkManager::GetOrCreateExternalSource

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/IDirectLinkManager.h, строка 53 · prototype

```
TSharedPtr<FDirectLinkExternalSource> UE::DatasmithImporter::IDirectLinkManager::GetOrCreateExternalSource(const FSourceUri & Uri)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196410"></a>

## UE::DatasmithImporter::IDirectLinkManager::GetEndpoint

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/IDirectLinkManager.h, строка 58 · prototype

```
DirectLink::FEndpoint & UE::DatasmithImporter::IDirectLinkManager::GetEndpoint()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196411"></a>

## UE::DatasmithImporter::IDirectLinkManager::GetUriFromSourceHandle

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/IDirectLinkManager.h, строка 66 · prototype

```
FSourceUri UE::DatasmithImporter::IDirectLinkManager::GetUriFromSourceHandle(const DirectLink::FSourceHandle & SourceHandle)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196412"></a>

## UE::DatasmithImporter::IDirectLinkManager::GetExternalSourceList

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/IDirectLinkManager.h, строка 71 · prototype

```
TArray<TSharedRef<FDirectLinkExternalSource>> UE::DatasmithImporter::IDirectLinkManager::GetExternalSourceList() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196413"></a>

## UE::DatasmithImporter::IDirectLinkManager::RegisterDirectLinkExternalSource

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/IDirectLinkManager.h, строка 78 · function

```
void UE::DatasmithImporter::IDirectLinkManager::RegisterDirectLinkExternalSource(FName InName)
```

AST · строки 78–90

```
80 Операция — static_assert(TPointerIsConvertibleFromTo<ExternalSourceType, const FDirectLinkExternalSource>::Value, "RegisterDirectLinkExternalSource: ExternalSourceType must be a type derived from FDirectLinkExternalSource");
82 Объявляет — FDirectLinkExternalSourceRegisterInformation RegisterInformation;
83 Записывает в RegisterInformation.Name значение InName
84 Записывает в RegisterInformation.SpawnFunction значение [](const FSourceUri& InSourceUri) { return MakeShared<ExternalSourceType>(InSourceUri); }
89 Вызывает RegisterDirectLinkExternalSource(MoveTemp(RegisterInformation))
```

<a id="sym-196414"></a>

## UE::DatasmithImporter::IDirectLinkManager::RegisterDirectLinkExternalSource::__anon0ed2ab8c0102

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/IDirectLinkManager.h, строка 85 · function

```
UE::DatasmithImporter::IDirectLinkManager::RegisterDirectLinkExternalSource::__anon0ed2ab8c0102(const FSourceUri& InSourceUri)
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — []
86 Возвращает MakeShared<ExternalSourceType>(InSourceUri)
```

<a id="sym-196415"></a>

## UE::DatasmithImporter::IDirectLinkManager::UnregisterDirectLinkExternalSource

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/IDirectLinkManager.h, строка 95 · prototype

```
void UE::DatasmithImporter::IDirectLinkManager::UnregisterDirectLinkExternalSource(FName InName)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196416"></a>

## UE::DatasmithImporter::IDirectLinkManager::SetAssetAutoReimport

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/IDirectLinkManager.h, строка 104 · prototype

```
bool UE::DatasmithImporter::IDirectLinkManager::SetAssetAutoReimport(UObject * Asset,bool bEnableAutoReimport)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196417"></a>

## UE::DatasmithImporter::IDirectLinkManager::IsAssetAutoReimportEnabled

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/IDirectLinkManager.h, строка 106 · prototype

```
bool UE::DatasmithImporter::IDirectLinkManager::IsAssetAutoReimportEnabled(UObject * InAsset) const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196418"></a>

## UE::DatasmithImporter::IDirectLinkManager::RegisterDirectLinkExternalSource

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/Public/IDirectLinkManager.h, строка 113 · prototype

```
void UE::DatasmithImporter::IDirectLinkManager::RegisterDirectLinkExternalSource(FDirectLinkExternalSourceRegisterInformation && ExternalSourceClass)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196419"></a>

## UE::DatasmithImporter::FDirectLinkExtensionEditorModule::StartupModule

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/DirectLinkExtensionEditorModule.cpp, строка 23 · function

```
void UE::DatasmithImporter::FDirectLinkExtensionEditorModule::StartupModule()
```

AST · строки 23–28

```
25 Вызывает IDirectLinkExtensionModule::Get().OverwriteUriResolver(MakeShared<FDirectLinkUriResolverInEditor>())
27 Записывает в DirectLinkExtensionUI значение MakeUnique<FDirectLinkExtensionUI>()
```

<a id="sym-196420"></a>

## UE::DatasmithImporter::FDirectLinkExtensionEditorModule::ShutdownModule

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/DirectLinkExtensionEditorModule.cpp, строка 30 · function

```
void UE::DatasmithImporter::FDirectLinkExtensionEditorModule::ShutdownModule()
```

Передаёт управление DirectLinkExtensionUI.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает DirectLinkExtensionUI.Reset()
```

<a id="sym-196421"></a>

## UE::DatasmithImporter::FDirectLinkExtensionEditorModule::DisplayDirectLinkSourcesDialog

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/DirectLinkExtensionEditorModule.cpp, строка 35 · prototype

```
TSharedPtr<FDirectLinkExternalSource> UE::DatasmithImporter::FDirectLinkExtensionEditorModule::DisplayDirectLinkSourcesDialog()
```

[Разбор связанной реализации](symbols-0197.md#sym-196422)

<a id="sym-196422"></a>

## UE::DatasmithImporter::FDirectLinkExtensionEditorModule::DisplayDirectLinkSourcesDialog

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/DirectLinkExtensionEditorModule.cpp, строка 41 · function

```
TSharedPtr<FDirectLinkExternalSource> UE::DatasmithImporter::FDirectLinkExtensionEditorModule::DisplayDirectLinkSourcesDialog()
```

AST · строки 41–70

```
43 Объявляет — TSharedPtr<SWindow> ParentWindow;
45 Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
47   Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
48   Записывает в ParentWindow значение MainFrame.GetParentWindow()
51 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("DirectLinkEditorAvailableSourcesTitle", "DirectLink Available Sources")) .SizingRule(ESizingRule::UserSized) .AutoCenter(EAutoCenter::PreferredWorkArea) .ClientSize(FVector2D(600, 200)) .SupportsMinimize(false);
58 Объявляет — TSharedPtr<SDirectLinkAvailableSource> AvailableSourceWindow;
59 Вызывает Window->SetContent ( SAssignNew(AvailableSourceWindow, SDirectLinkAvailableSource) .WidgetWindow(Window) .ProceedButtonLabel(FText(LOCTEXT("SelectLabel", "Select"))) .ProceedButtonTooltip(FText::GetEmpty()) )
67 Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow)
69 Возвращает AvailableSourceWindow->GetShouldProceed() ? AvailableSourceWindow->GetSelectedSource() : nullptr
```

<a id="sym-196423"></a>

## UE::DatasmithImporter::FDirectLinkExtensionStyle::InContent

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/DirectLinkExtensionStyle.cpp, строка 17 · function

```
FString UE::DatasmithImporter::FDirectLinkExtensionStyle::InContent(const FString & RelativePath,const TCHAR * Extension)
```

AST · строки 17–21

```
19 Объявляет — static FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("DatasmithImporter"))->GetContentDir();
20 Возвращает (ContentDir / RelativePath) + Extension
```

<a id="sym-196424"></a>

## UE::DatasmithImporter::FDirectLinkExtensionStyle::GetStyleSetName

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/DirectLinkExtensionStyle.cpp, строка 23 · function

```
FName UE::DatasmithImporter::FDirectLinkExtensionStyle::GetStyleSetName()
```

AST · строки 23–26

```
25 Возвращает FName(TEXT("DirectLinkExtensionStyle"))
```

<a id="sym-196425"></a>

## UE::DatasmithImporter::FDirectLinkExtensionStyle::Initialize

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/DirectLinkExtensionStyle.cpp, строка 28 · function

```
void UE::DatasmithImporter::FDirectLinkExtensionStyle::Initialize()
```

AST · строки 28–51

```
31 Если (StyleSet.IsValid())
33   Завершает вызов без значения
36 Записывает в StyleSet значение MakeUnique<FSlateStyleSet>(GetStyleSetName())
37 Вызывает StyleSet->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
38 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
41 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
44 Вызывает StyleSet->Set("DirectLinkExtension.NotAvailable", new IMAGE_PLUGIN_BRUSH_SVG(TEXT("Icons/DirectLinkBadgeNotAvailable"), Icon16x16))
45 Вызывает StyleSet->Set("DirectLinkExtension.OutOfSync", new IMAGE_PLUGIN_BRUSH_SVG(TEXT("Icons/DirectLinkBadgeOutOfSync"), Icon16x16))
46 Вызывает StyleSet->Set("DirectLinkExtension.UpToDate", new IMAGE_PLUGIN_BRUSH_SVG(TEXT("Icons/DirectLinkBadgeUpToDate"), Icon16x16))
47 Вызывает StyleSet->Set("DirectLinkExtension.AutoReimport", new IMAGE_PLUGIN_BRUSH_SVG(TEXT("Icons/DirectLinkBadgeAutoReimport"), Icon16x16))
48 Вызывает StyleSet->Set("DirectLinkExtension.AutoReimportGrayscale", new IMAGE_PLUGIN_BRUSH_SVG(TEXT("Icons/DirectLinkAutoReimport_16"), Icon16x16))
50 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-196426"></a>

## UE::DatasmithImporter::FDirectLinkExtensionStyle::Shutdown

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/DirectLinkExtensionStyle.cpp, строка 53 · function

```
void UE::DatasmithImporter::FDirectLinkExtensionStyle::Shutdown()
```

AST · строки 53–60

```
55 Если (StyleSet.IsValid())
57   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
58   Вызывает StyleSet.Reset()
```

<a id="sym-196427"></a>

## UE::DatasmithImporter::FDirectLinkExtensionStyle::Get

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/DirectLinkExtensionStyle.cpp, строка 62 · function

```
const ISlateStyle & UE::DatasmithImporter::FDirectLinkExtensionStyle::Get()
```

Границы Ctags · строки 62–65

```
64 Возвращает *StyleSet.Get()
```

<a id="sym-196428"></a>

## UE::DatasmithImporter::FDirectLinkExtensionStyle::Initialize

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/DirectLinkExtensionStyle.h, строка 17 · prototype

```
void UE::DatasmithImporter::FDirectLinkExtensionStyle::Initialize()
```

[Разбор связанной реализации](symbols-0197.md#sym-196425)

<a id="sym-196429"></a>

## UE::DatasmithImporter::FDirectLinkExtensionStyle::Shutdown

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/DirectLinkExtensionStyle.h, строка 19 · prototype

```
void UE::DatasmithImporter::FDirectLinkExtensionStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0197.md#sym-196426)

<a id="sym-196430"></a>

## UE::DatasmithImporter::FDirectLinkExtensionStyle::Get

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/DirectLinkExtensionStyle.h, строка 21 · prototype

```
const ISlateStyle & UE::DatasmithImporter::FDirectLinkExtensionStyle::Get()
```

[Разбор связанной реализации](symbols-0197.md#sym-196427)

<a id="sym-196431"></a>

## UE::DatasmithImporter::FDirectLinkExtensionStyle::GetStyleSetName

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/DirectLinkExtensionStyle.h, строка 23 · prototype

```
FName UE::DatasmithImporter::FDirectLinkExtensionStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0197.md#sym-196424)

<a id="sym-196432"></a>

## UE::DatasmithImporter::FDirectLinkExtensionStyle::InContent

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/DirectLinkExtensionStyle.h, строка 25 · prototype

```
FString UE::DatasmithImporter::FDirectLinkExtensionStyle::InContent(const FString & RelativePath,const TCHAR * Extension)
```

[Разбор связанной реализации](symbols-0197.md#sym-196423)

<a id="sym-196433"></a>

## UE::DatasmithImporter::FDirectLinkExtensionUI::FDirectLinkExtensionUI

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/DirectLinkExtensionUI.h, строка 21 · function

```
UE::DatasmithImporter::FDirectLinkExtensionUI::FDirectLinkExtensionUI()
```

AST · строки 21–32

```
23 Вызывает FDirectLinkExtensionStyle::Initialize()
25 Если (FContentBrowserModule* ContentBrowserModule = FModuleManager::Get().GetModulePtr<FContentBrowserModule>(TEXT("ContentBrowser")))
27   Записывает в AssetViewExtraStateGeneratorHandle значение ContentBrowserModule->AddAssetViewExtraStateGenerator(FAssetViewExtraStateGenerator( FOnGenerateAssetViewExtraStateIndicators::CreateRaw(this, &FDirectLinkExtensionUI::OnGenerateAssetViewLockStateIcons), FOnGenerateAssetViewExtraStateIndicators::CreateRaw(this, &FDirectLinkExtensionUI::OnGenerateAssetViewLockStateTooltip) ))
```

<a id="sym-196434"></a>

## UE::DatasmithImporter::FDirectLinkExtensionUI::~FDirectLinkExtensionUI

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/DirectLinkExtensionUI.h, строка 34 · function

```
UE::DatasmithImporter::FDirectLinkExtensionUI::~FDirectLinkExtensionUI()
```

AST · строки 34–45

```
36 Если (FContentBrowserModule* ContentBrowserModule = FModuleManager::Get().GetModulePtr<FContentBrowserModule>(TEXT("ContentBrowser")))
38   Если (AssetViewExtraStateGeneratorHandle.IsValid())
40     Вызывает ContentBrowserModule->RemoveAssetViewExtraStateGenerator(AssetViewExtraStateGeneratorHandle)
44 Вызывает FDirectLinkExtensionStyle::Shutdown()
```

<a id="sym-196435"></a>

## UE::DatasmithImporter::FDirectLinkExtensionUI::OnGenerateAssetViewLockStateIcons

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/DirectLinkExtensionUI.h, строка 49 · function

```
TSharedRef<SWidget> UE::DatasmithImporter::FDirectLinkExtensionUI::OnGenerateAssetViewLockStateIcons(const FAssetData & AssetData)
```

AST · строки 49–53

```
51 Возвращает SNew(SDirectLinkAssetThumbnailIndicator) .AssetData(AssetData)
```

<a id="sym-196436"></a>

## UE::DatasmithImporter::FDirectLinkExtensionUI::OnGenerateAssetViewLockStateTooltip

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/DirectLinkExtensionUI.h, строка 55 · function

```
TSharedRef<SWidget> UE::DatasmithImporter::FDirectLinkExtensionUI::OnGenerateAssetViewLockStateTooltip(const FAssetData & AssetData)
```

AST · строки 55–59

```
57 Возвращает SNew(SDirectLinkAssetThumbnailTooltip) .AssetData(AssetData)
```

<a id="sym-196437"></a>

## FFrontendFilter_DirectLinkSource::FFrontendFilter_DirectLinkSource

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/DirectLinkSourceSearchFilter.cpp, строка 17 · function

```
FFrontendFilter_DirectLinkSource::FFrontendFilter_DirectLinkSource(TSharedPtr<FFrontendFilterCategory> InCategory)
```

AST · строки 17–19

```
18 Инициализирует — : FFrontendFilter(InCategory)
19 Пустое тело функции.
```

<a id="sym-196438"></a>

## FFrontendFilter_DirectLinkSource::GetColor

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/DirectLinkSourceSearchFilter.cpp, строка 22 · function

```
FLinearColor FFrontendFilter_DirectLinkSource::GetColor() const
```

AST · строки 22–22

```
22 Возвращает FLinearColor::Green
```

<a id="sym-196439"></a>

## FFrontendFilter_DirectLinkSource::GetName

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/DirectLinkSourceSearchFilter.cpp, строка 23 · function

```
FString FFrontendFilter_DirectLinkSource::GetName() const
```

Возвращает результат TEXT с аргументами "DirectLinkSourceFilter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает TEXT("DirectLinkSourceFilter")
```

<a id="sym-196440"></a>

## FFrontendFilter_DirectLinkSource::GetDisplayName

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/DirectLinkSourceSearchFilter.cpp, строка 24 · function

```
FText FFrontendFilter_DirectLinkSource::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "FrontendFilter_DirectLinkSource", "DirectLink Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает LOCTEXT("FrontendFilter_DirectLinkSource", "DirectLink Asset")
```

<a id="sym-196441"></a>

## FFrontendFilter_DirectLinkSource::GetToolTipText

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/DirectLinkSourceSearchFilter.cpp, строка 25 · function

```
FText FFrontendFilter_DirectLinkSource::GetToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "FrontendFilter_DirectLinkSourceTooltip", "Show only assets have been imported with DirectLink.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает LOCTEXT("FrontendFilter_DirectLinkSourceTooltip", "Show only assets have been imported with DirectLink.")
```

<a id="sym-196442"></a>

## FFrontendFilter_DirectLinkSource::PassesFilter

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/DirectLinkSourceSearchFilter.cpp, строка 29 · prototype

```
bool FFrontendFilter_DirectLinkSource::PassesFilter(FAssetFilterType InItem) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196443)

Комментарий исходника

```
IFilter implementation
```

<a id="sym-196443"></a>

## FFrontendFilter_DirectLinkSource::PassesFilter

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/DirectLinkSourceSearchFilter.cpp, строка 33 · function

```
bool FFrontendFilter_DirectLinkSource::PassesFilter(FAssetFilterType InItem) const
```

AST · строки 33–44

```
35 Объявляет — using namespace UE::DatasmithImporter;
36 Объявляет — FContentBrowserItemDataAttributeValue SourceUriAttribute = InItem.GetItemAttribute(FSourceUri::GetAssetDataTag());
37 Если (SourceUriAttribute.IsValid())
39   Объявляет — FSourceUri SourceUri(SourceUriAttribute.GetValueString());
40   Возвращает SourceUri.HasScheme(FDirectLinkUriResolver::GetDirectLinkScheme())
43 Возвращает false
```

<a id="sym-196444"></a>

## UDirectLinkSourceSearchFilter::AddFrontEndFilterExtensions

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/DirectLinkSourceSearchFilter.cpp, строка 46 · function

```
void UDirectLinkSourceSearchFilter::AddFrontEndFilterExtensions(TSharedPtr<FFrontendFilterCategory> DefaultCategory,TArray<TSharedRef<class FFrontendFilter>> & InOutFilterList) const
```

AST · строки 46–49

```
48 Вызывает InOutFilterList.Add(MakeShareable(new FFrontendFilter_DirectLinkSource(DefaultCategory)))
```

<a id="sym-196445"></a>

## UE::DatasmithImporter::FDirectLinkUriResolverInEditor::BrowseExternalSource

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/DirectLinkUriResolverInEditor.h, строка 16 · function

```
TSharedPtr<FExternalSource> UE::DatasmithImporter::FDirectLinkUriResolverInEditor::BrowseExternalSource(const FSourceUri & DefaultSourceUri) const
```

AST · строки 16–19

```
18 Возвращает IDirectLinkExtensionEditorModule::Get().DisplayDirectLinkSourcesDialog()
```

<a id="sym-196446"></a>

## TWidgetTypeTraits::SupportsInvalidation

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAssetThumbnailIndicator.cpp, строка 21 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-196447"></a>

## UE::DatasmithImporter::ThumbnailIndicatorImpl::TryGetSourceUri

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAssetThumbnailIndicator.cpp, строка 37 · function

```
FSourceUri UE::DatasmithImporter::ThumbnailIndicatorImpl::TryGetSourceUri(const FAssetData & AssetData)
```

AST · строки 37–46

```
39 Объявляет — const FAssetTagValueRef SourceUriTag = AssetData.TagsAndValues.FindTag(FSourceUri::GetAssetDataTag());
40 Если (SourceUriTag.IsSet())
42   Возвращает FSourceUri(SourceUriTag.GetValue())
45 Возвращает FSourceUri()
```

<a id="sym-196448"></a>

## UE::DatasmithImporter::ThumbnailIndicatorImpl::GetVisibility

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAssetThumbnailIndicator.cpp, строка 48 · function

```
EVisibility UE::DatasmithImporter::ThumbnailIndicatorImpl::GetVisibility(const FAssetData & AssetData)
```

AST · строки 48–58

```
51 Объявляет — const FSourceUri SourceUri = TryGetSourceUri(AssetData);
52 Если (SourceUri.IsValid() && SourceUri.HasScheme(FDirectLinkUriResolver::GetDirectLinkScheme()))
54   Возвращает EVisibility::Visible
57 Возвращает EVisibility::Collapsed
```

<a id="sym-196449"></a>

## UE::DatasmithImporter::ThumbnailIndicatorImpl::TryGetSourceHash

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAssetThumbnailIndicator.cpp, строка 60 · function

```
FMD5Hash UE::DatasmithImporter::ThumbnailIndicatorImpl::TryGetSourceHash(const FAssetData & AssetData)
```

AST · строки 60–73

```
62 Объявляет — FAssetTagValueRef SourceHashTag = AssetData.TagsAndValues.FindTag(FName(TEXT("SourceHash")));
63 Если (SourceHashTag.IsSet())
65   Объявляет — FMD5Hash ParsedHash;
66   Объявляет — const FString SourceHashString(SourceHashTag.GetValue());
67   Вызывает LexFromString(ParsedHash, *SourceHashString)
69   Возвращает ParsedHash
72 Возвращает FMD5Hash()
```

<a id="sym-196450"></a>

## UE::DatasmithImporter::ThumbnailIndicatorImpl::GetSourceStatus

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAssetThumbnailIndicator.cpp, строка 75 · function

```
const EDirectLinkSourceStatus UE::DatasmithImporter::ThumbnailIndicatorImpl::GetSourceStatus(const FAssetData & AssetData)
```

AST · строки 75–113

```
77 Объявляет — const FSourceUri SourceUri = TryGetSourceUri(AssetData);
78 Если (!SourceUri.IsValid() || !SourceUri.HasScheme(FDirectLinkUriResolver::GetDirectLinkScheme()))
80   Возвращает EDirectLinkSourceStatus::None
84 Объявляет — const bool bLoadAsset = false;
85 Если (UObject* Asset = AssetData.FastGetAsset(bLoadAsset))
87   Если (IDirectLinkExtensionModule::Get().GetManager().IsAssetAutoReimportEnabled(Asset))
89     Возвращает EDirectLinkSourceStatus::AutoReimport
93 Объявляет — const TSharedPtr<FExternalSource> ExternalSource = IExternalSourceModule::GetOrCreateExternalSource(SourceUri);
94 Если (!ExternalSource.IsValid() || !ExternalSource->IsAvailable())
96   Возвращает EDirectLinkSourceStatus::NotAvailable
98 Иначе
98   Если (ExternalSource->IsOutOfSync())
101     Возвращает EDirectLinkSourceStatus::OutOfSync
104 Объявляет — const FMD5Hash SourceHash = TryGetSourceHash(AssetData);
105 Объявляет — const FMD5Hash ExternalSourceHash = ExternalSource->GetSourceHash();
106 Если (!SourceHash.IsValid() || SourceHash != ExternalSourceHash)
109   Возвращает EDirectLinkSourceStatus::OutOfSync
112 Возвращает EDirectLinkSourceStatus::UpToDate
```

<a id="sym-196451"></a>

## UE::DatasmithImporter::SDirectLinkAssetThumbnailIndicator::Construct

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAssetThumbnailIndicator.cpp, строка 121 · function

```
void UE::DatasmithImporter::SDirectLinkAssetThumbnailIndicator::Construct(const FArguments & InArgs)
```

AST · строки 121–138

```
123 Записывает в ObjectPropertyChangedHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this, &SDirectLinkAssetThumbnailIndicator::OnObjectPropertyChanged)
125 Вызывает CacheBrushes()
126 Записывает в AssetData значение InArgs._AssetData
127 Вызывает SetVisibility(MakeAttributeSP(this, &SDirectLinkAssetThumbnailIndicator::GetVisibility))
129 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() // The DirectLink image on top. [ SNew(SImage) .Image(this, &SDirectLinkAssetThumbnailIndicator::GetImageBrush) ] ]
```

<a id="sym-196452"></a>

## UE::DatasmithImporter::SDirectLinkAssetThumbnailIndicator::~SDirectLinkAssetThumbnailIndicator

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAssetThumbnailIndicator.cpp, строка 140 · function

```
UE::DatasmithImporter::SDirectLinkAssetThumbnailIndicator::~SDirectLinkAssetThumbnailIndicator()
```

Передаёт управление FCoreUObjectDelegates::OnObjectPropertyChanged.Remove с аргументами ObjectPropertyChangedHandle. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(ObjectPropertyChangedHandle)
```

<a id="sym-196453"></a>

## UE::DatasmithImporter::SDirectLinkAssetThumbnailIndicator::CacheBrushes

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAssetThumbnailIndicator.cpp, строка 145 · function

```
void UE::DatasmithImporter::SDirectLinkAssetThumbnailIndicator::CacheBrushes()
```

AST · строки 145–154

```
147 Если (NotAvailableBrush == nullptr)
149   Записывает в NotAvailableBrush значение FDirectLinkExtensionStyle::Get().GetBrush(TEXT("DirectLinkExtension.NotAvailable"))
150   Записывает в OutOfSyncBrush значение FDirectLinkExtensionStyle::Get().GetBrush(TEXT("DirectLinkExtension.OutOfSync"))
151   Записывает в UpToDateBrush значение FDirectLinkExtensionStyle::Get().GetBrush(TEXT("DirectLinkExtension.UpToDate"))
152   Записывает в AutoReimportBrush значение FDirectLinkExtensionStyle::Get().GetBrush(TEXT("DirectLinkExtension.AutoReimport"))
```

<a id="sym-196454"></a>

## UE::DatasmithImporter::SDirectLinkAssetThumbnailIndicator::GetVisibility

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAssetThumbnailIndicator.cpp, строка 156 · function

```
EVisibility UE::DatasmithImporter::SDirectLinkAssetThumbnailIndicator::GetVisibility() const
```

Возвращает результат ThumbnailIndicatorImpl::GetVisibility с аргументами AssetData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает ThumbnailIndicatorImpl::GetVisibility(AssetData)
```

<a id="sym-196455"></a>

## UE::DatasmithImporter::SDirectLinkAssetThumbnailIndicator::GetImageBrush

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAssetThumbnailIndicator.cpp, строка 161 · function

```
const FSlateBrush * UE::DatasmithImporter::SDirectLinkAssetThumbnailIndicator::GetImageBrush() const
```

AST · строки 161–177

```
163 Выбор ветви — switch (ThumbnailIndicatorImpl::GetSourceStatus(AssetData))
165   Ветка ThumbnailIndicatorImpl::EDirectLinkSourceStatus::NotAvailable
166     Возвращает NotAvailableBrush
167   Ветка ThumbnailIndicatorImpl::EDirectLinkSourceStatus::OutOfSync
168     Возвращает OutOfSyncBrush
169   Ветка ThumbnailIndicatorImpl::EDirectLinkSourceStatus::UpToDate
170     Возвращает UpToDateBrush
171   Ветка ThumbnailIndicatorImpl::EDirectLinkSourceStatus::AutoReimport
172     Возвращает AutoReimportBrush
173   Ветка ThumbnailIndicatorImpl::EDirectLinkSourceStatus::None
174   Ветка default
175     Возвращает nullptr
```

<a id="sym-196456"></a>

## UE::DatasmithImporter::SDirectLinkAssetThumbnailIndicator::OnObjectPropertyChanged

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAssetThumbnailIndicator.cpp, строка 179 · function

```
void UE::DatasmithImporter::SDirectLinkAssetThumbnailIndicator::OnObjectPropertyChanged(UObject * ModifiedObject,struct FPropertyChangedEvent &)
```

AST · строки 179–192

```
181 Если (ModifiedObject->IsA(UAssetImportData::StaticClass()))
183   Записывает в ModifiedObject значение ModifiedObject->GetOuter()
186 Объявляет — UObject* Asset = AssetData.FastGetAsset();
187 Если (Asset && Asset == ModifiedObject)
190   Записывает в AssetData значение FAssetData(Asset)
```

<a id="sym-196457"></a>

## UE::DatasmithImporter::SDirectLinkAssetThumbnailTooltip::Construct

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAssetThumbnailIndicator.cpp, строка 194 · function

```
void UE::DatasmithImporter::SDirectLinkAssetThumbnailTooltip::Construct(const FArguments & InArgs)
```

AST · строки 194–204

```
196 Записывает в AssetData значение InArgs._AssetData
197 Вызывает SetVisibility(MakeAttributeSP(this, &SDirectLinkAssetThumbnailTooltip::GetTooltipVisibility))
199 Операция — ChildSlot [ SNew(STextBlock) .Text(this, &SDirectLinkAssetThumbnailTooltip::GetTooltipText) ]
```

<a id="sym-196458"></a>

## UE::DatasmithImporter::SDirectLinkAssetThumbnailTooltip::GetTooltipVisibility

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAssetThumbnailIndicator.cpp, строка 206 · function

```
EVisibility UE::DatasmithImporter::SDirectLinkAssetThumbnailTooltip::GetTooltipVisibility() const
```

Возвращает результат ThumbnailIndicatorImpl::GetVisibility с аргументами AssetData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает ThumbnailIndicatorImpl::GetVisibility(AssetData)
```

<a id="sym-196459"></a>

## UE::DatasmithImporter::SDirectLinkAssetThumbnailTooltip::GetTooltipText

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAssetThumbnailIndicator.cpp, строка 211 · function

```
FText UE::DatasmithImporter::SDirectLinkAssetThumbnailTooltip::GetTooltipText() const
```

AST · строки 211–227

```
213 Выбор ветви — switch (ThumbnailIndicatorImpl::GetSourceStatus(AssetData))
215   Ветка ThumbnailIndicatorImpl::EDirectLinkSourceStatus::NotAvailable
216     Возвращает LOCTEXT("NotAvailableTooltip", "Direct Link source is not available.")
217   Ветка ThumbnailIndicatorImpl::EDirectLinkSourceStatus::OutOfSync
218     Возвращает LOCTEXT("OutOfSyncTooltip", "Asset is not synced to Direct Link source.")
219   Ветка ThumbnailIndicatorImpl::EDirectLinkSourceStatus::UpToDate
220     Возвращает LOCTEXT("UpToDateTooltip", "Asset is up-to-date with Direct Link source.")
221   Ветка ThumbnailIndicatorImpl::EDirectLinkSourceStatus::AutoReimport
222     Возвращает LOCTEXT("AutoReimportTooltip", "Asset will auto-reimport on Direct Link source change.")
223   Ветка ThumbnailIndicatorImpl::EDirectLinkSourceStatus::None
224   Ветка default
225     Возвращает FText()
```

<a id="sym-196460"></a>

## UE::DatasmithImporter::SDirectLinkAssetThumbnailIndicator::SLATE_BEGIN_ARGS

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAssetThumbnailIndicator.h, строка 20 · function

```
UE::DatasmithImporter::SDirectLinkAssetThumbnailIndicator::SLATE_BEGIN_ARGS(SDirectLinkAssetThumbnailIndicator)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-196461"></a>

## UE::DatasmithImporter::SDirectLinkAssetThumbnailIndicator::SLATE_ARGUMENT

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAssetThumbnailIndicator.h, строка 21 · prototype

```
UE::DatasmithImporter::SDirectLinkAssetThumbnailIndicator::SLATE_ARGUMENT(FAssetData,AssetData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-196462"></a>

## UE::DatasmithImporter::SDirectLinkAssetThumbnailIndicator::Construct

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAssetThumbnailIndicator.h, строка 24 · prototype

```
void UE::DatasmithImporter::SDirectLinkAssetThumbnailIndicator::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0197.md#sym-196451)

<a id="sym-196463"></a>

## UE::DatasmithImporter::SDirectLinkAssetThumbnailIndicator::~SDirectLinkAssetThumbnailIndicator

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAssetThumbnailIndicator.h, строка 26 · prototype

```
UE::DatasmithImporter::SDirectLinkAssetThumbnailIndicator::~SDirectLinkAssetThumbnailIndicator()
```

[Разбор связанной реализации](symbols-0197.md#sym-196452)

<a id="sym-196464"></a>

## UE::DatasmithImporter::SDirectLinkAssetThumbnailIndicator::GetVisibility

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAssetThumbnailIndicator.h, строка 29 · prototype

```
EVisibility UE::DatasmithImporter::SDirectLinkAssetThumbnailIndicator::GetVisibility() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196454)

<a id="sym-196465"></a>

## UE::DatasmithImporter::SDirectLinkAssetThumbnailIndicator::GetImageBrush

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAssetThumbnailIndicator.h, строка 31 · prototype

```
const FSlateBrush * UE::DatasmithImporter::SDirectLinkAssetThumbnailIndicator::GetImageBrush() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196455)

<a id="sym-196466"></a>

## UE::DatasmithImporter::SDirectLinkAssetThumbnailIndicator::OnObjectPropertyChanged

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAssetThumbnailIndicator.h, строка 33 · prototype

```
void UE::DatasmithImporter::SDirectLinkAssetThumbnailIndicator::OnObjectPropertyChanged(UObject * ModifiedObject,struct FPropertyChangedEvent &)
```

[Разбор связанной реализации](symbols-0197.md#sym-196456)

<a id="sym-196467"></a>

## UE::DatasmithImporter::SDirectLinkAssetThumbnailIndicator::CacheBrushes

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAssetThumbnailIndicator.h, строка 35 · prototype

```
void UE::DatasmithImporter::SDirectLinkAssetThumbnailIndicator::CacheBrushes()
```

[Разбор связанной реализации](symbols-0197.md#sym-196453)

<a id="sym-196468"></a>

## UE::DatasmithImporter::SDirectLinkAssetThumbnailTooltip::SLATE_BEGIN_ARGS

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAssetThumbnailIndicator.h, строка 52 · function

```
UE::DatasmithImporter::SDirectLinkAssetThumbnailTooltip::SLATE_BEGIN_ARGS(SDirectLinkAssetThumbnailTooltip)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-196469"></a>

## UE::DatasmithImporter::SDirectLinkAssetThumbnailTooltip::SLATE_ARGUMENT

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAssetThumbnailIndicator.h, строка 53 · prototype

```
UE::DatasmithImporter::SDirectLinkAssetThumbnailTooltip::SLATE_ARGUMENT(FAssetData,AssetData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-196470"></a>

## UE::DatasmithImporter::SDirectLinkAssetThumbnailTooltip::Construct

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAssetThumbnailIndicator.h, строка 60 · prototype

```
void UE::DatasmithImporter::SDirectLinkAssetThumbnailTooltip::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0197.md#sym-196457)

Комментарий исходника

```
Construct this widget.
@param InArgs Slate arguments
```

<a id="sym-196471"></a>

## UE::DatasmithImporter::SDirectLinkAssetThumbnailTooltip::GetTooltipVisibility

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAssetThumbnailIndicator.h, строка 63 · prototype

```
EVisibility UE::DatasmithImporter::SDirectLinkAssetThumbnailTooltip::GetTooltipVisibility() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196458)

<a id="sym-196472"></a>

## UE::DatasmithImporter::SDirectLinkAssetThumbnailTooltip::GetTooltipText

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAssetThumbnailIndicator.h, строка 65 · prototype

```
FText UE::DatasmithImporter::SDirectLinkAssetThumbnailTooltip::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196459)

<a id="sym-196473"></a>

## UE::DatasmithImporter::FDirectLinkExternalSourceInfo::FDirectLinkExternalSourceInfo

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAvailableSource.cpp, строка 32 · function

```
UE::DatasmithImporter::FDirectLinkExternalSourceInfo::FDirectLinkExternalSourceInfo(const TSharedRef<FDirectLinkExternalSource> & InExternalSource)
```

AST · строки 32–39

```
33 Инициализирует — : ExternalSource(InExternalSource)
35 Если (TOptional<FDirectLinkSourceDescription> ParsedSourceDescription = FDirectLinkUriResolver::TryParseDirectLinkUri(ExternalSource->GetSourceUri()))
37   Записывает в SourceDescription значение MoveTemp(ParsedSourceDescription.GetValue())
```

<a id="sym-196474"></a>

## UE::DatasmithImporter::SDirectLinkExternalSourceInfoRow::SLATE_BEGIN_ARGS

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAvailableSource.cpp, строка 48 · function

```
UE::DatasmithImporter::SDirectLinkExternalSourceInfoRow::SLATE_BEGIN_ARGS(SDirectLinkExternalSourceInfoRow)
```

AST · строки 48–49

```
49 Пустое тело функции.
```

<a id="sym-196475"></a>

## UE::DatasmithImporter::SDirectLinkExternalSourceInfoRow::SLATE_END_ARGS

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAvailableSource.cpp, строка 50 · function

```
UE::DatasmithImporter::SDirectLinkExternalSourceInfoRow::SLATE_END_ARGS()
```

Границы Ctags · строки 50–58

```
54 Записывает в ExternalSourceInfo значение InItem
56 Объявляет — FSuperRowType::FArguments Args = FSuperRowType::FArguments();
57 Вызывает FSuperRowType::Construct(Args, InOwner)
```

<a id="sym-196476"></a>

## UE::DatasmithImporter::SDirectLinkExternalSourceInfoRow::GenerateWidgetForColumn

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAvailableSource.cpp, строка 60 · function

```
TSharedRef<SWidget> UE::DatasmithImporter::SDirectLinkExternalSourceInfoRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 60–88

```
62 Объявляет — const FDirectLinkSourceDescription& SourceDescription = ExternalSourceInfo->SourceDescription;
64 Если (ColumnName == SDirectLinkSourceWindowUtils::ComputerColumnId)
66   Возвращает SNew(STextBlock) .Text(FText::FromString(SourceDescription.ComputerName))
69 Иначе
69   Если (ColumnName == SDirectLinkSourceWindowUtils::ProcessColumnId)
71     Возвращает SNew(STextBlock) .Text(FText::FromString(SourceDescription.ExecutableName))
74   Иначе
74     Если (ColumnName == SDirectLinkSourceWindowUtils::EndpointColumnId)
76       Возвращает SNew(STextBlock) .Text(FText::FromString(SourceDescription.EndpointName))
80     Иначе
80       Если (ColumnName == SDirectLinkSourceWindowUtils::SourceColumnId)
82         Возвращает SNew(STextBlock) .Text(FText::FromString(SourceDescription.SourceName))
86 Вызывает checkNoEntry()
87 Возвращает SNullWidget::NullWidget
```

<a id="sym-196477"></a>

## UE::DatasmithImporter::SDirectLinkAvailableSource::Construct

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAvailableSource.cpp, строка 94 · function

```
void UE::DatasmithImporter::SDirectLinkAvailableSource::Construct(const FArguments & InArgs)
```

AST · строки 94–198

```
96 Записывает в Window значение InArgs._WidgetWindow
98 Вызывает GenerateDirectLinkExternalSourceInfos()
100 Объявляет — TSharedRef<SHeaderRow> HeaderRow = SNew(SHeaderRow) // Computer + SHeaderRow::Column(SDirectLinkSourceWindowUtils::ComputerColumnId) .DefaultLabel(LOCTEXT("ComputerColumnLabel", "Computer")) // Process +SHeaderRow::Column(SDirectLinkSourceWindowUtils::ProcessColumnId) .DefaultLabel(LOCTEXT("ProcessColumnLabel", "Process")) // Endpoint + SHeaderRow::Column(SDirectLinkSourceWindowUtils::EndpointColumnId) .DefaultLabel(LOCTEXT("EndpointColumnLabel", "Endpoint")) // Source +SHeaderRow::Column(SDirectLinkSourceWindowUtils::SourceColumnId) .DefaultLabel(LOCTEXT("SourceColumnLabel", "Source"));
114 Операция — ChildSlot [ SNew(SVerticalBox) // No connection hint + SVerticalBox::Slot() .Padding(2.f) .FillHeight(TAttribute<float>(this, &SDirectLinkAvailableSource::GetNoConnectionHintFillHeight)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Visibility(this, &SDirectLinkAvailableSource::GetNoConnectionHintVisibility) .Text(LOCTEXT("ConnectionHintText", "No DirectLink source available.")) .AutoWrapText(true) .Justification(ETextJustify::Center) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 13)) ] // Connection view + SVerticalBox::Slot() .Padding(2.f) .VAlign(VAlign_Fill) [ SAssignNew(SourceListView, SListView< TSharedRef<FDirectLinkExternalSourceInfo>>) .Visibility(this, &SDirectLinkAvailableSource::GetConnectionViewVisibility) .ListItemsSource(&DirectLinkExternalSourceInfos) .OnGenerateRow(this, &SDirectLinkAvailableSource::OnGenerateRow) .OnSelectionChanged(this, &SDirectLinkAvailableSource::OnSelectionChanged) .SelectionMode(ESelectionMode::Single) .HeaderRow(HeaderRow) ] + SVerticalBox::Slot() .Padding(2.f) .AutoHeight() .VAlign(VAlign_Bottom) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(1) .ToolTipText(LOCTEXT("RefreshSourceListButtonTooltip", "Refresh the list of Direct Link sources.")) .OnClicked_Lambda([this]() { GenerateDirectLinkExternalSourceInfos(); SourceListView->RequestListRefresh(); return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Refresh")) ] ] +SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .Padding(5, 0) .AutoWidth() .HAlign(HAlign_Right) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(InArgs._ProceedButtonLabel) .ToolTipText(InArgs._ProceedButtonTooltip) .IsEnabled_Lambda([this]() { return SelectedSource.IsValid(); }) .OnClicked(this, &SDirectLinkAvailableSource::OnProceed) ] + SHorizontalBox::Slot() .Padding(5, 0) .AutoWidth() .HAlign(HAlign_Right) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(FText(LOCTEXT("CancelButton", "Cancel"))) .OnClicked(this, &SDirectLinkAvailableSource::OnCancel) ] ] ]
```

<a id="sym-196478"></a>

## UE::DatasmithImporter::SDirectLinkAvailableSource::Construct::__anon956c348b0102

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAvailableSource.cpp, строка 159 · function

```
UE::DatasmithImporter::SDirectLinkAvailableSource::Construct::__anon956c348b0102()
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — [this]
159 Вызывает GenerateDirectLinkExternalSourceInfos()
159 Вызывает SourceListView->RequestListRefresh()
159 Возвращает FReply::Handled()
```

<a id="sym-196479"></a>

## UE::DatasmithImporter::SDirectLinkAvailableSource::Construct::__anon956c348b0202

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAvailableSource.cpp, строка 182 · function

```
UE::DatasmithImporter::SDirectLinkAvailableSource::Construct::__anon956c348b0202()
```

Лямбда AST · строки 182–182

```
182 Захват лямбды — [this]
182 Возвращает SelectedSource.IsValid()
```

<a id="sym-196480"></a>

## UE::DatasmithImporter::SDirectLinkAvailableSource::GetNoConnectionHintFillHeight

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAvailableSource.cpp, строка 201 · function

```
float UE::DatasmithImporter::SDirectLinkAvailableSource::GetNoConnectionHintFillHeight() const
```

AST · строки 201–204

```
203 Возвращает DirectLinkExternalSourceInfos.Num() == 0 ? 1.f : 0.f
```

<a id="sym-196481"></a>

## UE::DatasmithImporter::SDirectLinkAvailableSource::GetNoConnectionHintVisibility

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAvailableSource.cpp, строка 206 · function

```
::EVisibility UE::DatasmithImporter::SDirectLinkAvailableSource::GetNoConnectionHintVisibility() const
```

AST · строки 206–209

```
208 Возвращает DirectLinkExternalSourceInfos.Num() ? ::EVisibility::Hidden : ::EVisibility::Visible
```

<a id="sym-196482"></a>

## UE::DatasmithImporter::SDirectLinkAvailableSource::GetConnectionViewVisibility

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAvailableSource.cpp, строка 211 · function

```
::EVisibility UE::DatasmithImporter::SDirectLinkAvailableSource::GetConnectionViewVisibility() const
```

AST · строки 211–214

```
213 Возвращает DirectLinkExternalSourceInfos.Num() ? ::EVisibility::Visible : ::EVisibility::Hidden
```

<a id="sym-196483"></a>

## UE::DatasmithImporter::SDirectLinkAvailableSource::GenerateDirectLinkExternalSourceInfos

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAvailableSource.cpp, строка 216 · function

```
void UE::DatasmithImporter::SDirectLinkAvailableSource::GenerateDirectLinkExternalSourceInfos()
```

AST · строки 216–223

```
218 Вызывает DirectLinkExternalSourceInfos.Empty(DirectLinkExternalSourceInfos.Num())
219 Перебор — for (const TSharedRef<FDirectLinkExternalSource>& ExternalSource : IDirectLinkExtensionModule::Get().GetManager().GetExternalSourceList())
221   Вызывает DirectLinkExternalSourceInfos.Add(MakeShared<FDirectLinkExternalSourceInfo>(ExternalSource))
```

<a id="sym-196484"></a>

## UE::DatasmithImporter::SDirectLinkAvailableSource::OnGenerateRow

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAvailableSource.cpp, строка 225 · function

```
TSharedRef<ITableRow> UE::DatasmithImporter::SDirectLinkAvailableSource::OnGenerateRow(TSharedRef<FDirectLinkExternalSourceInfo> Item,const TSharedRef<STableViewBase> & Owner) const
```

Возвращает результат SNew с аргументами SDirectLinkExternalSourceInfoRow, Item, Owner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает SNew(SDirectLinkExternalSourceInfoRow, Item, Owner)
```

<a id="sym-196485"></a>

## UE::DatasmithImporter::SDirectLinkAvailableSource::OnSelectionChanged

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAvailableSource.cpp, строка 230 · function

```
void UE::DatasmithImporter::SDirectLinkAvailableSource::OnSelectionChanged(TSharedPtr<FDirectLinkExternalSourceInfo> SelectedValue,ESelectInfo::Type SelectionType)
```

AST · строки 230–240

```
232 Если (SelectedValue)
234   Записывает в SelectedSource значение SelectedValue->ExternalSource
236 Иначе
238   Записывает в SelectedSource значение nullptr
```

<a id="sym-196486"></a>

## UE::DatasmithImporter::SDirectLinkAvailableSource::SLATE_BEGIN_ARGS

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAvailableSource.h, строка 22 · function

```
UE::DatasmithImporter::SDirectLinkAvailableSource::SLATE_BEGIN_ARGS(SDirectLinkAvailableSource)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-196487"></a>

## UE::DatasmithImporter::SDirectLinkAvailableSource::SLATE_ARGUMENT

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAvailableSource.h, строка 24 · prototype

```
UE::DatasmithImporter::SDirectLinkAvailableSource::SLATE_ARGUMENT(TSharedPtr<SWindow>,WidgetWindow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-196488"></a>

## UE::DatasmithImporter::SDirectLinkAvailableSource::~SDirectLinkAvailableSource

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAvailableSource.h, строка 31 · prototype

```
UE::DatasmithImporter::SDirectLinkAvailableSource::~SDirectLinkAvailableSource()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-196489"></a>

## UE::DatasmithImporter::SDirectLinkAvailableSource::SupportsKeyboardFocus

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAvailableSource.h, строка 33 · function

```
bool UE::DatasmithImporter::SDirectLinkAvailableSource::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-196490"></a>

## UE::DatasmithImporter::SDirectLinkAvailableSource::OnKeyDown

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAvailableSource.h, строка 35 · function

```
FReply UE::DatasmithImporter::SDirectLinkAvailableSource::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 35–43

```
37 Если (InKeyEvent.GetKey() == EKeys::Escape)
39   Возвращает OnCancel()
42 Возвращает FReply::Unhandled()
```

<a id="sym-196491"></a>

## UE::DatasmithImporter::SDirectLinkAvailableSource::GetShouldProceed

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAvailableSource.h, строка 45 · function

```
bool UE::DatasmithImporter::SDirectLinkAvailableSource::GetShouldProceed() const
```

AST · строки 45–45

```
45 Возвращает bShouldProceed
```

<a id="sym-196492"></a>

## UE::DatasmithImporter::SDirectLinkAvailableSource::GetSelectedSource

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAvailableSource.h, строка 47 · function

```
TSharedPtr<FDirectLinkExternalSource> UE::DatasmithImporter::SDirectLinkAvailableSource::GetSelectedSource() const
```

AST · строки 47–47

```
47 Возвращает SelectedSource
```

<a id="sym-196493"></a>

## UE::DatasmithImporter::SDirectLinkAvailableSource::GenerateDirectLinkExternalSourceInfos

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAvailableSource.h, строка 51 · prototype

```
void UE::DatasmithImporter::SDirectLinkAvailableSource::GenerateDirectLinkExternalSourceInfos()
```

[Разбор связанной реализации](symbols-0197.md#sym-196483)

<a id="sym-196494"></a>

## UE::DatasmithImporter::SDirectLinkAvailableSource::OnGenerateRow

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAvailableSource.h, строка 53 · prototype

```
TSharedRef<ITableRow> UE::DatasmithImporter::SDirectLinkAvailableSource::OnGenerateRow(TSharedRef<struct FDirectLinkExternalSourceInfo> Item,const TSharedRef<STableViewBase> & Owner) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196484)

<a id="sym-196495"></a>

## UE::DatasmithImporter::SDirectLinkAvailableSource::OnSelectionChanged

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAvailableSource.h, строка 55 · prototype

```
void UE::DatasmithImporter::SDirectLinkAvailableSource::OnSelectionChanged(TSharedPtr<struct FDirectLinkExternalSourceInfo>,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-0197.md#sym-196485)

<a id="sym-196496"></a>

## UE::DatasmithImporter::SDirectLinkAvailableSource::OnCancel

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAvailableSource.h, строка 57 · function

```
FReply UE::DatasmithImporter::SDirectLinkAvailableSource::OnCancel()
```

AST · строки 57–65

```
59 Записывает в bShouldProceed значение false
60 Если (Window.IsValid())
62   Вызывает Window.Pin()->RequestDestroyWindow()
64 Возвращает FReply::Handled()
```

<a id="sym-196497"></a>

## UE::DatasmithImporter::SDirectLinkAvailableSource::OnProceed

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAvailableSource.h, строка 67 · function

```
FReply UE::DatasmithImporter::SDirectLinkAvailableSource::OnProceed()
```

AST · строки 67–76

```
69 Если (SelectedSource.IsValid() && Window.IsValid())
71   Записывает в bShouldProceed значение true
72   Вызывает Window.Pin()->RequestDestroyWindow()
75 Возвращает FReply::Handled()
```

<a id="sym-196498"></a>

## UE::DatasmithImporter::SDirectLinkAvailableSource::GetNoConnectionHintFillHeight

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAvailableSource.h, строка 78 · prototype

```
float UE::DatasmithImporter::SDirectLinkAvailableSource::GetNoConnectionHintFillHeight() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196480)

<a id="sym-196499"></a>

## UE::DatasmithImporter::SDirectLinkAvailableSource::GetNoConnectionHintVisibility

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAvailableSource.h, строка 80 · prototype

```
::EVisibility UE::DatasmithImporter::SDirectLinkAvailableSource::GetNoConnectionHintVisibility() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196481)

<a id="sym-196500"></a>

## UE::DatasmithImporter::SDirectLinkAvailableSource::GetConnectionViewVisibility

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Private/SDirectLinkAvailableSource.h, строка 82 · prototype

```
::EVisibility UE::DatasmithImporter::SDirectLinkAvailableSource::GetConnectionViewVisibility() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196482)

<a id="sym-196501"></a>

## IDirectLinkExtensionEditorModule::Get

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Public/DirectLinkExtensionEditorModule.h, строка 22 · function

```
IDirectLinkExtensionEditorModule & IDirectLinkExtensionEditorModule::Get()
```

Границы Ctags · строки 22–25

```
24 Возвращает FModuleManager::LoadModuleChecked<IDirectLinkExtensionEditorModule>(DIRECTLINKEXTENSIONEDITOR_MODULE_NAME)
```

<a id="sym-196502"></a>

## IDirectLinkExtensionEditorModule::IsAvailable

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Public/DirectLinkExtensionEditorModule.h, строка 32 · function

```
bool IDirectLinkExtensionEditorModule::IsAvailable()
```

AST · строки 32–35

```
34 Возвращает FModuleManager::Get().IsModuleLoaded(DIRECTLINKEXTENSIONEDITOR_MODULE_NAME)
```

<a id="sym-196503"></a>

## IDirectLinkExtensionEditorModule::OverwriteUriResolver

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Public/DirectLinkExtensionEditorModule.h, строка 37 · function

```
void IDirectLinkExtensionEditorModule::OverwriteUriResolver(const TSharedRef<UE::DatasmithImporter::IUriResolver> & UriResolver)
```

AST · строки 37–40

```
39 Вызывает IDirectLinkExtensionModule::Get().OverwriteUriResolver(UriResolver)
```

<a id="sym-196504"></a>

## IDirectLinkExtensionEditorModule::GetManager

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Public/DirectLinkExtensionEditorModule.h, строка 42 · function

```
UE::DatasmithImporter::IDirectLinkManager & IDirectLinkExtensionEditorModule::GetManager() const
```

Границы Ctags · строки 42–45

```
44 Возвращает IDirectLinkExtensionModule::Get().GetManager()
```

<a id="sym-196505"></a>

## IDirectLinkExtensionEditorModule::DisplayDirectLinkSourcesDialog

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Public/DirectLinkExtensionEditorModule.h, строка 52 · prototype

```
TSharedPtr<UE::DatasmithImporter::FDirectLinkExternalSource> IDirectLinkExtensionEditorModule::DisplayDirectLinkSourcesDialog()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196506"></a>

## UDirectLinkSourceSearchFilter::AddFrontEndFilterExtensions

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/Public/DirectLinkSourceSearchFilter.h, строка 24 · prototype

```
void UDirectLinkSourceSearchFilter::AddFrontEndFilterExtensions(TSharedPtr<FFrontendFilterCategory> DefaultCategory,TArray<TSharedRef<FFrontendFilter>> & InOutFilterList) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196444)

Комментарий исходника

```
UContentBrowserFrontEndFilterExtension interface
```

<a id="sym-196507"></a>

## DumpSceneXML

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Private/DirectLinkTestLibrary.cpp, строка 29 · function

```
void DumpSceneXML(TSharedPtr<IDatasmithScene> SourceScene,FString FilePath,FString Suffix)
```

AST · строки 29–39

```
31 Записывает в Suffix значение TEXT(".") + Suffix + TEXT(".udatasmith")
32 Вызывает FilePath.ReplaceInline(TEXT(".udatasmith"), *Suffix)
33 Объявляет — TUniquePtr<FArchive> DumpFile(IFileManager::Get().CreateFileWriter(*FilePath));
34 Если (DumpFile && SourceScene.IsValid())
36   Объявляет — FDatasmithSceneXmlWriter DatasmithSceneXmlWriter;
37   Вызывает DatasmithSceneXmlWriter.Serialize(SourceScene.ToSharedRef(), *DumpFile)
```

<a id="sym-196508"></a>

## TranslateFile

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Private/DirectLinkTestLibrary.cpp, строка 41 · function

```
TSharedPtr<IDatasmithScene> TranslateFile(const FString & InFilePath,TSharedPtr<IDatasmithScene> InSourceScene=nullptr)
```

AST · строки 41–62

```
43 Объявляет — FDatasmithSceneSource Source;
44 Вызывает Source.SetSourceFile(InFilePath)
45 Объявляет — FDatasmithTranslatableSceneSource TranslatableSource(Source);
47 Если (!TranslatableSource.IsTranslatable())
49   Вызывает UE_LOGF(LogDirectLinkTest, Error, "Datasmith adapter import error: no suitable translator found for this source. Abort import.")
50   Возвращает nullptr
53 Объявляет — TSharedRef<IDatasmithScene> SourceScene = InSourceScene.IsValid() ? InSourceScene.ToSharedRef() : FDatasmithSceneFactory::CreateScene(*Source.GetSceneName());
55 Если (!TranslatableSource.Translate(SourceScene))
57   Вызывает UE_LOGF(LogDirectLinkTest, Error, "Datasmith import error: Scene translation failure. Abort import.")
58   Возвращает nullptr
61 Возвращает SourceScene
```

<a id="sym-196509"></a>

## UDirectLinkTestLibrary::TestParameters

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Private/DirectLinkTestLibrary.cpp, строка 65 · function

```
bool UDirectLinkTestLibrary::TestParameters()
```

AST · строки 65–81

```
67 Объявляет — bool ok = true;
68 Объявляет — DirectLink::FParameterStore Store;
69 Объявляет — DirectLink::TStoreKey<FString> Text;
70 Вызывает Store.RegisterParameter(Text, "text")
72 Объявляет — FString In = TEXT("test string value");
73 Объявляет — FString Out;
74 Обновляет ok операцией &= с ensure(Out == In)
76 Записывает в Text значение In
77 Записывает в Out значение Text
78 Обновляет ok операцией &= с ensure(Out == In)
80 Возвращает ok
```

<a id="sym-196510"></a>

## UDirectLinkTestLibrary::StartReceiver

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Private/DirectLinkTestLibrary.cpp, строка 112 · function

```
bool UDirectLinkTestLibrary::StartReceiver()
```

AST · строки 112–126

```
114 Вызывает StopReceiver()
116 Записывает в ReceiverState.Endpoint значение MakeUnique<DirectLink::FEndpoint>(TEXT("UDirectLinkTestLibrary-Receiver"))
117 Вызывает ReceiverState.Endpoint->SetVerbose()
118 Записывает в ReceiverState.Provider значение MakeShared<FTestSceneProvider>()
119 Записывает в ReceiverState.Destination значение ReceiverState.Endpoint->AddDestination( TEXT("stream-A"), DirectLink::EVisibility::Public, ReceiverState.Provider )
125 Возвращает ReceiverState.Endpoint.IsValid()
```

<a id="sym-196511"></a>

## UDirectLinkTestLibrary::StopReceiver

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Private/DirectLinkTestLibrary.cpp, строка 128 · function

```
bool UDirectLinkTestLibrary::StopReceiver()
```

AST · строки 128–132

```
130 Записывает в ReceiverState значение FReceiverState()
131 Возвращает true
```

<a id="sym-196512"></a>

## UDirectLinkTestLibrary::SetupReceiver

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Private/DirectLinkTestLibrary.cpp, строка 134 · function

```
bool UDirectLinkTestLibrary::SetupReceiver()
```

AST · строки 134–143

```
137 Если (!ReceiverState.Endpoint.IsValid())
139   Вызывает StartReceiver()
142 Возвращает true
```

<a id="sym-196513"></a>

## UDirectLinkTestLibrary::StartSender

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Private/DirectLinkTestLibrary.cpp, строка 147 · function

```
bool UDirectLinkTestLibrary::StartSender()
```

AST · строки 147–155

```
149 Вызывает StopSender()
151 Записывает в SenderState.SenderEndpoint значение MakeUnique<DirectLink::FEndpoint>(TEXT("UDirectLinkTestLibrary-Sender"))
152 Записывает в SenderState.Source значение SenderState.SenderEndpoint->AddSource(TEXT("stream-A"), DirectLink::EVisibility::Public)
153 Вызывает SenderState.SenderEndpoint->SetVerbose()
154 Возвращает true
```

<a id="sym-196514"></a>

## UDirectLinkTestLibrary::StopSender

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Private/DirectLinkTestLibrary.cpp, строка 157 · function

```
bool UDirectLinkTestLibrary::StopSender()
```

AST · строки 157–161

```
159 Записывает в SenderState значение FSenderState()
160 Возвращает true
```

<a id="sym-196515"></a>

## UDirectLinkTestLibrary::SetupSender

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Private/DirectLinkTestLibrary.cpp, строка 163 · function

```
bool UDirectLinkTestLibrary::SetupSender()
```

AST · строки 163–171

```
165 Если (!SenderState.SenderEndpoint.IsValid())
167   Вызывает StartSender()
170 Возвращает true
```

<a id="sym-196516"></a>

## UDirectLinkTestLibrary::SendScene

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Private/DirectLinkTestLibrary.cpp, строка 173 · function

```
bool UDirectLinkTestLibrary::SendScene(const FString & InFilePath)
```

AST · строки 173–198

```
175 Если (!SenderState.SenderEndpoint.IsValid())
177   Если (!StartSender())
179     Возвращает false
183 Вызывает UE_LOGF(LogDirectLinkTest, Display, "translate scene %ls...", *InFilePath)
186 Объявляет — TSharedPtr<IDatasmithScene> SourceScene = TranslateFile(InFilePath);
187 Вызывает DumpSceneXML(SourceScene, InFilePath, TEXT(".translated.udatasmith"))
188 Если (!SourceScene.IsValid())
190   Вызывает UE_LOGF(LogDirectLinkTest, Warning, "invalid scene")
191   Возвращает false
194 Вызывает SenderState.SenderEndpoint->SetSourceRoot(SenderState.Source, SourceScene.Get(), true)
195 Записывает в ReceiverState.DumpXMLFilePath значение InFilePath
197 Возвращает true
```

<a id="sym-196517"></a>

## UDirectLinkTestLibrary::DumpReceivedScene

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Private/DirectLinkTestLibrary.cpp, строка 200 · function

```
bool UDirectLinkTestLibrary::DumpReceivedScene()
```

AST · строки 200–216

```
202 Если (ReceiverState.Provider)
204   Перебор — for (auto& KV : ReceiverState.Provider->SceneReceivers)
206     Если (TSharedPtr<FDatasmithSceneReceiver>& DatasmithSceneReceiver = KV.Value)
208       Если (TSharedPtr<IDatasmithScene> Scene = DatasmithSceneReceiver->GetScene())
210         Вызывает DumpSceneXML(Scene, ReceiverState.DumpXMLFilePath, TEXT("Received"))
215 Возвращает true
```

<a id="sym-196518"></a>

## UDirectLinkTestLibrary::MakeEndpoint

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Private/DirectLinkTestLibrary.cpp, строка 221 · function

```
int UDirectLinkTestLibrary::MakeEndpoint(const FString & NiceName,bool bVerbose)
```

AST · строки 221–226

```
223 Объявляет — int32 Index = GEndpoints.Add(MakeUnique<DirectLink::FEndpoint>(NiceName));
224 Вызывает GEndpoints.Last()->SetVerbose(bVerbose)
225 Возвращает Index
```

<a id="sym-196519"></a>

## UDirectLinkTestLibrary::DeleteEndpoint

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Private/DirectLinkTestLibrary.cpp, строка 228 · function

```
bool UDirectLinkTestLibrary::DeleteEndpoint(int32 EndpointId)
```

AST · строки 228–237

```
230 Если (GEndpoints.IsValidIndex(EndpointId) && GEndpoints[EndpointId].IsValid())
232   Вызывает GEndpoints[EndpointId].Reset()
233   Возвращает true
236 Возвращает false
```

<a id="sym-196520"></a>

## UDirectLinkTestLibrary::AddPublicSource

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Private/DirectLinkTestLibrary.cpp, строка 239 · function

```
bool UDirectLinkTestLibrary::AddPublicSource(int32 EndpointId,FString SourceName)
```

AST · строки 239–248

```
241 Если (GEndpoints.IsValidIndex(EndpointId) && GEndpoints[EndpointId].IsValid())
243   Вызывает GEndpoints[EndpointId]->AddSource(SourceName, DirectLink::EVisibility::Public)
244   Возвращает true
247 Возвращает false
```

<a id="sym-196521"></a>

## UDirectLinkTestLibrary::AddPublicDestination

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Private/DirectLinkTestLibrary.cpp, строка 250 · function

```
bool UDirectLinkTestLibrary::AddPublicDestination(int32 EndpointId,FString DestName)
```

AST · строки 250–259

```
252 Если (GEndpoints.IsValidIndex(EndpointId) && GEndpoints[EndpointId].IsValid())
254   Вызывает GEndpoints[EndpointId]->AddDestination(DestName, DirectLink::EVisibility::Public, MakeShared<FTestSceneProvider>())
255   Возвращает true
258 Возвращает false
```

<a id="sym-196522"></a>

## UDirectLinkTestLibrary::DeleteAllEndpoint

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Private/DirectLinkTestLibrary.cpp, строка 261 · function

```
bool UDirectLinkTestLibrary::DeleteAllEndpoint()
```

AST · строки 261–265

```
263 Вызывает GEndpoints.Reset()
264 Возвращает true
```

<a id="sym-196523"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Private/DirectLinkTestLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDirectLinkTest,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-196524"></a>

## IMPLEMENT_MODULE

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Private/DirectLinkTestModule.cpp, строка 9 · prototype

```
IMPLEMENT_MODULE(FDirectLinkTestModule,DirectLinkTest)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-196525"></a>

## FTestSceneProvider::CanOpenNewConnection

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Private/TestSceneProvider.cpp, строка 7 · function

```
bool FTestSceneProvider::CanOpenNewConnection(const FSourceInformation & Source)
```

AST · строки 7–11

```
9 Объявляет — static bool tmp = true;
10 Возвращает tmp
```

<a id="sym-196526"></a>

## FTestSceneProvider::GetSceneReceiver

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Private/TestSceneProvider.cpp, строка 14 · function

```
TSharedPtr<DirectLink::ISceneReceiver> FTestSceneProvider::GetSceneReceiver(const FSourceInformation & Source)
```

AST · строки 14–22

```
16 Если (const auto* ElementPtr = SceneReceivers.Find(Source.Id))
18   Возвращает *ElementPtr
21 Возвращает SceneReceivers.Add(Source.Id, MakeShared<FDatasmithSceneReceiver>())
```

<a id="sym-196527"></a>

## FTestSceneProvider::CanOpenNewConnection

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Private/TestSceneProvider.h, строка 14 · prototype

```
bool FTestSceneProvider::CanOpenNewConnection(const FSourceInformation & Source)
```

[Разбор связанной реализации](symbols-0197.md#sym-196525)

<a id="sym-196528"></a>

## FTestSceneProvider::GetSceneReceiver

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Private/TestSceneProvider.h, строка 15 · prototype

```
TSharedPtr<DirectLink::ISceneReceiver> FTestSceneProvider::GetSceneReceiver(const FSourceInformation & Source)
```

[Разбор связанной реализации](symbols-0197.md#sym-196526)

<a id="sym-196529"></a>

## UDirectLinkTestLibrary::TestParameters

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Public/DirectLinkTestLibrary.h, строка 19 · prototype

```
bool UDirectLinkTestLibrary::TestParameters()
```

[Разбор связанной реализации](symbols-0197.md#sym-196509)

<a id="sym-196530"></a>

## UDirectLinkTestLibrary::StartReceiver

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Public/DirectLinkTestLibrary.h, строка 23 · prototype

```
bool UDirectLinkTestLibrary::StartReceiver()
```

[Разбор связанной реализации](symbols-0197.md#sym-196510)

<a id="sym-196531"></a>

## UDirectLinkTestLibrary::SetupReceiver

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Public/DirectLinkTestLibrary.h, строка 26 · prototype

```
bool UDirectLinkTestLibrary::SetupReceiver()
```

[Разбор связанной реализации](symbols-0197.md#sym-196512)

<a id="sym-196532"></a>

## UDirectLinkTestLibrary::StopReceiver

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Public/DirectLinkTestLibrary.h, строка 29 · prototype

```
bool UDirectLinkTestLibrary::StopReceiver()
```

[Разбор связанной реализации](symbols-0197.md#sym-196511)

<a id="sym-196533"></a>

## UDirectLinkTestLibrary::StartSender

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Public/DirectLinkTestLibrary.h, строка 33 · prototype

```
bool UDirectLinkTestLibrary::StartSender()
```

[Разбор связанной реализации](symbols-0197.md#sym-196513)

<a id="sym-196534"></a>

## UDirectLinkTestLibrary::SetupSender

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Public/DirectLinkTestLibrary.h, строка 36 · prototype

```
bool UDirectLinkTestLibrary::SetupSender()
```

[Разбор связанной реализации](symbols-0197.md#sym-196515)

<a id="sym-196535"></a>

## UDirectLinkTestLibrary::StopSender

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Public/DirectLinkTestLibrary.h, строка 39 · prototype

```
bool UDirectLinkTestLibrary::StopSender()
```

[Разбор связанной реализации](symbols-0197.md#sym-196514)

<a id="sym-196536"></a>

## UDirectLinkTestLibrary::SendScene

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Public/DirectLinkTestLibrary.h, строка 43 · prototype

```
bool UDirectLinkTestLibrary::SendScene(const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0197.md#sym-196516)

<a id="sym-196537"></a>

## UDirectLinkTestLibrary::DumpReceivedScene

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Public/DirectLinkTestLibrary.h, строка 46 · prototype

```
bool UDirectLinkTestLibrary::DumpReceivedScene()
```

[Разбор связанной реализации](symbols-0197.md#sym-196517)

<a id="sym-196538"></a>

## UDirectLinkTestLibrary::MakeEndpoint

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Public/DirectLinkTestLibrary.h, строка 53 · prototype

```
int UDirectLinkTestLibrary::MakeEndpoint(const FString & NiceName,bool bVerbose=true)
```

[Разбор связанной реализации](symbols-0197.md#sym-196518)

<a id="sym-196539"></a>

## UDirectLinkTestLibrary::DeleteEndpoint

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Public/DirectLinkTestLibrary.h, строка 56 · prototype

```
bool UDirectLinkTestLibrary::DeleteEndpoint(int32 EndpointId)
```

[Разбор связанной реализации](symbols-0197.md#sym-196519)

<a id="sym-196540"></a>

## UDirectLinkTestLibrary::AddPublicSource

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Public/DirectLinkTestLibrary.h, строка 59 · prototype

```
bool UDirectLinkTestLibrary::AddPublicSource(int32 EndpointId,FString SourceName)
```

[Разбор связанной реализации](symbols-0197.md#sym-196520)

<a id="sym-196541"></a>

## UDirectLinkTestLibrary::AddPublicDestination

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Public/DirectLinkTestLibrary.h, строка 62 · prototype

```
bool UDirectLinkTestLibrary::AddPublicDestination(int32 EndpointId,FString DestName)
```

[Разбор связанной реализации](symbols-0197.md#sym-196521)

<a id="sym-196542"></a>

## UDirectLinkTestLibrary::DeleteAllEndpoint

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Public/DirectLinkTestLibrary.h, строка 65 · prototype

```
bool UDirectLinkTestLibrary::DeleteAllEndpoint()
```

[Разбор связанной реализации](symbols-0197.md#sym-196522)

<a id="sym-196543"></a>

## FDirectLinkTestModule::Get

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Public/DirectLinkTestModule.h, строка 17 · function

```
FDirectLinkTestModule & FDirectLinkTestModule::Get()
```

Границы Ctags · строки 17–20

```
19 Возвращает FModuleManager::LoadModuleChecked<FDirectLinkTestModule>(DIRECTLINKTEST_MODULE_NAME)
```

<a id="sym-196544"></a>

## FDirectLinkTestModule::IsAvailable

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/Public/DirectLinkTestModule.h, строка 22 · function

```
bool FDirectLinkTestModule::IsAvailable()
```

AST · строки 22–25

```
24 Возвращает FModuleManager::Get().IsModuleLoaded(DIRECTLINKTEST_MODULE_NAME)
```

<a id="sym-196545"></a>

## DEFINE_LOG_CATEGORY

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/ExternalSource.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY(LogExternalSource)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-196546"></a>

## UE::DatasmithImporter::FExternalSource::FExternalSource

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/ExternalSource.cpp, строка 25 · function

```
UE::DatasmithImporter::FExternalSource::FExternalSource(const FSourceUri & InSourceUri)
```

AST · строки 25–27

```
26 Инициализирует — : SourceUri(InSourceUri)
27 Пустое тело функции.
```

<a id="sym-196547"></a>

## UE::DatasmithImporter::FExternalSource::~FExternalSource

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/ExternalSource.cpp, строка 29 · function

```
UE::DatasmithImporter::FExternalSource::~FExternalSource()
```

AST · строки 29–30

```
30 Пустое тело функции.
```

<a id="sym-196548"></a>

## UE::DatasmithImporter::FExternalSource::GetAssetTranslator

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/ExternalSource.cpp, строка 32 · function

```
const TSharedPtr<IDatasmithTranslator> & UE::DatasmithImporter::FExternalSource::GetAssetTranslator()
```

Границы Ctags · строки 32–48

```
34 Если (!AssetTranslator)
36   Объявляет — FDatasmithSceneSource SceneSource;
37   Вызывает SceneSource.SetSourceFile(GetFallbackFilepath())
38   Вызывает SceneSource.SetSceneName(GetSourceName())
40   Записывает в AssetTranslator значение FDatasmithTranslatorManager::Get().SelectFirstCompatible(SceneSource)
41   Если (AssetTranslator)
43     Вызывает AssetTranslator->SetSource(SceneSource)
47 Возвращает AssetTranslator
```

<a id="sym-196549"></a>

## UE::DatasmithImporter::FExternalSource::GetSceneName

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/ExternalSource.cpp, строка 50 · function

```
FString UE::DatasmithImporter::FExternalSource::GetSceneName() const
```

AST · строки 50–58

```
52 Если (SceneName.IsEmpty())
54   Возвращает GetSourceName()
57 Возвращает SceneName
```

<a id="sym-196550"></a>

## UE::DatasmithImporter::FExternalSource::SetSceneName

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/ExternalSource.cpp, строка 60 · function

```
void UE::DatasmithImporter::FExternalSource::SetSceneName(const TCHAR * InSceneName)
```

AST · строки 60–70

```
62 Если (InSceneName)
64   Записывает в SceneName значение InSceneName
66 Иначе
68   Вызывает SceneName.Reset()
```

<a id="sym-196551"></a>

## UE::DatasmithImporter::FExternalSource::TryLoad

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/ExternalSource.cpp, строка 73 · function

```
TSharedPtr<IDatasmithScene> UE::DatasmithImporter::FExternalSource::TryLoad()
```

AST · строки 73–97

```
75 Если (!IsAvailable())
77   Возвращает nullptr
79 Иначе
79   Если (!IsOutOfSync())
82     Возвращает GetDatasmithScene()
85 Объявляет — const FExternalSourceCapabilities Capabilities = GetCapabilities();
86 Если (Capabilities.bSupportSynchronousLoading)
88   Возвращает Load()
91 Если (Capabilities.bSupportAsynchronousLoading)
93   Возвращает AsyncLoad().Get()
96 Возвращает nullptr
```

<a id="sym-196552"></a>

## UE::DatasmithImporter::FExternalSource::Load

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/ExternalSource.cpp, строка 99 · function

```
TSharedPtr<IDatasmithScene> UE::DatasmithImporter::FExternalSource::Load()
```

AST · строки 99–119

```
101 Если (!GetCapabilities().bSupportSynchronousLoading || !IsAvailable())
104   Возвращает nullptr
106 Иначе
106   Если (!IsOutOfSync())
109     Возвращает GetDatasmithScene()
112 Объявляет — TSharedPtr<IDatasmithScene> LoadedScene = LoadImpl();
113 Если (LoadedScene)
115   Вызывает TriggerOnExternalSourceChanged()
118 Возвращает LoadedScene
```

<a id="sym-196553"></a>

## UE::DatasmithImporter::FExternalSource::AsyncLoad

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/ExternalSource.cpp, строка 121 · function

```
TFuture<TSharedPtr<IDatasmithScene>> UE::DatasmithImporter::FExternalSource::AsyncLoad()
```

AST · строки 121–175

```
123 Объявляет — TPromise<TSharedPtr<IDatasmithScene>> ScenePromise;
124 Объявляет — TFuture<TSharedPtr<IDatasmithScene>> SceneFuture = ScenePromise.GetFuture();
126 Если (!GetCapabilities().bSupportAsynchronousLoading || !IsAvailable())
129   Вызывает ScenePromise.EmplaceValue(nullptr)
130   Возвращает SceneFuture
132 Иначе
132   Если (!IsOutOfSync())
135     Вызывает ScenePromise.EmplaceValue(GetDatasmithScene())
136     Возвращает SceneFuture
139 Вызывает PendingPromiseQueue.Enqueue(MoveTemp(ScenePromise))
141 Если (!AsyncTaskNotification.IsValid())
145   Объявляет — FAsyncTaskNotificationConfig AsyncTaskConfig{ FText::Format(LOCTEXT("LoadingExternalSourceSlowTask", "Loading {0}..."), FText::FromString(GetSourceName())) };
146   Ветка препроцессора — #if WITH_EDITOR
147     Если (!GIsEditor || GIsPlayInEditorWorld)
149       Записывает в AsyncTaskConfig.bIsHeadless значение true
153   Записывает в AsyncTaskNotification значение MakeShared<FAsyncTaskNotification>(AsyncTaskConfig)
155   Если (!StartAsyncLoad())
157     Вызывает UE_LOGF(LogExternalSource, Error, "The Datasmith scene from source \"%ls\" could not be loaded.", *GetSourceName())
162     Вызывает AsyncTaskNotification->SetComplete(false)
163     Вызывает AsyncTaskNotification.Reset()
165     Если (FOptionalScenePromise* LastPromise = PendingPromiseQueue.Peek())
167       Вызывает (*LastPromise)->SetValue(nullptr)
168       Вызывает PendingPromiseQueue.Pop()
174 Возвращает SceneFuture
```

<a id="sym-196554"></a>

## UE::DatasmithImporter::FExternalSource::ClearOnExternalSourceLoadedDelegates

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/ExternalSource.cpp, строка 177 · function

```
void UE::DatasmithImporter::FExternalSource::ClearOnExternalSourceLoadedDelegates()
```

AST · строки 177–182

```
179 Вызывает OnExternalSourceChanged.Clear()
181 Вызывает CancelAsyncLoad()
```

<a id="sym-196555"></a>

## UE::DatasmithImporter::FExternalSource::CancelAsyncLoad

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/ExternalSource.cpp, строка 184 · function

```
void UE::DatasmithImporter::FExternalSource::CancelAsyncLoad()
```

AST · строки 184–203

```
188 Объявляет — TSharedPtr<IDatasmithScene> NullScene;
189 Объявляет — FOptionalScenePromise CurrentPromise;
191 Цикл с условием — while (PendingPromiseQueue.Dequeue(CurrentPromise))
193   Вызывает CurrentPromise->SetValue(NullScene)
198 Если (AsyncTaskNotification.IsValid())
200   Вызывает AsyncTaskNotification->SetComplete(false)
201   Вызывает AsyncTaskNotification.Reset()
```

<a id="sym-196556"></a>

## UE::DatasmithImporter::FExternalSource::TriggerOnExternalSourceChanged

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/ExternalSource.cpp, строка 205 · function

```
void UE::DatasmithImporter::FExternalSource::TriggerOnExternalSourceChanged()
```

AST · строки 205–227

```
207 Если (AsyncTaskNotification.IsValid())
209   Вызывает AsyncTaskNotification->SetComplete(true)
210   Вызывает AsyncTaskNotification.Reset()
213 Объявляет — TSharedPtr<IDatasmithScene> Scene = GetDatasmithScene();
215 Если (Scene.IsValid())
217   Вызывает Scene->SetName(*GetSceneName())
218   Вызывает ValidateDatasmithVersion()
219   Вызывает OnExternalSourceChanged.Broadcast(AsShared())
222 Объявляет — FOptionalScenePromise CurrentPromise;
223 Цикл с условием — while (PendingPromiseQueue.Dequeue(CurrentPromise))
225   Вызывает CurrentPromise->SetValue(Scene)
```

<a id="sym-196557"></a>

## UE::DatasmithImporter::FExternalSource::TranslatorLoadScene

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/ExternalSource.cpp, строка 229 · function

```
bool UE::DatasmithImporter::FExternalSource::TranslatorLoadScene(const TSharedRef<IDatasmithScene> & Scene)
```

AST · строки 229–235

```
231 Объявляет — bool bLoaded = false;
233 Записывает в SceneGuard значение MakeUnique<FDatasmithSceneGuard>(GetAssetTranslator(), Scene, bLoaded)
234 Возвращает bLoaded
```

<a id="sym-196558"></a>

## UE::DatasmithImporter::FExternalSource::ValidateDatasmithVersion

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/ExternalSource.cpp, строка 237 · function

```
void UE::DatasmithImporter::FExternalSource::ValidateDatasmithVersion() const
```

AST · строки 237–262

```
239 Если (TSharedPtr<IDatasmithScene> Scene = GetDatasmithScene())
242   Объявляет — float FileVersion;
243   Вызывает LexFromString(FileVersion, Scene->GetExporterVersion())
244   Объявляет — FString ExporterSDKVersion = Scene->GetExporterSDKVersion();
246   Объявляет — const bool bDisplayWarning = FileVersion > 0.f && FileVersion != FDatasmithUtils::GetDatasmithFormatVersionAsFloat();
247   Объявляет — const bool bIsNewer = FileVersion > 0.f && FileVersion > FDatasmithUtils::GetDatasmithFormatVersionAsFloat();
249   Если (bDisplayWarning)
251     Объявляет — const FString EngineVersion = FDatasmithUtils::GetEnterpriseVersionAsString();
252     Объявляет — const FString UpdateText = bIsNewer ? FString::Printf(TEXT("For best results, install Unreal Engine version %s or later."), *EngineVersion) : TEXT("For best results, update your Datasmith exporter plugin if possible.");
256     Вызывает UE_LOGF(LogExternalSource, Warning, "The imported Datasmith scene was created with a version of a Datasmith exporter (%ls) that doesn't match your Unreal Engine version (%ls). %ls", *ExporterSDKVersion, *EngineVersion, *UpdateText)
```

<a id="sym-196559"></a>

## FExternalSourceModule::StartupModule

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/ExternalSourceModule.cpp, строка 10 · function

```
void FExternalSourceModule::StartupModule()
```

AST · строки 10–13

```
12 Записывает в UriManager значение MakeUnique<UE::DatasmithImporter::FUriManager>()
```

<a id="sym-196560"></a>

## FExternalSourceModule::ShutdownModule

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/ExternalSourceModule.cpp, строка 15 · function

```
void FExternalSourceModule::ShutdownModule()
```

Передаёт управление UriManager.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает UriManager.Reset()
```

<a id="sym-196561"></a>

## FExternalSourceModule::GetManager

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/ExternalSourceModule.cpp, строка 20 · function

```
UE::DatasmithImporter::IUriManager & FExternalSourceModule::GetManager() const
```

Границы Ctags · строки 20–24

```
22 Вызывает check(UriManager.IsValid())
23 Возвращает *UriManager
```

<a id="sym-196562"></a>

## IMPLEMENT_MODULE

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/ExternalSourceModule.cpp, строка 29 · prototype

```
IMPLEMENT_MODULE(FExternalSourceModule,ExternalSource)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-196563"></a>

## UE::DatasmithImporter::FSourceUri::IsValid

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/SourceUri.cpp, строка 11 · function

```
bool UE::DatasmithImporter::FSourceUri::IsValid() const
```

AST · строки 11–18

```
13 Объявляет — const int32 SchemeDelimiterIndex = Uri.Find(GetSchemeDelimiter());
14 Объявляет — const int32 UriPathIndex = SchemeDelimiterIndex + GetSchemeDelimiter().Len();
17 Возвращает SchemeDelimiterIndex > 0 && (Uri.Len() - UriPathIndex) > 0
```

<a id="sym-196564"></a>

## UE::DatasmithImporter::FSourceUri::GetScheme

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/SourceUri.cpp, строка 20 · function

```
FStringView UE::DatasmithImporter::FSourceUri::GetScheme() const
```

AST · строки 20–31

```
22 Объявляет — const int32 SchemeSeparatorLocation = Uri.Find(GetSchemeDelimiter());
23 Объявляет — FStringView Scheme;
25 Если (SchemeSeparatorLocation != INDEX_NONE)
27   Записывает в Scheme значение FStringView(Uri).LeftChop(Uri.Len() - SchemeSeparatorLocation)
30 Возвращает Scheme
```

<a id="sym-196565"></a>

## UE::DatasmithImporter::FSourceUri::GetSchemeDelimiter

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/SourceUri.cpp, строка 33 · function

```
const FString & UE::DatasmithImporter::FSourceUri::GetSchemeDelimiter()
```

Границы Ctags · строки 33–38

```
36 Объявляет — static FString SchemeDelimiter(TEXT("://"));
37 Возвращает SchemeDelimiter
```

<a id="sym-196566"></a>

## UE::DatasmithImporter::FSourceUri::HasScheme

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/SourceUri.cpp, строка 40 · function

```
bool UE::DatasmithImporter::FSourceUri::HasScheme(const FString & InScheme) const
```

AST · строки 40–43

```
42 Возвращает Uri.StartsWith(InScheme + GetSchemeDelimiter())
```

<a id="sym-196567"></a>

## UE::DatasmithImporter::FSourceUri::GetPath

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/SourceUri.cpp, строка 45 · function

```
FStringView UE::DatasmithImporter::FSourceUri::GetPath() const
```

AST · строки 45–57

```
47 Объявляет — const int32 SchemeLen = GetScheme().Len() + GetSchemeDelimiter().Len();
49 Если (Uri.Len() > SchemeLen)
51   Возвращает FStringView(Uri) .RightChop(SchemeLen) //Remove the scheme .LeftChop(GetQuery().Len())
56 Возвращает FStringView()
```

<a id="sym-196568"></a>

## UE::DatasmithImporter::FSourceUri::GetQuery

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/SourceUri.cpp, строка 59 · function

```
FStringView UE::DatasmithImporter::FSourceUri::GetQuery() const
```

AST · строки 59–68

```
61 Объявляет — int32 QueryStartIndex;
62 Если (Uri.FindChar(GetQueryStartCharacter(), QueryStartIndex))
64   Возвращает FStringView(Uri).RightChop(QueryStartIndex)
67 Возвращает FStringView()
```

<a id="sym-196569"></a>

## UE::DatasmithImporter::FSourceUri::GetQueryMap

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/SourceUri.cpp, строка 70 · function

```
TMap<FString,FString> UE::DatasmithImporter::FSourceUri::GetQueryMap() const
```

AST · строки 70–105

```
72 Объявляет — FStringView Query = GetQuery();
73 Объявляет — TMap<FString, FString> Result;
75 Если (Query.Len() <= 0)
77   Возвращает Result
81 Вызывает Query.RightChopInline(1)
83 Цикл с условием — while (Query.Len())
85   Объявляет — int32 DelimiterIndex;
86   Если (!Query.FindChar(GetQueryAppendPairCharacter(), DelimiterIndex))
88     Записывает в DelimiterIndex значение Query.Len()
91   Объявляет — int32 EqualIndex;
92   Если (Query.FindChar(GetQueryPairCharacter(), EqualIndex) && EqualIndex < DelimiterIndex)
94     Объявляет — TPair<FString, FString> CurrentQuery;
95     Записывает в CurrentQuery.Key значение FString(Query.Left(EqualIndex))
96     Записывает в CurrentQuery.Value значение FString(Query.Mid(EqualIndex + 1 , DelimiterIndex - (EqualIndex + 1)))
98     Вызывает Result.Add(MoveTemp(CurrentQuery))
100     Вызывает Query.RightChopInline(DelimiterIndex)
104 Возвращает Result
```

<a id="sym-196570"></a>

## UE::DatasmithImporter::FSourceUri::GetFileScheme

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/SourceUri.cpp, строка 107 · function

```
const FString & UE::DatasmithImporter::FSourceUri::GetFileScheme()
```

Границы Ctags · строки 107–111

```
109 Объявляет — static FString Scheme(TEXT("file"));
110 Возвращает Scheme
```

<a id="sym-196571"></a>

## UE::DatasmithImporter::FSourceUri::FromFilePath

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/SourceUri.cpp, строка 113 · function

```
FSourceUri UE::DatasmithImporter::FSourceUri::FromFilePath(const FString & FilePath)
```

AST · строки 113–119

```
116 Объявляет — const FString AbsoluteFilePath = FPaths::ConvertRelativePathToFull(FilePath);
118 Возвращает FSourceUri(GetFileScheme(), AbsoluteFilePath)
```

<a id="sym-196572"></a>

## UE::DatasmithImporter::FSourceUri::FromAssetData

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/SourceUri.cpp, строка 121 · function

```
FSourceUri UE::DatasmithImporter::FSourceUri::FromAssetData(const FAssetData & AssetData)
```

AST · строки 121–131

```
123 Объявляет — const FAssetTagValueRef ValueRef = AssetData.TagsAndValues.FindTag(GetAssetDataTag());
125 Если (ValueRef.IsSet())
127   Возвращает FSourceUri(ValueRef.GetValue())
130 Возвращает FSourceUri()
```

<a id="sym-196573"></a>

## UE::DatasmithImporter::FSourceUri::GetAssetDataTag

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/SourceUri.cpp, строка 133 · function

```
FName UE::DatasmithImporter::FSourceUri::GetAssetDataTag()
```

AST · строки 133–137

```
135 Объявляет — static const FName SourceUriTag(TEXT("SourceUri"));
136 Возвращает SourceUriTag
```

<a id="sym-196574"></a>

## UE::DatasmithImporter::FSourceUriParsingTests::RunTest

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/SourceUri.cpp, строка 143 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSourceUriParsingTests,"Editor.Import.Datasmith.ExternalSource.Source URI Parsing",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool UE::DatasmithImporter::FSourceUriParsingTests::RunTest(const FString & Parameters)
```

AST · строки 143–214

```
145 Объявляет — const FString Scheme = TEXT("FooScheme");
146 Объявляет — const FString Path = TEXT("BarPath");
149 Объявляет — const FSourceUri InvalidUri = FSourceUri(Scheme);
150 Если (InvalidUri.IsValid())
152   Вызывает AddError(TEXT("FSourceUri with only a scheme are not valid."))
153   Возвращает false
156 Объявляет — const FSourceUri ValidUri = FSourceUri(Scheme, Path);
157 Если (!ValidUri.IsValid())
159   Вызывает AddError(TEXT("FSourceUri with a scheme and a path should be valid."))
160   Возвращает false
162 Иначе
162   Если (ValidUri.GetScheme() != Scheme)
164     Вызывает AddError(TEXT("GetScheme() does not return the same value passed during construction."))
165     Возвращает false
167   Иначе
167     Если (ValidUri.GetPath() != Path)
169       Вызывает AddError(TEXT("GetPath() does not return the same value passed during construction."))
170       Возвращает false
175 Объявляет — const TArray<TPair<FString, FString>> EmptyArray;
176 Объявляет — const FSourceUri NoQueryUri = FSourceUri(Scheme, Path, EmptyArray);
177 Если (!NoQueryUri.GetQuery().IsEmpty() || !NoQueryUri.GetQueryMap().IsEmpty())
179   Вызывает AddError(TEXT("Uri should not have any query."))
180   Возвращает false
183 Объявляет — const TPair<FString, FString> DummyPair(TEXT("FooProperty"), TEXT("BarValue"));
184 Объявляет — const TArray<TPair<FString, FString>> ParameterValueArray { DummyPair };
185 Объявляет — const TSet<TPair<FString, FString>> ParameterValueSet { DummyPair };
186 Объявляет — const TMap<FString, FString> ParameterValueMap { DummyPair };
188 Объявляет — const FSourceUri ArrayUri = FSourceUri(Scheme, Path, ParameterValueArray);
189 Объявляет — const FSourceUri SetUri = FSourceUri(Scheme, Path, ParameterValueSet);
190 Объявляет — const FSourceUri MapUri = FSourceUri(Scheme, Path, ParameterValueMap);
191 Если (ArrayUri != SetUri || SetUri != MapUri)
193   Вызывает AddError(TEXT("Query constructor does not give same result depending on the collection used."))
194   Возвращает false
197 Объявляет — const TMap<FString, FString> QueryMap = ArrayUri.GetQueryMap();
198 Если (const FString* Value = QueryMap.Find(DummyPair.Key))
200   Если (**Value != DummyPair.Value)
202     Вызывает AddError(TEXT("GetQueryMap() could not produce valid query map."))
203     Возвращает false
206 Иначе
208   Вызывает AddError(TEXT("GetQueryMap() could not produce valid query map."))
209   Возвращает false
213 Возвращает true
```

<a id="sym-196575"></a>

## UE::DatasmithImporter::FUriManager::GetOrCreateExternalSource

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/UriManager.cpp, строка 9 · function

```
TSharedPtr<FExternalSource> UE::DatasmithImporter::FUriManager::GetOrCreateExternalSource(const FSourceUri & Uri) const
```

AST · строки 9–17

```
11 Если (const TSharedPtr<IUriResolver> Resolver = GetFirstCompatibleResolver(Uri))
13   Возвращает Resolver->GetOrCreateExternalSource(Uri)
16 Возвращает nullptr
```

<a id="sym-196576"></a>

## UE::DatasmithImporter::FUriManager::CanResolveUri

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/UriManager.cpp, строка 19 · function

```
bool UE::DatasmithImporter::FUriManager::CanResolveUri(const FSourceUri & Uri) const
```

AST · строки 19–22

```
21 Возвращает GetFirstCompatibleResolver(Uri) != nullptr
```

<a id="sym-196577"></a>

## UE::DatasmithImporter::FUriManager::RegisterResolver

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/UriManager.cpp, строка 24 · function

```
void UE::DatasmithImporter::FUriManager::RegisterResolver(FName InResolverName,const TSharedRef<IUriResolver> & InUrinResolver)
```

AST · строки 24–28

```
26 Вызывает RegisteredResolvers.Emplace(InResolverName, InUrinResolver)
27 Вызывает InvalidateCache()
```

<a id="sym-196578"></a>

## UE::DatasmithImporter::FUriManager::UnregisterResolver

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/UriManager.cpp, строка 30 · function

```
bool UE::DatasmithImporter::FUriManager::UnregisterResolver(FName InResolverName)
```

AST · строки 30–41

```
32 Объявляет — const int32 NumberOfEntryRemoved = RegisteredResolvers.RemoveAll( [&InResolverName](const FUriResolverRegisterInformation& RegisterInformation) { return RegisterInformation.Name == InResolverName; } );
38 Вызывает InvalidateCache()
40 Возвращает NumberOfEntryRemoved > 0
```

<a id="sym-196579"></a>

## UE::DatasmithImporter::FUriManager::UnregisterResolver::__anon015e0ccf0102

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/UriManager.cpp, строка 34 · function

```
UE::DatasmithImporter::FUriManager::UnregisterResolver::__anon015e0ccf0102(const FUriResolverRegisterInformation& RegisterInformation)
```

Лямбда AST · строки 34–36

```
33 Захват лямбды — [&InResolverName]
35 Возвращает RegisterInformation.Name == InResolverName
```

<a id="sym-196580"></a>

## UE::DatasmithImporter::FUriManager::GetSupportedSchemes

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/UriManager.cpp, строка 43 · function

```
const TArray<FName> & UE::DatasmithImporter::FUriManager::GetSupportedSchemes() const
```

Границы Ctags · строки 43–56

```
45 Если (CachedSchemes.Num() == 0 && RegisteredResolvers.Num() > 0)
47   Вызывает CachedSchemes.Reserve(RegisteredResolvers.Num())
49   Перебор — for (const FUriResolverRegisterInformation& RegisterInfo : RegisteredResolvers)
51     Вызывает CachedSchemes.Add(RegisterInfo.UriResolver->GetScheme())
55 Возвращает CachedSchemes
```

<a id="sym-196581"></a>

## UE::DatasmithImporter::FUriManager::GetFirstCompatibleResolver

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/UriManager.cpp, строка 58 · function

```
TSharedPtr<IUriResolver> UE::DatasmithImporter::FUriManager::GetFirstCompatibleResolver(const FSourceUri & Uri) const
```

AST · строки 58–69

```
60 Перебор — for (const FUriResolverRegisterInformation& RegisterInfo : RegisteredResolvers)
62   Если (RegisterInfo.UriResolver->CanResolveUri(Uri))
64     Возвращает RegisterInfo.UriResolver
68 Возвращает nullptr
```

<a id="sym-196582"></a>

## UE::DatasmithImporter::FUriManager::InvalidateCache

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/UriManager.cpp, строка 71 · function

```
void UE::DatasmithImporter::FUriManager::InvalidateCache()
```

Передаёт управление CachedSchemes.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает CachedSchemes.Reset()
```

<a id="sym-196583"></a>

## UE::DatasmithImporter::FUriManager::BrowseExternalSource

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/UriManager.cpp, строка 77 · function

```
TSharedPtr<FExternalSource> UE::DatasmithImporter::FUriManager::BrowseExternalSource(const FName & UriScheme,const FSourceUri & DefaultSourceUri) const
```

AST · строки 77–88

```
79 Перебор — for (const FUriResolverRegisterInformation& RegisterInfo : RegisteredResolvers)
81   Если (RegisterInfo.UriResolver->GetScheme() == UriScheme)
83     Возвращает RegisterInfo.UriResolver->BrowseExternalSource(DefaultSourceUri)
87 Возвращает nullptr
```

<a id="sym-196584"></a>

## UE::DatasmithImporter::FUriResolverRegisterInformation::FUriResolverRegisterInformation

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/UriManager.h, строка 14 · function

```
UE::DatasmithImporter::FUriResolverRegisterInformation::FUriResolverRegisterInformation(FName InName,const TSharedRef<IUriResolver> & InUriResolver)
```

AST · строки 14–17

```
15 Инициализирует — : Name(InName) , UriResolver(InUriResolver)
17 Пустое тело функции.
```

<a id="sym-196585"></a>

## UE::DatasmithImporter::FUriManager::GetOrCreateExternalSource

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/UriManager.h, строка 27 · prototype

```
TSharedPtr<FExternalSource> UE::DatasmithImporter::FUriManager::GetOrCreateExternalSource(const FSourceUri & URI) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196575)

Комментарий исходника

```
IUriManager interface begin
```

<a id="sym-196586"></a>

## UE::DatasmithImporter::FUriManager::CanResolveUri

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/UriManager.h, строка 28 · prototype

```
bool UE::DatasmithImporter::FUriManager::CanResolveUri(const FSourceUri & URI) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196576)

<a id="sym-196587"></a>

## UE::DatasmithImporter::FUriManager::RegisterResolver

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/UriManager.h, строка 29 · prototype

```
void UE::DatasmithImporter::FUriManager::RegisterResolver(FName ResolverName,const TSharedRef<IUriResolver> & UriResolver)
```

[Разбор связанной реализации](symbols-0197.md#sym-196577)

<a id="sym-196588"></a>

## UE::DatasmithImporter::FUriManager::UnregisterResolver

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/UriManager.h, строка 30 · prototype

```
bool UE::DatasmithImporter::FUriManager::UnregisterResolver(FName ResolverName)
```

[Разбор связанной реализации](symbols-0197.md#sym-196578)

<a id="sym-196589"></a>

## UE::DatasmithImporter::FUriManager::GetSupportedSchemes

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/UriManager.h, строка 31 · prototype

```
const TArray<FName> & UE::DatasmithImporter::FUriManager::GetSupportedSchemes() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196580)

<a id="sym-196590"></a>

## UE::DatasmithImporter::FUriManager::BrowseExternalSource

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/UriManager.h, строка 33 · prototype

```
TSharedPtr<FExternalSource> UE::DatasmithImporter::FUriManager::BrowseExternalSource(const FName & UriScheme,const FSourceUri & DefaultSourceUri) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196583)

<a id="sym-196591"></a>

## UE::DatasmithImporter::FUriManager::GetFirstCompatibleResolver

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/UriManager.h, строка 38 · prototype

```
TSharedPtr<IUriResolver> UE::DatasmithImporter::FUriManager::GetFirstCompatibleResolver(const FSourceUri & Uri) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196581)

<a id="sym-196592"></a>

## UE::DatasmithImporter::FUriManager::InvalidateCache

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Private/UriManager.h, строка 40 · prototype

```
void UE::DatasmithImporter::FUriManager::InvalidateCache()
```

[Разбор связанной реализации](symbols-0197.md#sym-196582)

<a id="sym-196593"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/ExternalSource.h, строка 31 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogExternalSource,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-196594"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/ExternalSource.h, строка 33 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(OnExternalSourceChangedDelegate,const TSharedRef<UE::DatasmithImporter::FExternalSource> &)
```

Явное объявление · строки 33–33

```
Объявляет многоадресный делегат. Аргументы объявления — (OnExternalSourceChangedDelegate,const TSharedRef<UE::DatasmithImporter::FExternalSource> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-196595"></a>

## UE::DatasmithImporter::FExternalSource::FExternalSource

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/ExternalSource.h, строка 55 · prototype

```
UE::DatasmithImporter::FExternalSource::FExternalSource(const FSourceUri & InSourceUri)
```

[Разбор связанной реализации](symbols-0197.md#sym-196546)

<a id="sym-196596"></a>

## UE::DatasmithImporter::FExternalSource::~FExternalSource

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/ExternalSource.h, строка 57 · prototype

```
UE::DatasmithImporter::FExternalSource::~FExternalSource()
```

[Разбор связанной реализации](symbols-0197.md#sym-196547)

<a id="sym-196597"></a>

## UE::DatasmithImporter::FExternalSource::GetSourceName

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/ExternalSource.h, строка 59 · prototype

```
FString UE::DatasmithImporter::FExternalSource::GetSourceName() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196598"></a>

## UE::DatasmithImporter::FExternalSource::GetSourceUri

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/ExternalSource.h, строка 61 · function

```
const FSourceUri & UE::DatasmithImporter::FExternalSource::GetSourceUri() const
```

Границы Ctags · строки 61–61

```
61 Возвращает SourceUri
```

<a id="sym-196599"></a>

## UE::DatasmithImporter::FExternalSource::IsAvailable

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/ExternalSource.h, строка 66 · prototype

```
bool UE::DatasmithImporter::FExternalSource::IsAvailable() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196600"></a>

## UE::DatasmithImporter::FExternalSource::IsOutOfSync

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/ExternalSource.h, строка 71 · prototype

```
bool UE::DatasmithImporter::FExternalSource::IsOutOfSync() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196601"></a>

## UE::DatasmithImporter::FExternalSource::GetSourceHash

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/ExternalSource.h, строка 76 · prototype

```
FMD5Hash UE::DatasmithImporter::FExternalSource::GetSourceHash() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196602"></a>

## UE::DatasmithImporter::FExternalSource::GetCapabilities

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/ExternalSource.h, строка 78 · prototype

```
FExternalSourceCapabilities UE::DatasmithImporter::FExternalSource::GetCapabilities() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196603"></a>

## UE::DatasmithImporter::FExternalSource::GetDatasmithScene

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/ExternalSource.h, строка 83 · prototype

```
TSharedPtr<IDatasmithScene> UE::DatasmithImporter::FExternalSource::GetDatasmithScene() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196604"></a>

## UE::DatasmithImporter::FExternalSource::GetFallbackFilepath

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/ExternalSource.h, строка 88 · prototype

```
FString UE::DatasmithImporter::FExternalSource::GetFallbackFilepath() const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196605"></a>

## UE::DatasmithImporter::FExternalSource::GetAssetTranslator

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/ExternalSource.h, строка 95 · prototype

```
const TSharedPtr<IDatasmithTranslator> & UE::DatasmithImporter::FExternalSource::GetAssetTranslator()
```

[Разбор связанной реализации](symbols-0197.md#sym-196548)

Комментарий исходника

```
DISCLAIMER: The translator is exposed here as a temporary workaround in order to set the import option before the load
		   and load assets with bulk data (StaticMeshes/LoadLevelSequence/etc.). We should not rely on this for anything
		   else as this will be removed once Import options can be set directly on FExternalSource.
```

<a id="sym-196606"></a>

## UE::DatasmithImporter::FExternalSource::GetSceneName

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/ExternalSource.h, строка 101 · prototype

```
FString UE::DatasmithImporter::FExternalSource::GetSceneName() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196549)

Комментарий исходника

```
Return the name of the scene that will be loaded.
#ueent_todo This is only required because of the way the Datasmith reimport works. Consider removing it when we adapt the ExternalSource to interchange.
```

<a id="sym-196607"></a>

## UE::DatasmithImporter::FExternalSource::SetSceneName

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/ExternalSource.h, строка 107 · prototype

```
void UE::DatasmithImporter::FExternalSource::SetSceneName(const TCHAR * SceneName)
```

[Разбор связанной реализации](symbols-0197.md#sym-196550)

Комментарий исходника

```
Override the name of the scene that will be loaded. If the pointer is nullptr, the override will be reset.
#ueent_todo This is only required because of the way the Datasmith reimport works. Consider removing it when we adapt the ExternalSource to interchange.
```

<a id="sym-196608"></a>

## UE::DatasmithImporter::FExternalSource::TryLoad

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/ExternalSource.h, строка 112 · prototype

```
TSharedPtr<IDatasmithScene> UE::DatasmithImporter::FExternalSource::TryLoad()
```

[Разбор связанной реализации](symbols-0197.md#sym-196551)

Комментарий исходника

```
Attempt to load the FExternalSource according to its supported capabilities.
```

<a id="sym-196609"></a>

## UE::DatasmithImporter::FExternalSource::Load

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/ExternalSource.h, строка 118 · prototype

```
TSharedPtr<IDatasmithScene> UE::DatasmithImporter::FExternalSource::Load()
```

[Разбор связанной реализации](symbols-0197.md#sym-196552)

Комментарий исходника

```
Load the external source and return a valid IDatasmithScene TSharedPtr if successful.
The FExternalSource must have the FExternalSourceCapabilities::bSupportSynchronousLoading enabled to call this.
```

<a id="sym-196610"></a>

## UE::DatasmithImporter::FExternalSource::AsyncLoad

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/ExternalSource.h, строка 124 · prototype

```
TFuture<TSharedPtr<IDatasmithScene>> UE::DatasmithImporter::FExternalSource::AsyncLoad()
```

[Разбор связанной реализации](symbols-0197.md#sym-196553)

Комментарий исходника

```
Load the external source asynchronously, the returned TFuture gives a valid IDatasmithScene TSharedPtr if successful.
The FExternalSource must have the FExternalSourceCapabilities::bSupportAsynchronousLoading enabled to call this.
```

<a id="sym-196611"></a>

## UE::DatasmithImporter::FExternalSource::IsAsyncLoading

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/ExternalSource.h, строка 129 · function

```
bool UE::DatasmithImporter::FExternalSource::IsAsyncLoading() const
```

Возвращает результат AsyncTaskNotification.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает AsyncTaskNotification.IsValid()
```

<a id="sym-196612"></a>

## UE::DatasmithImporter::FExternalSource::CancelAsyncLoad

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/ExternalSource.h, строка 134 · prototype

```
void UE::DatasmithImporter::FExternalSource::CancelAsyncLoad()
```

[Разбор связанной реализации](symbols-0197.md#sym-196555)

Комментарий исходника

```
Cancel any pending AsyncLoad() operation, pending TFuture will return invalid TSharedPtr.
```

<a id="sym-196613"></a>

## UE::DatasmithImporter::FExternalSource::LoadImpl

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/ExternalSource.h, строка 148 · prototype

```
TSharedPtr<IDatasmithScene> UE::DatasmithImporter::FExternalSource::LoadImpl()
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196614"></a>

## UE::DatasmithImporter::FExternalSource::StartAsyncLoad

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/ExternalSource.h, строка 155 · prototype

```
bool UE::DatasmithImporter::FExternalSource::StartAsyncLoad()
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196615"></a>

## UE::DatasmithImporter::FExternalSource::ClearOnExternalSourceLoadedDelegates

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/ExternalSource.h, строка 161 · prototype

```
void UE::DatasmithImporter::FExternalSource::ClearOnExternalSourceLoadedDelegates()
```

[Разбор связанной реализации](symbols-0197.md#sym-196554)

Комментарий исходника

```
Interrupt async task notification and clear all registered delegates. 
Used for when a source becomes unavailable.
```

<a id="sym-196616"></a>

## UE::DatasmithImporter::FExternalSource::TriggerOnExternalSourceChanged

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/ExternalSource.h, строка 166 · prototype

```
void UE::DatasmithImporter::FExternalSource::TriggerOnExternalSourceChanged()
```

[Разбор связанной реализации](symbols-0197.md#sym-196556)

Комментарий исходника

```
Broadcast OnExternalSourceChanged delegates and set pending TPromises.
```

<a id="sym-196617"></a>

## UE::DatasmithImporter::FExternalSource::TranslatorLoadScene

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/ExternalSource.h, строка 171 · prototype

```
bool UE::DatasmithImporter::FExternalSource::TranslatorLoadScene(const TSharedRef<IDatasmithScene> & Scene)
```

[Разбор связанной реализации](symbols-0197.md#sym-196557)

Комментарий исходника

```
Loads a scene from the translator and starts a new translator load lifecycle.
```

<a id="sym-196618"></a>

## UE::DatasmithImporter::FExternalSource::ValidateDatasmithVersion

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/ExternalSource.h, строка 177 · prototype

```
void UE::DatasmithImporter::FExternalSource::ValidateDatasmithVersion() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196558)

<a id="sym-196619"></a>

## IExternalSourceModule::Get

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/ExternalSourceModule.h, строка 21 · function

```
IExternalSourceModule & IExternalSourceModule::Get()
```

Границы Ctags · строки 21–24

```
23 Возвращает FModuleManager::LoadModuleChecked<IExternalSourceModule>(EXTERNALSOURCE_MODULE_NAME)
```

<a id="sym-196620"></a>

## IExternalSourceModule::IsAvailable

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/ExternalSourceModule.h, строка 26 · function

```
bool IExternalSourceModule::IsAvailable()
```

AST · строки 26–29

```
28 Возвращает FModuleManager::Get().IsModuleLoaded(EXTERNALSOURCE_MODULE_NAME)
```

<a id="sym-196621"></a>

## IExternalSourceModule::GetManager

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/ExternalSourceModule.h, строка 31 · prototype

```
UE::DatasmithImporter::IUriManager & IExternalSourceModule::GetManager() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196622"></a>

## IExternalSourceModule::GetOrCreateExternalSource

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/ExternalSourceModule.h, строка 33 · function

```
TSharedPtr<UE::DatasmithImporter::FExternalSource> IExternalSourceModule::GetOrCreateExternalSource(const UE::DatasmithImporter::FSourceUri & Uri)
```

AST · строки 33–36

```
35 Возвращает Get().GetManager().GetOrCreateExternalSource(Uri)
```

<a id="sym-196623"></a>

## UE::DatasmithImporter::IUriManager::~IUriManager

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/IUriManager.h, строка 24 · prototype

```
UE::DatasmithImporter::IUriManager::~IUriManager()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-196624"></a>

## UE::DatasmithImporter::IUriManager::GetOrCreateExternalSource

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/IUriManager.h, строка 30 · prototype

```
TSharedPtr<FExternalSource> UE::DatasmithImporter::IUriManager::GetOrCreateExternalSource(const FSourceUri & Uri) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196625"></a>

## UE::DatasmithImporter::IUriManager::CanResolveUri

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/IUriManager.h, строка 35 · prototype

```
bool UE::DatasmithImporter::IUriManager::CanResolveUri(const FSourceUri & Uri) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196626"></a>

## UE::DatasmithImporter::IUriManager::RegisterResolver

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/IUriManager.h, строка 40 · prototype

```
void UE::DatasmithImporter::IUriManager::RegisterResolver(FName ResolverName,const TSharedRef<IUriResolver> & UriResolver)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196627"></a>

## UE::DatasmithImporter::IUriManager::UnregisterResolver

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/IUriManager.h, строка 45 · prototype

```
bool UE::DatasmithImporter::IUriManager::UnregisterResolver(FName ResolverName)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196628"></a>

## UE::DatasmithImporter::IUriManager::GetSupportedSchemes

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/IUriManager.h, строка 50 · prototype

```
const TArray<FName> & UE::DatasmithImporter::IUriManager::GetSupportedSchemes() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196629"></a>

## UE::DatasmithImporter::IUriManager::BrowseExternalSource

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/IUriManager.h, строка 56 · prototype

```
TSharedPtr<FExternalSource> UE::DatasmithImporter::IUriManager::BrowseExternalSource(const FName & UriScheme,const FSourceUri & DefaultSourceUri=FSourceUri ()) const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196630"></a>

## UE::DatasmithImporter::IUriManager::TryGetExternalSourceFromImportData

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/IUriManager.h, строка 59 · function

```
TSharedPtr<FExternalSource> UE::DatasmithImporter::IUriManager::TryGetExternalSourceFromImportData(const ImportDataType & ImportSourceData) const
```

AST · строки 59–77

```
61 Объявляет — FSourceUri SourceUri(ImportSourceData.DatasmithImportInfo.SourceUri);
64 Если (SourceUri.IsValid())
66   Возвращает GetOrCreateExternalSource(SourceUri)
69 Объявляет — const FAssetImportInfo::FSourceFile* FirstFileInfo = ImportSourceData.SourceData.SourceFiles.GetData();
70 Если (FirstFileInfo)
72   Записывает в SourceUri значение FSourceUri::FromFilePath(FirstFileInfo->RelativeFilename)
73   Возвращает GetOrCreateExternalSource(SourceUri)
76 Возвращает nullptr
```

<a id="sym-196631"></a>

## UE::DatasmithImporter::IUriResolver::~IUriResolver

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/IUriResolver.h, строка 17 · prototype

```
UE::DatasmithImporter::IUriResolver::~IUriResolver()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-196632"></a>

## UE::DatasmithImporter::IUriResolver::GetOrCreateExternalSource

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/IUriResolver.h, строка 23 · prototype

```
TSharedPtr<FExternalSource> UE::DatasmithImporter::IUriResolver::GetOrCreateExternalSource(const FSourceUri & Uri) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196633"></a>

## UE::DatasmithImporter::IUriResolver::CanResolveUri

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/IUriResolver.h, строка 28 · prototype

```
bool UE::DatasmithImporter::IUriResolver::CanResolveUri(const FSourceUri & Uri) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196634"></a>

## UE::DatasmithImporter::IUriResolver::GetScheme

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/IUriResolver.h, строка 33 · prototype

```
FName UE::DatasmithImporter::IUriResolver::GetScheme() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196635"></a>

## UE::DatasmithImporter::IUriResolver::BrowseExternalSource

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/IUriResolver.h, строка 39 · prototype

```
TSharedPtr<FExternalSource> UE::DatasmithImporter::IUriResolver::BrowseExternalSource(const FSourceUri & DefaultUri) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196636"></a>

## UE::DatasmithImporter::FSourceUri::FSourceUri

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/SourceUri.h, строка 22 · prototype

```
UE::DatasmithImporter::FSourceUri::FSourceUri()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-196637"></a>

## UE::DatasmithImporter::FSourceUri::FSourceUri

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/SourceUri.h, строка 24 · function

```
UE::DatasmithImporter::FSourceUri::FSourceUri(const FString & InUri)
```

AST · строки 24–26

```
25 Инициализирует — : Uri(InUri)
26 Пустое тело функции.
```

<a id="sym-196638"></a>

## UE::DatasmithImporter::FSourceUri::FSourceUri

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/SourceUri.h, строка 28 · function

```
UE::DatasmithImporter::FSourceUri::FSourceUri(const FString & InScheme,const FString & InPath)
```

AST · строки 28–30

```
29 Инициализирует — : Uri(InScheme + GetSchemeDelimiter() + InPath)
30 Пустое тело функции.
```

<a id="sym-196639"></a>

## UE::DatasmithImporter::FSourceUri::FSourceUri

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/SourceUri.h, строка 33 · function

```
UE::DatasmithImporter::FSourceUri::FSourceUri(const FString & InScheme,const FString & InPath,const TContainer & QueryContainer)
```

AST · строки 33–35

```
34 Инициализирует — : Uri(InScheme + GetSchemeDelimiter() + InPath + BuildQueryString(QueryContainer))
35 Пустое тело функции.
```

<a id="sym-196640"></a>

## UE::DatasmithImporter::FSourceUri::FromFilePath

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/SourceUri.h, строка 40 · prototype

```
FSourceUri UE::DatasmithImporter::FSourceUri::FromFilePath(const FString & FilePath)
```

[Разбор связанной реализации](symbols-0197.md#sym-196571)

Комментарий исходника

```
Generate a FSourceUri from the given filepath.
```

<a id="sym-196641"></a>

## UE::DatasmithImporter::FSourceUri::GetFileScheme

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/SourceUri.h, строка 45 · prototype

```
const FString & UE::DatasmithImporter::FSourceUri::GetFileScheme()
```

[Разбор связанной реализации](symbols-0197.md#sym-196570)

Комментарий исходника

```
Return the scheme used for file URIs : "file"
```

<a id="sym-196642"></a>

## UE::DatasmithImporter::FSourceUri::FromAssetData

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/SourceUri.h, строка 50 · prototype

```
FSourceUri UE::DatasmithImporter::FSourceUri::FromAssetData(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0197.md#sym-196572)

Комментарий исходника

```
Try to get the FSourceUri registered in the AssetData. If no SourceUri is registered, an invalid FSourceUri is returned.
```

<a id="sym-196643"></a>

## UE::DatasmithImporter::FSourceUri::GetAssetDataTag

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/SourceUri.h, строка 55 · prototype

```
FName UE::DatasmithImporter::FSourceUri::GetAssetDataTag()
```

[Разбор связанной реализации](symbols-0197.md#sym-196573)

Комментарий исходника

```
Returns the Tag that should be used for registering the SourceUri of an asset in its corresponding FAssetData.
```

<a id="sym-196644"></a>

## UE::DatasmithImporter::FSourceUri::IsValid

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/SourceUri.h, строка 60 · prototype

```
bool UE::DatasmithImporter::FSourceUri::IsValid() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196563)

Комментарий исходника

```
Return if the FSourceUri is a properly structure valid uri.
```

<a id="sym-196645"></a>

## UE::DatasmithImporter::FSourceUri::GetScheme

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/SourceUri.h, строка 62 · prototype

```
FStringView UE::DatasmithImporter::FSourceUri::GetScheme() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196564)

<a id="sym-196646"></a>

## UE::DatasmithImporter::FSourceUri::HasScheme

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/SourceUri.h, строка 69 · prototype

```
bool UE::DatasmithImporter::FSourceUri::HasScheme(const FString & InScheme) const
```

[Разбор связанной реализации](symbols-0197.md#sym-196566)

Комментарий исходника

```
Check if the FSourceUri has the provided scheme.
@param InScheme	The scheme to look for.
@return	True if the Uri has the provided scheme.
```

<a id="sym-196647"></a>

## UE::DatasmithImporter::FSourceUri::GetPath

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/SourceUri.h, строка 75 · prototype

```
FStringView UE::DatasmithImporter::FSourceUri::GetPath() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196567)

Комментарий исходника

```
Return the path of the FSourceUri
@return	The path, for now no distinction is made between the authority and the path.
```

<a id="sym-196648"></a>

## UE::DatasmithImporter::FSourceUri::GetQuery

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/SourceUri.h, строка 77 · prototype

```
FStringView UE::DatasmithImporter::FSourceUri::GetQuery() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196568)

<a id="sym-196649"></a>

## UE::DatasmithImporter::FSourceUri::GetQueryMap

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/SourceUri.h, строка 79 · prototype

```
TMap<FString,FString> UE::DatasmithImporter::FSourceUri::GetQueryMap() const
```

[Разбор связанной реализации](symbols-0197.md#sym-196569)

<a id="sym-196650"></a>

## UE::DatasmithImporter::FSourceUri::ToString

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/SourceUri.h, строка 84 · function

```
const FString & UE::DatasmithImporter::FSourceUri::ToString() const
```

Границы Ctags · строки 84–84

```
84 Возвращает Uri
```

<a id="sym-196651"></a>

## UE::DatasmithImporter::FSourceUri::operator ==

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/SourceUri.h, строка 86 · function

```
bool UE::DatasmithImporter::FSourceUri::operator ==(const FSourceUri & Other) const
```

Результат определяет оператор == для левого операнда Uri и правого операнда Other.Uri.

AST · строки 86–89

```
88 Возвращает Uri == Other.Uri
```

<a id="sym-196652"></a>

## UE::DatasmithImporter::FSourceUri::operator !=

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/SourceUri.h, строка 91 · function

```
bool UE::DatasmithImporter::FSourceUri::operator !=(const FSourceUri & Other) const
```

AST · строки 91–94

```
93 Возвращает !(*this == Other)
```

<a id="sym-196653"></a>

## UE::DatasmithImporter::FSourceUri::BuildQueryString

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/SourceUri.h, строка 99 · function

```
FString UE::DatasmithImporter::FSourceUri::BuildQueryString(const TContainer & QueryContainer)
```

AST · строки 99–126

```
101 Операция — static_assert(std::is_same<typename TContainer::ElementType, TPair<FString, FString>>::value, "Query container must consist of a collection of TPair<FString, FString>.");
103 Если (QueryContainer.Num() > 0)
105   Объявляет — TCHAR QueryDelimiter(GetQueryStartCharacter());
106   Объявляет — FString QueryString = FString::ConstructFromPtrSize(&QueryDelimiter, 1);
107   Цикл — for (typename TContainer::TConstIterator It = QueryContainer.CreateConstIterator(); It;)
109     Объявляет — const TPair<FString, FString>& CurrentPair = *It;
111     Если (++It)
114       Обновляет QueryString операцией += с FString::Printf(TEXT("%s%c%s%c"), *CurrentPair.Key, GetQueryPairCharacter(), *CurrentPair.Value, GetQueryAppendPairCharacter())
116     Иначе
118       Обновляет QueryString операцией += с FString::Printf(TEXT("%s%c%s"), *CurrentPair.Key, GetQueryPairCharacter(), *CurrentPair.Value)
122   Возвращает QueryString
125 Возвращает FString()
```

<a id="sym-196654"></a>

## UE::DatasmithImporter::FSourceUri::GetSchemeDelimiter

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/SourceUri.h, строка 128 · prototype

```
const FString & UE::DatasmithImporter::FSourceUri::GetSchemeDelimiter()
```

[Разбор связанной реализации](symbols-0197.md#sym-196565)

<a id="sym-196655"></a>

## UE::DatasmithImporter::FSourceUri::GetQueryStartCharacter

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/SourceUri.h, строка 133 · function

```
TCHAR UE::DatasmithImporter::FSourceUri::GetQueryStartCharacter()
```

AST · строки 133–133

```
133 Возвращает '?'
```

<a id="sym-196656"></a>

## UE::DatasmithImporter::FSourceUri::GetQueryPairCharacter

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/SourceUri.h, строка 134 · function

```
TCHAR UE::DatasmithImporter::FSourceUri::GetQueryPairCharacter()
```

AST · строки 134–134

```
134 Возвращает '='
```

<a id="sym-196657"></a>

## UE::DatasmithImporter::FSourceUri::GetQueryAppendPairCharacter

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/SourceUri.h, строка 135 · function

```
TCHAR UE::DatasmithImporter::FSourceUri::GetQueryAppendPairCharacter()
```

AST · строки 135–135

```
135 Возвращает '&'
```

<a id="sym-196658"></a>

## UE::DatasmithImporter::GetTypeHash

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/Public/SourceUri.h, строка 140 · function

```
uint32 UE::DatasmithImporter::GetTypeHash(const FSourceUri & SourceUri)
```

AST · строки 140–143

```
142 Возвращает GetTypeHash(SourceUri.ToString())
```

<a id="sym-196659"></a>

## FGLTFEditorStyle::FGLTFEditorStyle

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Actions/GLTFEditorStyle.h, строка 18 · function

```
FGLTFEditorStyle::FGLTFEditorStyle()
```

AST · строки 18–27

```
19 Инициализирует — : FSlateStyleSet("GLTFEditorStyle")
21 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(GLTFEXPORTER_MODULE_NAME);
22 Вызывает FSlateStyleSet::SetContentRoot(Plugin->GetBaseDir() / TEXT("Resources"))
24 Вызывает Set("Icon16", new FSlateImageBrush(FSlateStyleSet::RootToContentDir(TEXT("Icon16.png")), FVector2D(16.0f, 16.0f)))
26 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-196660"></a>

## FGLTFEditorStyle::~FGLTFEditorStyle

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Actions/GLTFEditorStyle.h, строка 29 · function

```
FGLTFEditorStyle::~FGLTFEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-196661"></a>

## FGLTFEditorStyle::Get

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Actions/GLTFEditorStyle.h, строка 34 · function

```
FGLTFEditorStyle & FGLTFEditorStyle::Get()
```

Границы Ctags · строки 34–38

```
36 Объявляет — static FGLTFEditorStyle Singleton;
37 Возвращает Singleton
```

<a id="sym-196662"></a>

## FGLTFProxyAssetActions::AddMenuEntry

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Actions/GLTFProxyAssetActions.cpp, строка 22 · function

```
void FGLTFProxyAssetActions::AddMenuEntry()
```

AST · строки 22–44

```
24 Объявляет — UToolMenus* ToolMenus = UToolMenus::TryGet();
25 Если (ToolMenus == nullptr)
27   Завершает вызов без значения
31 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
32 Объявляет — TSharedPtr<FPathPermissionList> AssetClassPermissionList = AssetTools.GetAssetClassPathPermissionList(EAssetClassAction::CreateAsset);
33 Если (AssetClassPermissionList && AssetClassPermissionList->HasFiltering())
35   Если (!AssetClassPermissionList->PassesFilter(UGLTFMaterialExportOptions::StaticClass()->GetPathName()))
37     Завершает вызов без значения
41 Объявляет — UToolMenu* Menu = ToolMenus->ExtendMenu(MenuName);
42 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection(SectionName);
43 Вызывает Section.AddDynamicEntry(EntryName, FNewToolMenuSectionDelegate::CreateStatic(&FGLTFProxyAssetActions::OnConstructMenu))
```

<a id="sym-196663"></a>

## FGLTFProxyAssetActions::RemoveMenuEntry

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Actions/GLTFProxyAssetActions.cpp, строка 46 · function

```
void FGLTFProxyAssetActions::RemoveMenuEntry()
```

AST · строки 46–55

```
48 Объявляет — UToolMenus* ToolMenus = UToolMenus::TryGet();
49 Если (ToolMenus == nullptr)
51   Завершает вызов без значения
54 Вызывает ToolMenus->RemoveEntry(MenuName, SectionName, EntryName)
```

<a id="sym-196664"></a>

## FGLTFProxyAssetActions::OnConstructMenu

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Actions/GLTFProxyAssetActions.cpp, строка 57 · function

```
void FGLTFProxyAssetActions::OnConstructMenu(FToolMenuSection & MenuSection)
```

AST · строки 57–64

```
59 Объявляет — const TAttribute<FText> Label = LOCTEXT("MenuEntry_CreateProxy", "Create glTF Proxy Material");
60 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("MenuEntry_CreateProxyTooltip", "Creates a proxy version of this material for glTF export.");
61 Объявляет — const FSlateIcon Icon = FSlateIcon(FGLTFEditorStyle::Get().GetStyleSetName(), TEXT("Icon16"));
62 Объявляет — const FToolMenuExecuteAction Action = FToolMenuExecuteAction::CreateStatic(&FGLTFProxyAssetActions::OnExecuteAction);
63 Вызывает MenuSection.AddMenuEntry("MenuEntry_CreateProxy", Label, ToolTip, Icon, Action)
```

<a id="sym-196665"></a>

## FGLTFProxyAssetActions::OnExecuteAction

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Actions/GLTFProxyAssetActions.cpp, строка 66 · function

```
void FGLTFProxyAssetActions::OnExecuteAction(const FToolMenuContext & MenuContext)
```

AST · строки 66–88

```
68 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext);
69 Если (Context == nullptr)
71   Завершает вызов без значения
74 Объявляет — UGLTFProxyOptions* Options = NewObject<UGLTFProxyOptions>();
75 Если (!SGLTFProxyOptionsWindow::ShowDialog(Options))
77   Завершает вызов без значения
80 Объявляет — FGLTFMaterialProxyFactory ProxyFactory(Options);
81 Перебор — for (UMaterialInterface* Material : Context->LoadSelectedObjects<UMaterialInterface>())
83   Записывает в ProxyFactory.RootPath значение FPaths::GetPath(Material->GetPathName()) / TEXT("GLTF")
84   Вызывает ProxyFactory.Create(Material)
87 Вызывает ProxyFactory.OpenLog()
```

<a id="sym-196666"></a>

## FGLTFProxyAssetActions::AddMenuEntry

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Actions/GLTFProxyAssetActions.h, строка 20 · prototype

```
void FGLTFProxyAssetActions::AddMenuEntry()
```

[Разбор связанной реализации](symbols-0197.md#sym-196662)

<a id="sym-196667"></a>

## FGLTFProxyAssetActions::RemoveMenuEntry

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Actions/GLTFProxyAssetActions.h, строка 21 · prototype

```
void FGLTFProxyAssetActions::RemoveMenuEntry()
```

[Разбор связанной реализации](symbols-0197.md#sym-196663)

<a id="sym-196668"></a>

## FGLTFProxyAssetActions::OnConstructMenu

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Actions/GLTFProxyAssetActions.h, строка 25 · prototype

```
void FGLTFProxyAssetActions::OnConstructMenu(FToolMenuSection & MenuSection)
```

[Разбор связанной реализации](symbols-0197.md#sym-196664)

<a id="sym-196669"></a>

## FGLTFProxyAssetActions::OnExecuteAction

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Actions/GLTFProxyAssetActions.h, строка 26 · prototype

```
void FGLTFProxyAssetActions::OnExecuteAction(const FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0197.md#sym-196665)

<a id="sym-196670"></a>

## FGLTFAnalyticsBuilder::FGLTFAnalyticsBuilder

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFAnalyticsBuilder.cpp, строка 12 · function

```
FGLTFAnalyticsBuilder::FGLTFAnalyticsBuilder(const FString & FileName,const UGLTFExportOptions * ExportOptions)
```

AST · строки 12–15

```
13 Инициализирует — : FGLTFBufferBuilder(FileName, ExportOptions)
14 Пустое тело функции.
```

<a id="sym-196671"></a>

## FGLTFAnalyticsBuilder::GenerateAnalytics

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFAnalyticsBuilder.cpp, строка 17 · function

```
TArray<FAnalyticsEventAttribute> FGLTFAnalyticsBuilder::GenerateAnalytics() const
```

AST · строки 17–96

```
19 Объявляет — int32 NumberOfActors = ActorsRecorded.Num();
20 Объявляет — int32 NumberOfStaticMeshes = StaticMeshesRecorded.Num();
21 Объявляет — int32 NumberOfSkeletalMeshes = SkeletalMeshesRecorded.Num();
22 Объявляет — int32 NumberOfSplineStaticMeshes = SplineStaticMeshesRecorded.Num();
23 Объявляет — int32 NumberOfLandscapes = LandscapeComponentsRecorded.Num();
24 Объявляет — int32 NumberOfLevelSequences = LevelSequencesRecorded.Num();
25 Объявляет — int32 NumberOfAnimSequences = AnimSequencesRecorded.Num();
26 Объявляет — int32 NumberOfMaterials = MaterialsRecorded.Num();
27 Объявляет — int32 NumberOfTextures = TexturesRecorded.Num();
28 Объявляет — int32 NumberOfCameras = CamerasRecorded.Num();
29 Объявляет — int32 NumberOfLights = LightsRecorded.Num();
31 Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
32 Объявляет — auto Add = [&EventAttributes](const FString& Name, int32 Value) { EventAttributes.Emplace(Name, LexToString(Value)); };
37 Вызывает Add(TEXT("NumberOfActors"), NumberOfActors)
38 Вызывает Add(TEXT("NumberOfStaticMeshes"), NumberOfStaticMeshes)
39 Вызывает Add(TEXT("NumberOfSkeletalMeshes"), NumberOfSkeletalMeshes)
40 Вызывает Add(TEXT("NumberOfSplineStaticMeshes"), NumberOfSplineStaticMeshes)
41 Вызывает Add(TEXT("NumberOfLandscapes"), NumberOfLandscapes)
42 Вызывает Add(TEXT("NumberOfLevelSequences"), NumberOfLevelSequences)
43 Вызывает Add(TEXT("NumberOfAnimSequences"), NumberOfAnimSequences)
44 Вызывает Add(TEXT("NumberOfMaterials"), NumberOfMaterials)
45 Вызывает Add(TEXT("NumberOfTextures"), NumberOfTextures)
46 Вызывает Add(TEXT("NumberOfCameras"), NumberOfCameras)
47 Вызывает Add(TEXT("NumberOfLights"), NumberOfLights)
49 Объявляет — uint64 NumberOfVertices = 0;
52 Перебор — for (const UStaticMesh* StaticMesh : StaticMeshesRecorded)
54   Объявляет — const FStaticMeshLODResources& RenderData = FGLTFMeshUtilities::GetRenderData(StaticMesh, 0);
55   Обновляет NumberOfVertices операцией += с RenderData.GetNumVertices()
59 Перебор — for (const USkeletalMesh* SkeletalMesh : SkeletalMeshesRecorded)
61   Объявляет — const FSkeletalMeshLODRenderData& RenderData = FGLTFMeshUtilities::GetRenderData(SkeletalMesh, 0);
62   Обновляет NumberOfVertices операцией += с RenderData.GetNumVertices()
65 Вызывает EventAttributes.Emplace(TEXT("NumberOfVertices"), LexToString(NumberOfVertices))
69 Объявляет — TMap<EMaterialShadingModel, int32> NumberOfShadingModels;
70 Перебор — for (const UMaterialInterface* MaterialInterface : MaterialsRecorded)
72   Объявляет — FString WarningMessage;
73   Объявляет — EMaterialShadingModel ShadingModel = FGLTFMaterialUtilities::GetShadingModel(MaterialInterface, WarningMessage);
75   Объявляет — int32& NumberOfShadingModel = NumberOfShadingModels.FindOrAdd(ShadingModel);
76   Операция — NumberOfShadingModel++
78 Объявляет — TMap<FString, int32> NumberOfShadingModelsMap;
79 Перебор — for (const TPair<EMaterialShadingModel, int32> NumberOfShadingModel : NumberOfShadingModels)
81   Объявляет — FString ShadingModelString = GetShadingModelString(NumberOfShadingModel.Key);
82   Вызывает NumberOfShadingModelsMap.Add(ShadingModelString, NumberOfShadingModel.Value)
84 Вызывает EventAttributes.Emplace(TEXT("NumberOfShadingModels"), NumberOfShadingModelsMap)
86 Объявляет — TArray<FString> ExporterSupportedShadingModels;
87 Объявляет — constexpr int32 NumMaterials = static_cast<int32>(EGLTFJsonShadingModel::NumShadingModels);
88 Цикл — for (size_t MaterialIndex = 1; MaterialIndex < NumMaterials; MaterialIndex++)//skipping None
90   Вызывает ExporterSupportedShadingModels.Add(FGLTFCoreUtilities::GetShadingModelString(EGLTFJsonShadingModel(MaterialIndex)))
92 Вызывает EventAttributes.Emplace(TEXT("ExporterSupportedShadingModels"), ExporterSupportedShadingModels)
95 Возвращает EventAttributes
```

<a id="sym-196672"></a>

## FGLTFAnalyticsBuilder::GenerateAnalytics::__anon3388c5b00102

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFAnalyticsBuilder.cpp, строка 33 · function

```
FGLTFAnalyticsBuilder::GenerateAnalytics::__anon3388c5b00102(const FString& Name, int32 Value)
```

Лямбда AST · строки 33–35

```
32 Захват лямбды — [&EventAttributes]
34 Вызывает EventAttributes.Emplace(Name, LexToString(Value))
```

<a id="sym-196673"></a>

## FGLTFAnalyticsBuilder::RecordActor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFAnalyticsBuilder.cpp, строка 98 · function

```
void FGLTFAnalyticsBuilder::RecordActor(const AActor * Object)
```

Передаёт управление ActorsRecorded.Add с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает ActorsRecorded.Add(Object)
```

<a id="sym-196674"></a>

## FGLTFAnalyticsBuilder::RecordStaticMesh

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFAnalyticsBuilder.cpp, строка 103 · function

```
void FGLTFAnalyticsBuilder::RecordStaticMesh(const UStaticMesh * Object)
```

Передаёт управление StaticMeshesRecorded.Add с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает StaticMeshesRecorded.Add(Object)
```

<a id="sym-196675"></a>

## FGLTFAnalyticsBuilder::RecordSkeletalMesh

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFAnalyticsBuilder.cpp, строка 108 · function

```
void FGLTFAnalyticsBuilder::RecordSkeletalMesh(const USkeletalMesh * Object)
```

Передаёт управление SkeletalMeshesRecorded.Add с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает SkeletalMeshesRecorded.Add(Object)
```

<a id="sym-196676"></a>

## FGLTFAnalyticsBuilder::RecordSplineStaticMesh

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFAnalyticsBuilder.cpp, строка 113 · function

```
void FGLTFAnalyticsBuilder::RecordSplineStaticMesh(const UStaticMesh * Object)
```

Передаёт управление SplineStaticMeshesRecorded.Add с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает SplineStaticMeshesRecorded.Add(Object)
```

<a id="sym-196677"></a>

## FGLTFAnalyticsBuilder::RecordLandscapeComponent

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFAnalyticsBuilder.cpp, строка 117 · function

```
void FGLTFAnalyticsBuilder::RecordLandscapeComponent(const ULandscapeComponent * Object)
```

Передаёт управление LandscapeComponentsRecorded.Add с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает LandscapeComponentsRecorded.Add(Object)
```

<a id="sym-196678"></a>

## FGLTFAnalyticsBuilder::RecordLevelSequence

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFAnalyticsBuilder.cpp, строка 122 · function

```
void FGLTFAnalyticsBuilder::RecordLevelSequence(const ULevelSequence * Object)
```

Передаёт управление LevelSequencesRecorded.Add с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает LevelSequencesRecorded.Add(Object)
```

<a id="sym-196679"></a>

## FGLTFAnalyticsBuilder::RecordAnimSequence

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFAnalyticsBuilder.cpp, строка 127 · function

```
void FGLTFAnalyticsBuilder::RecordAnimSequence(const UAnimSequence * Object)
```

Передаёт управление AnimSequencesRecorded.Add с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает AnimSequencesRecorded.Add(Object)
```

<a id="sym-196680"></a>

## FGLTFAnalyticsBuilder::RecordMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFAnalyticsBuilder.cpp, строка 132 · function

```
void FGLTFAnalyticsBuilder::RecordMaterial(const UMaterialInterface * Object)
```

Передаёт управление MaterialsRecorded.Add с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает MaterialsRecorded.Add(Object)
```

<a id="sym-196681"></a>

## FGLTFAnalyticsBuilder::RecordTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFAnalyticsBuilder.cpp, строка 137 · function

```
void FGLTFAnalyticsBuilder::RecordTexture(const UTexture * Object)
```

Передаёт управление TexturesRecorded.Add с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает TexturesRecorded.Add(Object)
```

<a id="sym-196682"></a>

## FGLTFAnalyticsBuilder::RecordCamera

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFAnalyticsBuilder.cpp, строка 142 · function

```
void FGLTFAnalyticsBuilder::RecordCamera(const UCameraComponent * Object)
```

Передаёт управление CamerasRecorded.Add с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает CamerasRecorded.Add(Object)
```

<a id="sym-196683"></a>

## FGLTFAnalyticsBuilder::RecordLight

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFAnalyticsBuilder.cpp, строка 147 · function

```
void FGLTFAnalyticsBuilder::RecordLight(const ULightComponent * Object)
```

Передаёт управление LightsRecorded.Add с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает LightsRecorded.Add(Object)
```

<a id="sym-196684"></a>

## FGLTFBufferBuilder::FGLTFBufferBuilder

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFBufferBuilder.cpp, строка 8 · function

```
FGLTFBufferBuilder::FGLTFBufferBuilder(const FString & FileName,const UGLTFExportOptions * ExportOptions)
```

AST · строки 8–11

```
9 Инициализирует — : FGLTFJsonBuilder(FileName, ExportOptions)
10 Пустое тело функции.
```

<a id="sym-196685"></a>

## FGLTFBufferBuilder::~FGLTFBufferBuilder

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFBufferBuilder.cpp, строка 13 · function

```
FGLTFBufferBuilder::~FGLTFBufferBuilder()
```

AST · строки 13–19

```
15 Если (BufferArchive != nullptr)
17   Вызывает BufferArchive->Close()
```

<a id="sym-196686"></a>

## FGLTFBufferBuilder::InitializeBuffer

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFBufferBuilder.cpp, строка 21 · function

```
void FGLTFBufferBuilder::InitializeBuffer()
```

AST · строки 21–36

```
23 Если (BufferArchive != nullptr)
25   Завершает вызов без значения
28 Записывает в JsonBuffer значение AddBuffer()
29 Записывает в BufferArchive значение MakeShared<FGLTFMemoryArchive>()
31 Если (!bIsGLB)
33   Объявляет — const FString URI = FPaths::ChangeExtension(FileName, TEXT(".bin"));
34   Записывает в JsonBuffer->URI значение AddExternalFile(URI, BufferArchive)
```

<a id="sym-196687"></a>

## FGLTFBufferBuilder::GetBufferData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFBufferBuilder.cpp, строка 38 · function

```
const FGLTFMemoryArchive * FGLTFBufferBuilder::GetBufferData() const
```

Возвращает результат BufferArchive.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает BufferArchive.Get()
```

<a id="sym-196688"></a>

## FGLTFBufferBuilder::AddBufferView

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFBufferBuilder.cpp, строка 43 · function

```
FGLTFJsonBufferView * FGLTFBufferBuilder::AddBufferView(const void * RawData,uint64 ByteLength,EGLTFJsonBufferTarget BufferTarget,uint8 DataAlignment)
```

AST · строки 43–67

```
45 Вызывает InitializeBuffer()
47 Объявляет — uint64 ByteOffset = BufferArchive->Num();
50 Объявляет — const int64 Padding = (DataAlignment - (ByteOffset % DataAlignment)) % DataAlignment;
51 Если (Padding > 0)
53   Обновляет ByteOffset операцией += с Padding
54   Вызывает BufferArchive->Seek(ByteOffset)
57 Вызывает BufferArchive->Serialize(const_cast<void*>(RawData), ByteLength)
58 Записывает в JsonBuffer->ByteLength значение BufferArchive->Tell()
60 Объявляет — FGLTFJsonBufferView* JsonBufferView = FGLTFJsonBuilder::AddBufferView();
61 Записывает в JsonBufferView->Buffer значение JsonBuffer
62 Записывает в JsonBufferView->ByteOffset значение ByteOffset
63 Записывает в JsonBufferView->ByteLength значение ByteLength
64 Записывает в JsonBufferView->Target значение BufferTarget
66 Возвращает JsonBufferView
```

<a id="sym-196689"></a>

## FGLTFBuilder::FGLTFBuilder

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFBuilder.cpp, строка 8 · function

```
FGLTFBuilder::FGLTFBuilder(const FString & FileName,const UGLTFExportOptions * ExportOptions)
```

AST · строки 8–14

```
9 Инициализирует — : FileName(FPaths::GetCleanFilename(FileName)) , bIsGLB(this->FileName.EndsWith(TEXT(".glb"), ESearchCase::IgnoreCase)) , ExportOptions(SanitizeExportOptions(ExportOptions)) , ExportOptionsGuard(this->ExportOptions)
13 Пустое тело функции.
```

<a id="sym-196690"></a>

## FGLTFBuilder::ResolveProxy

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFBuilder.cpp, строка 16 · function

```
const UMaterialInterface * FGLTFBuilder::ResolveProxy(const UMaterialInterface * Material) const
```

AST · строки 16–19

```
18 Возвращает ExportOptions->bExportProxyMaterials ? UGLTFMaterialExportOptions::ResolveProxy(Material) : Material
```

<a id="sym-196691"></a>

## FGLTFBuilder::ResolveProxies

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFBuilder.cpp, строка 21 · function

```
void FGLTFBuilder::ResolveProxies(TArray<const UMaterialInterface * > & Materials) const
```

AST · строки 21–30

```
23 Если (ExportOptions->bExportProxyMaterials)
25   Перебор — for (const UMaterialInterface*& Material : Materials)
27     Записывает в Material значение UGLTFMaterialExportOptions::ResolveProxy(Material)
```

<a id="sym-196692"></a>

## FGLTFBuilder::GetBakeSizeForMaterialProperty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFBuilder.cpp, строка 32 · function

```
FGLTFMaterialBakeSize FGLTFBuilder::GetBakeSizeForMaterialProperty(const UMaterialInterface * Material,EGLTFMaterialPropertyGroup PropertyGroup) const
```

AST · строки 32–45

```
34 Объявляет — FGLTFMaterialBakeSize DefaultValue = ExportOptions->DefaultMaterialBakeSize;
35 Если (const FGLTFOverrideMaterialBakeSettings* BakeSettings = ExportOptions->DefaultInputBakeSettings.Find(PropertyGroup))
37   Если (BakeSettings->bOverrideSize)
39     Записывает в DefaultValue значение BakeSettings->Size
44 Возвращает UGLTFMaterialExportOptions::GetBakeSizeForPropertyGroup(Material, PropertyGroup, DefaultValue)
```

<a id="sym-196693"></a>

## FGLTFBuilder::GetBakeFilterForMaterialProperty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFBuilder.cpp, строка 47 · function

```
TextureFilter FGLTFBuilder::GetBakeFilterForMaterialProperty(const UMaterialInterface * Material,EGLTFMaterialPropertyGroup PropertyGroup) const
```

AST · строки 47–60

```
49 Объявляет — TextureFilter DefaultValue = ExportOptions->DefaultMaterialBakeFilter;
50 Если (const FGLTFOverrideMaterialBakeSettings* BakeSettings = ExportOptions->DefaultInputBakeSettings.Find(PropertyGroup))
52   Если (BakeSettings->bOverrideFilter)
54     Записывает в DefaultValue значение BakeSettings->Filter
59 Возвращает UGLTFMaterialExportOptions::GetBakeFilterForPropertyGroup(Material, PropertyGroup, DefaultValue)
```

<a id="sym-196694"></a>

## FGLTFBuilder::GetBakeTilingForMaterialProperty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFBuilder.cpp, строка 62 · function

```
TextureAddress FGLTFBuilder::GetBakeTilingForMaterialProperty(const UMaterialInterface * Material,EGLTFMaterialPropertyGroup PropertyGroup) const
```

AST · строки 62–75

```
64 Объявляет — TextureAddress DefaultValue = ExportOptions->DefaultMaterialBakeTiling;
65 Если (const FGLTFOverrideMaterialBakeSettings* BakeSettings = ExportOptions->DefaultInputBakeSettings.Find(PropertyGroup))
67   Если (BakeSettings->bOverrideTiling)
69     Записывает в DefaultValue значение BakeSettings->Tiling
74 Возвращает UGLTFMaterialExportOptions::GetBakeTilingForPropertyGroup(Material, PropertyGroup, DefaultValue)
```

<a id="sym-196695"></a>

## FGLTFBuilder::SanitizeLOD

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFBuilder.cpp, строка 77 · function

```
int32 FGLTFBuilder::SanitizeLOD(const UStaticMesh * StaticMesh,const UStaticMeshComponent * StaticMeshComponent,int32 LODIndex) const
```

AST · строки 77–82

```
79 Возвращает LODIndex > 0 ? FMath::Min(LODIndex, FGLTFMeshUtilities::GetMaximumLOD(StaticMesh)) : FGLTFMeshUtilities::GetLOD(StaticMesh, StaticMeshComponent, ExportOptions->DefaultLevelOfDetail)
```

<a id="sym-196696"></a>

## FGLTFBuilder::SanitizeLOD

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFBuilder.cpp, строка 84 · function

```
int32 FGLTFBuilder::SanitizeLOD(const USkeletalMesh * SkeletalMesh,const USkeletalMeshComponent * SkeletalMeshComponent,int32 LODIndex) const
```

AST · строки 84–89

```
86 Возвращает LODIndex > 0 ? FMath::Min(LODIndex, FGLTFMeshUtilities::GetMaximumLOD(SkeletalMesh)) : FGLTFMeshUtilities::GetLOD(SkeletalMesh, SkeletalMeshComponent, ExportOptions->DefaultLevelOfDetail)
```

<a id="sym-196697"></a>

## FGLTFBuilder::SanitizeLOD

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFBuilder.cpp, строка 91 · function

```
int32 FGLTFBuilder::SanitizeLOD(const UStaticMesh * StaticMesh,const USplineMeshComponent * SplineMeshComponent,int32 LODIndex) const
```

AST · строки 91–96

```
93 Возвращает LODIndex > 0 ? FMath::Min(LODIndex, FGLTFMeshUtilities::GetMaximumLOD(StaticMesh)) : FGLTFMeshUtilities::GetLOD(StaticMesh, SplineMeshComponent, ExportOptions->DefaultLevelOfDetail)
```

<a id="sym-196698"></a>

## FGLTFBuilder::SanitizeExportOptions

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFBuilder.cpp, строка 98 · function

```
const UGLTFExportOptions * FGLTFBuilder::SanitizeExportOptions(const UGLTFExportOptions * Options)
```

AST · строки 98–120

```
100 Если (Options == nullptr)
102   Объявляет — UGLTFExportOptions* NewOptions = NewObject<UGLTFExportOptions>();
103   Вызывает NewOptions->ResetToDefault()
104   Записывает в Options значение NewOptions
107 Если (!FApp::CanEverRender())
109   Если (Options->BakeMaterialInputs != EGLTFMaterialBakeMode::Disabled || Options->TextureImageFormat != EGLTFTextureImageFormat::None)
112     Объявляет — UGLTFExportOptions* OverridenOptions = DuplicateObject(Options, nullptr);
113     Записывает в OverridenOptions->BakeMaterialInputs значение EGLTFMaterialBakeMode::Disabled
114     Записывает в OverridenOptions->TextureImageFormat значение EGLTFTextureImageFormat::None
115     Записывает в Options значение OverridenOptions
119 Возвращает Options
```

<a id="sym-196699"></a>

## FGLTFContainerBuilder::FGLTFContainerBuilder

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFContainerBuilder.cpp, строка 7 · function

```
FGLTFContainerBuilder::FGLTFContainerBuilder(const FString & FileName,const UGLTFExportOptions * ExportOptions,const TSet<AActor * > & SelectedActors)
```

AST · строки 7–10

```
8 Инициализирует — : FGLTFConvertBuilder(FileName, ExportOptions, SelectedActors)
9 Пустое тело функции.
```

<a id="sym-196700"></a>

## FGLTFContainerBuilder::WriteInternalArchive

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFContainerBuilder.cpp, строка 12 · function

```
bool FGLTFContainerBuilder::WriteInternalArchive(FArchive & Archive)
```

AST · строки 12–22

```
14 Вызывает ProcessSlowTasks()
16 Если (bIsGLB)
18   Возвращает WriteGlbArchive(Archive)
21 Возвращает WriteJsonArchive(Archive)
```

<a id="sym-196701"></a>

## FGLTFContainerBuilder::WriteAllFiles

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFContainerBuilder.cpp, строка 24 · function

```
bool FGLTFContainerBuilder::WriteAllFiles(const FString & DirPath,uint32 WriteFlags)
```

AST · строки 24–39

```
26 Объявляет — FGLTFMemoryArchive Archive;
27 Если (!WriteInternalArchive(Archive))
29   Возвращает false
32 Объявляет — const FString FilePath = FPaths::Combine(DirPath, FileName);
33 Если (!SaveToFile(FilePath, Archive, WriteFlags))
35   Возвращает false
38 Возвращает WriteExternalFiles(DirPath, WriteFlags)
```

<a id="sym-196702"></a>

## FGLTFContainerBuilder::WriteAllFiles

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFContainerBuilder.cpp, строка 41 · function

```
bool FGLTFContainerBuilder::WriteAllFiles(const FString & DirPath,TArray<FString> & OutFilePaths,uint32 WriteFlags)
```

AST · строки 41–50

```
43 Если (!WriteAllFiles(DirPath, WriteFlags))
45   Возвращает false
48 Вызывает GetAllFiles(OutFilePaths, DirPath)
49 Возвращает true
```

<a id="sym-196703"></a>

## FGLTFContainerBuilder::GetAllFiles

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFContainerBuilder.cpp, строка 52 · function

```
void FGLTFContainerBuilder::GetAllFiles(TArray<FString> & OutFilePaths,const FString & DirPath) const
```

AST · строки 52–56

```
54 Вызывает OutFilePaths.Add(FPaths::Combine(DirPath, FileName))
55 Вызывает GetExternalFiles(OutFilePaths, DirPath)
```

<a id="sym-196704"></a>

## FGLTFContainerBuilder::WriteGlbArchive

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFContainerBuilder.cpp, строка 58 · function

```
bool FGLTFContainerBuilder::WriteGlbArchive(FArchive & Archive)
```

AST · строки 58–68

```
60 Объявляет — FGLTFMemoryArchive JsonData;
61 Если (!WriteJsonArchive(JsonData))
63   Возвращает false
66 Объявляет — const TArray64<uint8>* BufferData = GetBufferData();
67 Возвращает WriteGlb(Archive, JsonData, BufferData)
```

<a id="sym-196705"></a>

## FGLTFContainerBuilder::WriteGlb

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFContainerBuilder.cpp, строка 70 · function

```
bool FGLTFContainerBuilder::WriteGlb(FArchive & Archive,const TArray64<uint8> & JsonData,const TArray64<uint8> * BinaryData)
```

AST · строки 70–99

```
72 Объявляет — constexpr uint32 JsonChunkType = 0x4E4F534A;
73 Объявляет — constexpr uint32 BinaryChunkType = 0x004E4942;
75 Объявляет — uint64 FileLength = 3 * sizeof(uint32) + // header 2 * sizeof(uint32) + JsonData.Num() + GetChunkPaddingLength(JsonData.Num());
79 Если (BinaryData != nullptr)
81   Обновляет FileLength операцией += с 2 * sizeof(uint32) + BinaryData->Num() + GetChunkPaddingLength(BinaryData->Num())
84 Если (FileLength > UINT32_MAX)
86   Вызывает LogError(FString::Printf(TEXT("Final file size (%lld) exceedes maximum supported size (%d) in glTF binary container format (.glb)"), FileLength, UINT32_MAX))
87   Возвращает false
90 Вызывает WriteHeader(Archive, static_cast<uint32>(FileLength))
91 Вызывает WriteChunk(Archive, JsonChunkType, JsonData, 0x20)
93 Если (BinaryData != nullptr)
95   Вызывает WriteChunk(Archive, BinaryChunkType, *BinaryData, 0x0)
98 Возвращает true
```

<a id="sym-196706"></a>

## FGLTFContainerBuilder::WriteHeader

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFContainerBuilder.cpp, строка 101 · function

```
void FGLTFContainerBuilder::WriteHeader(FArchive & Archive,uint32 FileLength)
```

AST · строки 101–109

```
103 Объявляет — constexpr uint32 FileSignature = 0x46546C67;
104 Объявляет — constexpr uint32 FileVersion = 2;
106 Вызывает WriteInt(Archive, FileSignature)
107 Вызывает WriteInt(Archive, FileVersion)
108 Вызывает WriteInt(Archive, FileLength)
```

<a id="sym-196707"></a>

## FGLTFContainerBuilder::WriteChunk

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFContainerBuilder.cpp, строка 111 · function

```
void FGLTFContainerBuilder::WriteChunk(FArchive & Archive,uint32 ChunkType,const TArray64<uint8> & ChunkData,uint8 PaddingValue)
```

AST · строки 111–120

```
113 Объявляет — const uint32 PaddingLength = GetChunkPaddingLength(ChunkData.Num());
114 Объявляет — const uint32 ChunkLength = static_cast<uint32>(ChunkData.Num() + PaddingLength);
116 Вызывает WriteInt(Archive, ChunkLength)
117 Вызывает WriteInt(Archive, ChunkType)
118 Вызывает WriteData(Archive, ChunkData)
119 Вызывает WriteFill(Archive, PaddingLength, PaddingValue)
```

<a id="sym-196708"></a>

## FGLTFContainerBuilder::WriteInt

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFContainerBuilder.cpp, строка 122 · function

```
void FGLTFContainerBuilder::WriteInt(FArchive & Archive,uint32 Value)
```

Передаёт управление Archive.SerializeInt с аргументами Value, MAX_uint32. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает Archive.SerializeInt(Value, MAX_uint32)
```

<a id="sym-196709"></a>

## FGLTFContainerBuilder::WriteData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFContainerBuilder.cpp, строка 127 · function

```
void FGLTFContainerBuilder::WriteData(FArchive & Archive,const TArray64<uint8> & Data)
```

AST · строки 127–130

```
129 Вызывает Archive.Serialize(const_cast<uint8*>(Data.GetData()), Data.Num())
```

<a id="sym-196710"></a>

## FGLTFContainerBuilder::WriteFill

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFContainerBuilder.cpp, строка 132 · function

```
void FGLTFContainerBuilder::WriteFill(FArchive & Archive,uint32 Size,uint8 Value)
```

AST · строки 132–139

```
134 Цикл с условием — while (Size != 0)
136   Операция — Size--
137   Вызывает Archive.Serialize(&Value, sizeof(Value))
```

<a id="sym-196711"></a>

## FGLTFContainerBuilder::GetChunkPaddingLength

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFContainerBuilder.cpp, строка 141 · function

```
uint32 FGLTFContainerBuilder::GetChunkPaddingLength(uint64 Size)
```

AST · строки 141–144

```
143 Возвращает (4 - static_cast<uint32>(Size & 3)) & 3
```

<a id="sym-196712"></a>

## FGLTFConvertBuilder::FGLTFConvertBuilder

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 13 · function

```
FGLTFConvertBuilder::FGLTFConvertBuilder(const FString & FileName,const UGLTFExportOptions * ExportOptions,const TSet<AActor * > & SelectedActors)
```

AST · строки 13–17

```
14 Инициализирует — : FGLTFAnalyticsBuilder(FileName, ExportOptions) , SelectedActors(SelectedActors)
16 Пустое тело функции.
```

<a id="sym-196713"></a>

## FGLTFConvertBuilder::IsSelectedActor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 19 · function

```
bool FGLTFConvertBuilder::IsSelectedActor(const AActor * Actor) const
```

AST · строки 19–22

```
21 Возвращает SelectedActors.Num() == 0 || SelectedActors.Contains(Actor)
```

<a id="sym-196714"></a>

## FGLTFConvertBuilder::IsRootActor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 24 · function

```
bool FGLTFConvertBuilder::IsRootActor(const AActor * Actor) const
```

AST · строки 24–28

```
26 Объявляет — const AActor* ParentActor = Actor->GetAttachParentActor();
27 Возвращает ParentActor == nullptr || !IsSelectedActor(ParentActor)
```

<a id="sym-196715"></a>

## FGLTFConvertBuilder::AddUniquePositionAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 30 · function

```
FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniquePositionAccessor(const FGLTFMeshSection * MeshSection,const FPositionVertexBuffer * VertexBuffer)
```

AST · строки 30–38

```
32 Если (VertexBuffer == nullptr)
34   Возвращает nullptr
37 Возвращает PositionBufferConverter->GetOrAdd(MeshSection, VertexBuffer)
```

<a id="sym-196716"></a>

## FGLTFConvertBuilder::AddUniquePositionDeltaAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 40 · function

```
FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniquePositionDeltaAccessor(const FGLTFMeshSection * MeshSection,const TMap<uint32,FVector3f> * TargetPositionDeltas)
```

AST · строки 40–48

```
42 Если (TargetPositionDeltas == nullptr)
44   Возвращает nullptr
47 Возвращает PositionDeltaBufferConverter->GetOrAdd(MeshSection, TargetPositionDeltas)
```

<a id="sym-196717"></a>

## FGLTFConvertBuilder::AddUniquePositionAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 50 · function

```
FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniquePositionAccessor(const FGLTFPositionArray & VertexBuffer)
```

Возвращает результат PositionBufferConverterRaw->GetOrAdd с аргументами VertexBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает PositionBufferConverterRaw->GetOrAdd(VertexBuffer)
```

<a id="sym-196718"></a>

## FGLTFConvertBuilder::AddUniqueColorAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 55 · function

```
FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniqueColorAccessor(const FGLTFMeshSection * MeshSection,const FColorVertexBuffer * VertexBuffer)
```

AST · строки 55–63

```
57 Если (VertexBuffer == nullptr)
59   Возвращает nullptr
62 Возвращает ColorBufferConverter->GetOrAdd(MeshSection, VertexBuffer)
```

<a id="sym-196719"></a>

## FGLTFConvertBuilder::AddUniqueColorAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 65 · function

```
FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniqueColorAccessor(const FGLTFColorArray & VertexColorBuffer)
```

Возвращает результат ColorBufferConverterRaw->GetOrAdd с аргументами VertexColorBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает ColorBufferConverterRaw->GetOrAdd(VertexColorBuffer)
```

<a id="sym-196720"></a>

## FGLTFConvertBuilder::AddUniqueNormalAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 70 · function

```
FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniqueNormalAccessor(const FGLTFMeshSection * MeshSection,const FStaticMeshVertexBuffer * VertexBuffer)
```

AST · строки 70–78

```
72 Если (VertexBuffer == nullptr)
74   Возвращает nullptr
77 Возвращает NormalBufferConverter->GetOrAdd(MeshSection, VertexBuffer)
```

<a id="sym-196721"></a>

## FGLTFConvertBuilder::AddUniqueNormalDeltaAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 80 · function

```
FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniqueNormalDeltaAccessor(const FGLTFMeshSection * MeshSection,const TMap<uint32,FVector3f> * TargetNormalDeltas,const bool & bHighPrecision)
```

AST · строки 80–88

```
82 Если (TargetNormalDeltas == nullptr)
84   Возвращает nullptr
87 Возвращает NormalDeltaBufferConverter->GetOrAdd(MeshSection, TargetNormalDeltas, bHighPrecision)
```

<a id="sym-196722"></a>

## FGLTFConvertBuilder::AddUniqueNormalAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 90 · function

```
FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniqueNormalAccessor(const FGLTFNormalArray & Normals,const bool & bNormalize)
```

Возвращает результат NormalBufferConverterRaw->GetOrAdd с аргументами Normals, bNormalize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает NormalBufferConverterRaw->GetOrAdd(Normals, bNormalize)
```

<a id="sym-196723"></a>

## FGLTFConvertBuilder::AddUniqueTangentAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 95 · function

```
FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniqueTangentAccessor(const FGLTFMeshSection * MeshSection,const FStaticMeshVertexBuffer * VertexBuffer)
```

AST · строки 95–103

```
97 Если (VertexBuffer == nullptr)
99   Возвращает nullptr
102 Возвращает TangentBufferConverter->GetOrAdd(MeshSection, VertexBuffer)
```

<a id="sym-196724"></a>

## FGLTFConvertBuilder::AddUniqueTangentAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 105 · function

```
FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniqueTangentAccessor(const FGLTFTangentArray & Tangents)
```

Возвращает результат TangentBufferConverterRaw->GetOrAdd с аргументами Tangents. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает TangentBufferConverterRaw->GetOrAdd(Tangents)
```

<a id="sym-196725"></a>

## FGLTFConvertBuilder::AddUniqueUVAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 110 · function

```
FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniqueUVAccessor(const FGLTFMeshSection * MeshSection,const FStaticMeshVertexBuffer * VertexBuffer,int32 UVIndex)
```

AST · строки 110–118

```
112 Если (VertexBuffer == nullptr)
114   Возвращает nullptr
117 Возвращает UVBufferConverter->GetOrAdd(MeshSection, VertexBuffer, UVIndex)
```

<a id="sym-196726"></a>

## FGLTFConvertBuilder::AddUniqueUVAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 120 · function

```
FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniqueUVAccessor(const FGLTFUVArray & UVs)
```

Возвращает результат UVBufferConverterRaw->GetOrAdd с аргументами UVs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает UVBufferConverterRaw->GetOrAdd(UVs)
```

<a id="sym-196727"></a>

## FGLTFConvertBuilder::AddUniqueJointAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 125 · function

```
FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniqueJointAccessor(const FGLTFMeshSection * MeshSection,const FSkinWeightVertexBuffer * VertexBuffer,int32 InfluenceOffset)
```

AST · строки 125–133

```
127 Если (VertexBuffer == nullptr)
129   Возвращает nullptr
132 Возвращает BoneIndexBufferConverter->GetOrAdd(MeshSection, VertexBuffer, InfluenceOffset)
```

<a id="sym-196728"></a>

## FGLTFConvertBuilder::AddUniqueWeightAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 135 · function

```
FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniqueWeightAccessor(const FGLTFMeshSection * MeshSection,const FSkinWeightVertexBuffer * VertexBuffer,int32 InfluenceOffset)
```

AST · строки 135–143

```
137 Если (VertexBuffer == nullptr)
139   Возвращает nullptr
142 Возвращает BoneWeightBufferConverter->GetOrAdd(MeshSection, VertexBuffer, InfluenceOffset)
```

<a id="sym-196729"></a>

## FGLTFConvertBuilder::AddUniqueJointAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 145 · function

```
FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniqueJointAccessor(const FGLTFJointInfluenceArray & BoneIndices)
```

Возвращает результат BoneIndexBufferConverterRaw->GetOrAdd с аргументами BoneIndices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает BoneIndexBufferConverterRaw->GetOrAdd(BoneIndices)
```

<a id="sym-196730"></a>

## FGLTFConvertBuilder::AddUniqueWeightAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 150 · function

```
FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniqueWeightAccessor(const FGLTFJointWeightArray & Weights)
```

Возвращает результат BoneWeightBufferConverterRaw->GetOrAdd с аргументами Weights. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает BoneWeightBufferConverterRaw->GetOrAdd(Weights)
```

<a id="sym-196731"></a>

## FGLTFConvertBuilder::AddUniqueIndexAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 156 · function

```
FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniqueIndexAccessor(const FGLTFMeshSection * MeshSection)
```

AST · строки 156–164

```
158 Если (MeshSection == nullptr)
160   Возвращает nullptr
163 Возвращает IndexBufferConverter->GetOrAdd(MeshSection)
```

<a id="sym-196732"></a>

## FGLTFConvertBuilder::AddUniqueIndexAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 166 · function

```
FGLTFJsonAccessor * FGLTFConvertBuilder::AddUniqueIndexAccessor(const FGLTFIndexArray & IndexBuffer,const FString & MeshName)
```

Возвращает результат IndexBufferConverterRaw->GetOrAdd с аргументами IndexBuffer, MeshName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает IndexBufferConverterRaw->GetOrAdd(IndexBuffer, MeshName)
```

<a id="sym-196733"></a>

## FGLTFConvertBuilder::AddUniqueMesh

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 171 · function

```
FGLTFJsonMesh * FGLTFConvertBuilder::AddUniqueMesh(const UStaticMesh * StaticMesh,const FGLTFMaterialArray & Materials,int32 LODIndex)
```

AST · строки 171–181

```
173 Если (StaticMesh == nullptr)
175   Возвращает nullptr
178 Вызывает RecordStaticMesh(StaticMesh)
180 Возвращает StaticMeshConverter->GetOrAdd(StaticMesh, nullptr, Materials, LODIndex)
```

<a id="sym-196734"></a>

## FGLTFConvertBuilder::AddUniqueMesh

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 183 · function

```
FGLTFJsonMesh * FGLTFConvertBuilder::AddUniqueMesh(const USkeletalMesh * SkeletalMesh,const FGLTFMaterialArray & Materials,int32 LODIndex)
```

AST · строки 183–193

```
185 Если (SkeletalMesh == nullptr)
187   Возвращает nullptr
190 Вызывает RecordSkeletalMesh(SkeletalMesh)
192 Возвращает SkeletalMeshConverter->GetOrAdd(SkeletalMesh, nullptr, Materials, LODIndex)
```

<a id="sym-196735"></a>

## FGLTFConvertBuilder::AddUniqueMesh

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 195 · function

```
FGLTFJsonMesh * FGLTFConvertBuilder::AddUniqueMesh(const UMeshComponent * MeshComponent,const FGLTFMaterialArray & Materials,int32 LODIndex)
```

AST · строки 195–208

```
197 Если (const UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(MeshComponent))
199   Возвращает AddUniqueMesh(StaticMeshComponent, Materials, LODIndex)
202 Если (const USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(MeshComponent))
204   Возвращает AddUniqueMesh(SkeletalMeshComponent, Materials, LODIndex)
207 Возвращает nullptr
```

<a id="sym-196736"></a>

## FGLTFConvertBuilder::AddUniqueMesh

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 210 · function

```
FGLTFJsonMesh * FGLTFConvertBuilder::AddUniqueMesh(const UStaticMeshComponent * StaticMeshComponent,const FGLTFMaterialArray & Materials,int32 LODIndex)
```

AST · строки 210–226

```
212 Если (StaticMeshComponent == nullptr)
214   Возвращает nullptr
217 Объявляет — const UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
218 Если (StaticMesh == nullptr)
220   Возвращает nullptr
223 Вызывает RecordStaticMesh(StaticMesh)
225 Возвращает StaticMeshConverter->GetOrAdd(StaticMesh, StaticMeshComponent, Materials, LODIndex)
```

<a id="sym-196737"></a>

## FGLTFConvertBuilder::AddUniqueMesh

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 228 · function

```
FGLTFJsonMesh * FGLTFConvertBuilder::AddUniqueMesh(const USkeletalMeshComponent * SkeletalMeshComponent,const FGLTFMaterialArray & Materials,int32 LODIndex)
```

AST · строки 228–244

```
230 Если (SkeletalMeshComponent == nullptr)
232   Возвращает nullptr
235 Объявляет — const USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
236 Если (SkeletalMesh == nullptr)
238   Возвращает nullptr
241 Вызывает RecordSkeletalMesh(SkeletalMesh)
243 Возвращает SkeletalMeshConverter->GetOrAdd(SkeletalMesh, SkeletalMeshComponent, Materials, LODIndex)
```

<a id="sym-196738"></a>

## FGLTFConvertBuilder::AddUniqueMesh

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 246 · function

```
FGLTFJsonMesh * FGLTFConvertBuilder::AddUniqueMesh(const ULandscapeComponent * LandscapeComponent,const UMaterialInterface * LandscapeMaterial)
```

AST · строки 246–256

```
248 Если (LandscapeComponent == nullptr)
250   Возвращает nullptr
253 Вызывает RecordLandscapeComponent(LandscapeComponent)
255 Возвращает LandscapeConverter->GetOrAdd(LandscapeComponent, LandscapeMaterial)
```

<a id="sym-196739"></a>

## FGLTFConvertBuilder::AddUniqueMesh

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 258 · function

```
FGLTFJsonMesh * FGLTFConvertBuilder::AddUniqueMesh(const USplineMeshComponent * SplineMeshComponent,const FGLTFMaterialArray & Materials,int32 LODIndex)
```

AST · строки 258–274

```
260 Если (SplineMeshComponent == nullptr)
262   Возвращает nullptr
265 Объявляет — const UStaticMesh* StaticMesh = SplineMeshComponent->GetStaticMesh();
266 Если (StaticMesh == nullptr)
268   Возвращает nullptr
271 Вызывает RecordSplineStaticMesh(StaticMesh)
273 Возвращает SplineMeshConverter->GetOrAdd(StaticMesh, SplineMeshComponent, Materials, LODIndex)
```

<a id="sym-196740"></a>

## FGLTFConvertBuilder::AddUniqueMeshData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 276 · function

```
const FGLTFMeshData * FGLTFConvertBuilder::AddUniqueMeshData(const UStaticMesh * StaticMesh,const UStaticMeshComponent * StaticMeshComponent,int32 LODIndex)
```

AST · строки 276–281

```
278 Вызывает RecordStaticMesh(StaticMesh)
280 Возвращает StaticMeshDataConverter->GetOrAdd(StaticMesh, StaticMeshComponent, LODIndex)
```

<a id="sym-196741"></a>

## FGLTFConvertBuilder::AddUniqueMeshData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 283 · function

```
const FGLTFMeshData * FGLTFConvertBuilder::AddUniqueMeshData(const USkeletalMesh * SkeletalMesh,const USkeletalMeshComponent * SkeletalMeshComponent,int32 LODIndex)
```

AST · строки 283–288

```
285 Вызывает RecordSkeletalMesh(SkeletalMesh)
287 Возвращает SkeletalMeshDataConverter->GetOrAdd(SkeletalMesh, SkeletalMeshComponent, LODIndex)
```

<a id="sym-196742"></a>

## FGLTFConvertBuilder::AddUniqueMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 290 · function

```
FGLTFJsonMaterial * FGLTFConvertBuilder::AddUniqueMaterial(const UMaterialInterface * Material,const UStaticMesh * StaticMesh,int32 LODIndex,int32 MaterialIndex)
```

AST · строки 290–296

```
293 Объявляет — const FGLTFMeshData* MeshData = AddUniqueMeshData(StaticMesh, nullptr, LODIndex);
294 Объявляет — const FGLTFIndexArray SectionIndices = FGLTFMeshUtilities::GetSectionIndices(StaticMesh, MeshData->LODIndex, MaterialIndex);
295 Возвращает AddUniqueMaterial(Material, MeshData, SectionIndices)
```

<a id="sym-196743"></a>

## FGLTFConvertBuilder::AddUniqueMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 298 · function

```
FGLTFJsonMaterial * FGLTFConvertBuilder::AddUniqueMaterial(const UMaterialInterface * Material,const USkeletalMesh * SkeletalMesh,int32 LODIndex,int32 MaterialIndex)
```

AST · строки 298–304

```
301 Объявляет — const FGLTFMeshData* MeshData = AddUniqueMeshData(SkeletalMesh, nullptr, LODIndex);
302 Объявляет — const FGLTFIndexArray SectionIndices = FGLTFMeshUtilities::GetSectionIndices(SkeletalMesh, MeshData->LODIndex, MaterialIndex);
303 Возвращает AddUniqueMaterial(Material, MeshData, SectionIndices)
```

<a id="sym-196744"></a>

## FGLTFConvertBuilder::AddUniqueMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 306 · function

```
FGLTFJsonMaterial * FGLTFConvertBuilder::AddUniqueMaterial(const UMaterialInterface * Material,const UMeshComponent * MeshComponent,int32 LODIndex,int32 MaterialIndex)
```

AST · строки 306–319

```
308 Если (const UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(MeshComponent))
310   Возвращает AddUniqueMaterial(Material, StaticMeshComponent, LODIndex, MaterialIndex)
313 Если (const USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(MeshComponent))
315   Возвращает AddUniqueMaterial(Material, SkeletalMeshComponent, LODIndex, MaterialIndex)
318 Возвращает nullptr
```

<a id="sym-196745"></a>

## FGLTFConvertBuilder::AddUniqueMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 321 · function

```
FGLTFJsonMaterial * FGLTFConvertBuilder::AddUniqueMaterial(const UMaterialInterface * Material,const UStaticMeshComponent * StaticMeshComponent,int32 LODIndex,int32 MaterialIndex)
```

AST · строки 321–328

```
324 Объявляет — const UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
325 Объявляет — const FGLTFMeshData* MeshData = AddUniqueMeshData(StaticMesh, StaticMeshComponent, LODIndex);
326 Объявляет — const FGLTFIndexArray SectionIndices = FGLTFMeshUtilities::GetSectionIndices(StaticMesh, MeshData->LODIndex, MaterialIndex);
327 Возвращает AddUniqueMaterial(Material, MeshData, SectionIndices)
```

<a id="sym-196746"></a>

## FGLTFConvertBuilder::AddUniqueMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 330 · function

```
FGLTFJsonMaterial * FGLTFConvertBuilder::AddUniqueMaterial(const UMaterialInterface * Material,const USkeletalMeshComponent * SkeletalMeshComponent,int32 LODIndex,int32 MaterialIndex)
```

AST · строки 330–337

```
333 Объявляет — const USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
334 Объявляет — const FGLTFMeshData* MeshData = AddUniqueMeshData(SkeletalMesh, SkeletalMeshComponent, LODIndex);
335 Объявляет — const FGLTFIndexArray SectionIndices = FGLTFMeshUtilities::GetSectionIndices(SkeletalMesh, MeshData->LODIndex, MaterialIndex);
336 Возвращает AddUniqueMaterial(Material, MeshData, SectionIndices)
```

<a id="sym-196747"></a>

## FGLTFConvertBuilder::AddUniqueMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 339 · function

```
FGLTFJsonMaterial * FGLTFConvertBuilder::AddUniqueMaterial(const UMaterialInterface * Material,const FGLTFMeshData * MeshData,const FGLTFIndexArray & SectionIndices)
```

AST · строки 339–349

```
341 Если (Material == nullptr)
343   Возвращает nullptr
346 Вызывает RecordMaterial(Material)
348 Возвращает MaterialConverter->GetOrAdd(Material, MeshData, SectionIndices)
```

<a id="sym-196748"></a>

## FGLTFConvertBuilder::AddUniqueSampler

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 351 · function

```
FGLTFJsonSampler * FGLTFConvertBuilder::AddUniqueSampler(const UTexture * Texture)
```

AST · строки 351–359

```
353 Если (Texture == nullptr)
355   Возвращает nullptr
358 Возвращает AddUniqueSampler(Texture->GetTextureAddressX(), Texture->GetTextureAddressY(), Texture->Filter, Texture->LODGroup)
```

<a id="sym-196749"></a>

## FGLTFConvertBuilder::AddUniqueSampler

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 361 · function

```
FGLTFJsonSampler * FGLTFConvertBuilder::AddUniqueSampler(TextureAddress Address,TextureFilter Filter,TextureGroup LODGroup)
```

Возвращает результат AddUniqueSampler с аргументами Address, Address, Filter, LODGroup. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–364

```
363 Возвращает AddUniqueSampler(Address, Address, Filter, LODGroup)
```

<a id="sym-196750"></a>

## FGLTFConvertBuilder::AddUniqueSampler

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 366 · function

```
FGLTFJsonSampler * FGLTFConvertBuilder::AddUniqueSampler(TextureAddress AddressX,TextureAddress AddressY,TextureFilter Filter,TextureGroup LODGroup)
```

Возвращает результат SamplerConverter->GetOrAdd с аргументами AddressX, AddressY, Filter, LODGroup. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–369

```
368 Возвращает SamplerConverter->GetOrAdd(AddressX, AddressY, Filter, LODGroup)
```

<a id="sym-196751"></a>

## FGLTFConvertBuilder::AddUniqueTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 371 · function

```
FGLTFJsonTexture * FGLTFConvertBuilder::AddUniqueTexture(const UTexture * Texture)
```

Возвращает результат AddUniqueTexture с аргументами Texture, Texture->SRGB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–374

```
373 Возвращает AddUniqueTexture(Texture, Texture->SRGB)
```

<a id="sym-196752"></a>

## FGLTFConvertBuilder::AddUniqueTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 376 · function

```
FGLTFJsonTexture * FGLTFConvertBuilder::AddUniqueTexture(const UTexture2D * Texture)
```

Возвращает результат AddUniqueTexture с аргументами Texture, Texture->SRGB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–379

```
378 Возвращает AddUniqueTexture(Texture, Texture->SRGB)
```

<a id="sym-196753"></a>

## FGLTFConvertBuilder::AddUniqueTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 381 · function

```
FGLTFJsonTexture * FGLTFConvertBuilder::AddUniqueTexture(const UTextureRenderTarget2D * Texture)
```

Возвращает результат AddUniqueTexture с аргументами Texture, Texture->SRGB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–384

```
383 Возвращает AddUniqueTexture(Texture, Texture->SRGB)
```

<a id="sym-196754"></a>

## FGLTFConvertBuilder::AddUniqueTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 386 · function

```
FGLTFJsonTexture * FGLTFConvertBuilder::AddUniqueTexture(const UTexture * Texture,bool bToSRGB,TextureAddress TextureAddressX,TextureAddress TextureAddressY)
```

AST · строки 386–399

```
388 Если (const UTexture2D* Texture2D = Cast<UTexture2D>(Texture))
390   Возвращает AddUniqueTexture(Texture2D, bToSRGB, TextureAddressX, TextureAddressY)
393 Если (const UTextureRenderTarget2D* RenderTarget2D = Cast<UTextureRenderTarget2D>(Texture))
395   Возвращает AddUniqueTexture(RenderTarget2D, bToSRGB, TextureAddressX, TextureAddressY)
398 Возвращает nullptr
```

<a id="sym-196755"></a>

## FGLTFConvertBuilder::AddUniqueTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 401 · function

```
FGLTFJsonTexture * FGLTFConvertBuilder::AddUniqueTexture(const UTexture2D * Texture,bool bToSRGB,TextureAddress TextureAddressX,TextureAddress TextureAddressY)
```

AST · строки 401–411

```
403 Если (Texture == nullptr)
405   Возвращает nullptr
408 Вызывает RecordTexture(Texture)
410 Возвращает Texture2DConverter->GetOrAdd(Texture, bToSRGB, TextureAddressX, TextureAddressY)
```

<a id="sym-196756"></a>

## FGLTFConvertBuilder::AddUniqueTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 413 · function

```
FGLTFJsonTexture * FGLTFConvertBuilder::AddUniqueTexture(const UTextureRenderTarget2D * Texture,bool bToSRGB)
```

AST · строки 413–423

```
415 Если (Texture == nullptr)
417   Возвращает nullptr
420 Вызывает RecordTexture(Texture)
422 Возвращает TextureRenderTarget2DConverter->GetOrAdd(Texture, bToSRGB)
```

<a id="sym-196757"></a>

## FGLTFConvertBuilder::AddUniqueTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 425 · function

```
FGLTFJsonTexture * FGLTFConvertBuilder::AddUniqueTexture(const ULightMapTexture2D * Texture)
```

AST · строки 425–433

```
427 Если (Texture == nullptr)
429   Возвращает nullptr
432 Возвращает TextureLightMapConverter->GetOrAdd(Texture)
```

<a id="sym-196758"></a>

## FGLTFConvertBuilder::AddUniqueImage

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 435 · function

```
FGLTFJsonImage * FGLTFConvertBuilder::AddUniqueImage(TGLTFSharedArray<FColor> & Pixels,FIntPoint Size,bool bIgnoreAlpha,const FString & Name)
```

Возвращает результат ImageConverter->GetOrAdd с аргументами Name, bIgnoreAlpha, Size, Pixels. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–438

```
437 Возвращает ImageConverter->GetOrAdd(Name, bIgnoreAlpha, Size, Pixels)
```

<a id="sym-196759"></a>

## FGLTFConvertBuilder::AddUniqueSkin

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 440 · function

```
FGLTFJsonSkin * FGLTFConvertBuilder::AddUniqueSkin(FGLTFJsonNode * RootNode,const USkeletalMesh * SkeletalMesh)
```

AST · строки 440–448

```
442 Если (RootNode == nullptr || SkeletalMesh == nullptr)
444   Возвращает nullptr
447 Возвращает SkinConverter->GetOrAdd(RootNode, SkeletalMesh)
```

<a id="sym-196760"></a>

## FGLTFConvertBuilder::AddUniqueSkin

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 450 · function

```
FGLTFJsonSkin * FGLTFConvertBuilder::AddUniqueSkin(FGLTFJsonNode * RootNode,const USkeletalMeshComponent * SkeletalMeshComponent)
```

AST · строки 450–465

```
452 Если (RootNode == nullptr || SkeletalMeshComponent == nullptr)
454   Возвращает nullptr
457 Объявляет — const USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
459 Если (SkeletalMesh == nullptr)
461   Возвращает nullptr
464 Возвращает AddUniqueSkin(RootNode, SkeletalMesh)
```

<a id="sym-196761"></a>

## FGLTFConvertBuilder::AddUniqueAnimation

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 467 · function

```
FGLTFJsonAnimation * FGLTFConvertBuilder::AddUniqueAnimation(FGLTFJsonNode * RootNode,const USkeletalMesh * SkeletalMesh,const UAnimSequence * AnimSequence)
```

AST · строки 467–477

```
469 Если (RootNode == nullptr || SkeletalMesh == nullptr || AnimSequence == nullptr)
471   Возвращает nullptr
474 Вызывает RecordAnimSequence(AnimSequence)
476 Возвращает AnimationConverter->GetOrAdd(RootNode, SkeletalMesh, AnimSequence)
```

<a id="sym-196762"></a>

## FGLTFConvertBuilder::AddUniqueAnimation

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 479 · function

```
FGLTFJsonAnimation * FGLTFConvertBuilder::AddUniqueAnimation(FGLTFJsonNode * RootNode,const USkeletalMeshComponent * SkeletalMeshComponent)
```

AST · строки 479–487

```
481 Если (RootNode == nullptr || SkeletalMeshComponent == nullptr)
483   Возвращает nullptr
486 Возвращает AnimationDataConverter->GetOrAdd(RootNode, SkeletalMeshComponent)
```

<a id="sym-196763"></a>

## FGLTFConvertBuilder::AddUniqueAnimation

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 489 · function

```
FGLTFJsonAnimation * FGLTFConvertBuilder::AddUniqueAnimation(const ULevel * Level,const ULevelSequence * LevelSequence)
```

AST · строки 489–499

```
491 Если (Level == nullptr || LevelSequence == nullptr)
493   Возвращает nullptr
496 Вызывает RecordLevelSequence(LevelSequence)
498 Возвращает LevelSequenceConverter->GetOrAdd(Level, LevelSequence)
```

<a id="sym-196764"></a>

## FGLTFConvertBuilder::AddUniqueAnimation

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 501 · function

```
FGLTFJsonAnimation * FGLTFConvertBuilder::AddUniqueAnimation(const ALevelSequenceActor * LevelSequenceActor)
```

AST · строки 501–509

```
503 Если (LevelSequenceActor == nullptr)
505   Возвращает nullptr
508 Возвращает LevelSequenceDataConverter->GetOrAdd(LevelSequenceActor)
```

<a id="sym-196765"></a>

## FGLTFConvertBuilder::AddUniqueNode

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 511 · function

```
FGLTFJsonNode * FGLTFConvertBuilder::AddUniqueNode(const AActor * Actor)
```

AST · строки 511–524

```
513 Если (Actor == nullptr)
515   Возвращает nullptr
518 Если (IsSelectedActor(Actor))
520   Вызывает RecordActor(Actor)
523 Возвращает ActorConverter->GetOrAdd(Actor)
```

<a id="sym-196766"></a>

## FGLTFConvertBuilder::AddUniqueNode

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 526 · function

```
FGLTFJsonNode * FGLTFConvertBuilder::AddUniqueNode(const USceneComponent * SceneComponent)
```

AST · строки 526–534

```
528 Если (SceneComponent == nullptr)
530   Возвращает nullptr
533 Возвращает ComponentConverter->GetOrAdd(SceneComponent)
```

<a id="sym-196767"></a>

## FGLTFConvertBuilder::AddUniqueNode

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 536 · function

```
FGLTFJsonNode * FGLTFConvertBuilder::AddUniqueNode(const USceneComponent * SceneComponent,FName SocketName)
```

AST · строки 536–544

```
538 Если (SceneComponent == nullptr)
540   Возвращает nullptr
543 Возвращает ComponentSocketConverter->GetOrAdd(SceneComponent, SocketName)
```

<a id="sym-196768"></a>

## FGLTFConvertBuilder::AddUniqueNode

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 546 · function

```
FGLTFJsonNode * FGLTFConvertBuilder::AddUniqueNode(FGLTFJsonNode * RootNode,const UStaticMesh * StaticMesh,FName SocketName)
```

AST · строки 546–554

```
548 Если (RootNode == nullptr || StaticMesh == nullptr || SocketName == NAME_None)
550   Возвращает nullptr
553 Возвращает StaticSocketConverter->GetOrAdd(RootNode, StaticMesh, SocketName)
```

<a id="sym-196769"></a>

## FGLTFConvertBuilder::AddUniqueNode

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 556 · function

```
FGLTFJsonNode * FGLTFConvertBuilder::AddUniqueNode(FGLTFJsonNode * RootNode,const USkeletalMesh * SkeletalMesh,FName SocketName)
```

AST · строки 556–564

```
558 Если (RootNode == nullptr || SkeletalMesh == nullptr || SocketName == NAME_None)
560   Возвращает nullptr
563 Возвращает SkeletalSocketConverter->GetOrAdd(RootNode, SkeletalMesh, SocketName)
```

<a id="sym-196770"></a>

## FGLTFConvertBuilder::AddUniqueNode

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 566 · function

```
FGLTFJsonNode * FGLTFConvertBuilder::AddUniqueNode(FGLTFJsonNode * RootNode,const USkeletalMesh * SkeletalMesh,int32 BoneIndex)
```

AST · строки 566–574

```
568 Если (RootNode == nullptr || SkeletalMesh == nullptr || BoneIndex == INDEX_NONE)
570   Возвращает nullptr
573 Возвращает SkeletalBoneConverter->GetOrAdd(RootNode, SkeletalMesh, BoneIndex)
```

<a id="sym-196771"></a>

## FGLTFConvertBuilder::AddUniqueScene

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 576 · function

```
FGLTFJsonScene * FGLTFConvertBuilder::AddUniqueScene(const UWorld * World)
```

AST · строки 576–584

```
578 Если (World == nullptr)
580   Возвращает nullptr
583 Возвращает SceneConverter->GetOrAdd(World)
```

<a id="sym-196772"></a>

## FGLTFConvertBuilder::AddUniqueCamera

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 586 · function

```
FGLTFJsonCamera * FGLTFConvertBuilder::AddUniqueCamera(const UCameraComponent * CameraComponent)
```

AST · строки 586–596

```
588 Если (CameraComponent == nullptr)
590   Возвращает nullptr
593 Вызывает RecordCamera(CameraComponent)
595 Возвращает CameraConverter->GetOrAdd(CameraComponent)
```

<a id="sym-196773"></a>

## FGLTFConvertBuilder::AddUniqueLight

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 598 · function

```
FGLTFJsonLight * FGLTFConvertBuilder::AddUniqueLight(const ULightComponent * LightComponent)
```

AST · строки 598–608

```
600 Если (LightComponent == nullptr)
602   Возвращает nullptr
605 Вызывает RecordLight(LightComponent)
607 Возвращает LightConverter->GetOrAdd(LightComponent)
```

<a id="sym-196774"></a>

## FGLTFConvertBuilder::AddUniqueLightIES

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 610 · function

```
FGLTFJsonLightIES * FGLTFConvertBuilder::AddUniqueLightIES(const ULightComponent * LightComponent)
```

AST · строки 610–620

```
612 Если (LightComponent == nullptr)
614   Возвращает nullptr
619 Возвращает LightIESConverter->GetOrAdd(LightComponent)
```

<a id="sym-196775"></a>

## FGLTFConvertBuilder::AddUniqueLightIESInstance

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 622 · function

```
FGLTFJsonLightIESInstance * FGLTFConvertBuilder::AddUniqueLightIESInstance(const ULightComponent * LightComponent)
```

AST · строки 622–632

```
624 Если (LightComponent == nullptr)
626   Возвращает nullptr
631 Возвращает LightIESInstanceConverter->GetOrAdd(LightComponent)
```

<a id="sym-196776"></a>

## FGLTFConvertBuilder::AddUniqueMaterialVariant

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 634 · function

```
FGLTFJsonMaterialVariant * FGLTFConvertBuilder::AddUniqueMaterialVariant(const UVariant * Variant)
```

AST · строки 634–642

```
636 Если (Variant == nullptr)
638   Возвращает nullptr
641 Возвращает MaterialVariantConverter->GetOrAdd(Variant)
```

<a id="sym-196777"></a>

## FGLTFConvertBuilder::AddUniqueLightMap

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 644 · function

```
FGLTFJsonLightMap * FGLTFConvertBuilder::AddUniqueLightMap(const UStaticMeshComponent * StaticMeshComponent)
```

AST · строки 644–652

```
646 Если (StaticMeshComponent == nullptr)
648   Возвращает nullptr
651 Возвращает LightMapConverter->GetOrAdd(StaticMeshComponent)
```

<a id="sym-196778"></a>

## FGLTFConvertBuilder::RegisterObjectVariant

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 655 · function

```
void FGLTFConvertBuilder::RegisterObjectVariant(const UObject * Object,const UPropertyValue * Property)
```

AST · строки 655–659

```
657 Объявляет — TArray<const UPropertyValue*>& Variants = ObjectVariants.FindOrAdd(Object);
658 Вызывает Variants.AddUnique(Property)
```

<a id="sym-196779"></a>

## FGLTFConvertBuilder::GetObjectVariants

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFConvertBuilder.cpp, строка 661 · function

```
const TArray<const UPropertyValue * > * FGLTFConvertBuilder::GetObjectVariants(const UObject * Object) const
```

Возвращает результат ObjectVariants.Find с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 661–664

```
663 Возвращает ObjectVariants.Find(Object)
```

<a id="sym-196780"></a>

## FGLTFFileBuilder::FGLTFFileBuilder

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFFileBuilder.cpp, строка 7 · function

```
FGLTFFileBuilder::FGLTFFileBuilder(const FString & FileName,const UGLTFExportOptions * ExportOptions)
```

AST · строки 7–10

```
8 Инициализирует — : FGLTFTaskBuilder(FileName, ExportOptions)
9 Пустое тело функции.
```

<a id="sym-196781"></a>

## FGLTFFileBuilder::AddExternalFile

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFFileBuilder.cpp, строка 12 · function

```
FString FGLTFFileBuilder::AddExternalFile(const FString & DesiredURI,const TSharedPtr<FGLTFMemoryArchive> & Archive)
```

AST · строки 12–17

```
14 Объявляет — const FString ActualFileName = GetUniqueFileName(SanitizeFileName(DesiredURI));
15 Вызывает ExternalArchives.Add(ActualFileName, Archive)
16 Возвращает EncodeURI(ActualFileName)
```

<a id="sym-196782"></a>

## FGLTFFileBuilder::GetExternalFiles

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFFileBuilder.cpp, строка 19 · function

```
void FGLTFFileBuilder::GetExternalFiles(TArray<FString> & OutFilePaths,const FString & DirPath) const
```

AST · строки 19–26

```
21 Перебор — for (const TPair<FString, TSharedPtr<FGLTFMemoryArchive>>& ExternalFile : ExternalArchives)
23   Объявляет — const FString FilePath = FPaths::Combine(DirPath, *ExternalFile.Key);
24   Вызывает OutFilePaths.Add(FilePath)
```

<a id="sym-196783"></a>

## FGLTFFileBuilder::GetExternalArchives

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFFileBuilder.cpp, строка 28 · function

```
const TMap<FString,TSharedPtr<FGLTFMemoryArchive>> & FGLTFFileBuilder::GetExternalArchives() const
```

Границы Ctags · строки 28–31

```
30 Возвращает ExternalArchives
```

<a id="sym-196784"></a>

## FGLTFFileBuilder::WriteExternalFiles

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFFileBuilder.cpp, строка 33 · function

```
bool FGLTFFileBuilder::WriteExternalFiles(const FString & DirPath,uint32 WriteFlags)
```

AST · строки 33–47

```
35 Перебор — for (const TPair<FString, TSharedPtr<FGLTFMemoryArchive>>& ExternalFile : ExternalArchives)
37   Объявляет — const FString FilePath = FPaths::Combine(DirPath, *ExternalFile.Key);
38   Объявляет — const TArray64<uint8>& FileData = *ExternalFile.Value;
40   Если (!SaveToFile(FilePath, FileData, WriteFlags))
42     Возвращает false
46 Возвращает true
```

<a id="sym-196785"></a>

## FGLTFFileBuilder::GetUniqueFileName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFFileBuilder.cpp, строка 49 · function

```
FString FGLTFFileBuilder::GetUniqueFileName(const FString & InFileName) const
```

AST · строки 49–69

```
51 Если (!ExternalArchives.Contains(InFileName))
53   Возвращает InFileName
56 Объявляет — const FString BaseFileName = FPaths::GetBaseFilename(InFileName);
57 Объявляет — const FString FileExtension = FPaths::GetExtension(InFileName, true);
58 Объявляет — FString UniqueFileName;
60 Объявляет — int32 Suffix = 1;
61 Тело цикла — do
63   Записывает в UniqueFileName значение BaseFileName + TEXT('_') + FString::FromInt(Suffix) + FileExtension
64   Операция — Suffix++
61 Условие продолжения — (ExternalArchives.Contains(UniqueFileName))
68 Возвращает UniqueFileName
```

<a id="sym-196786"></a>

## FGLTFFileBuilder::SanitizeFileName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFFileBuilder.cpp, строка 71 · function

```
FString FGLTFFileBuilder::SanitizeFileName(const FString & InFileName)
```

AST · строки 71–93

```
73 Объявляет — static constexpr TCHAR IllegalChars[] = { TEXT('<'), TEXT('>'), TEXT(':'), TEXT('"'), TEXT('/'), TEXT('\\'), TEXT('|'), TEXT('?'), TEXT('*'), };
85 Объявляет — FString SanitizedFileName = InFileName;
87 Перебор — for (const TCHAR& IllegalChar : IllegalChars)
89   Вызывает SanitizedFileName.ReplaceCharInline(IllegalChar, TEXT('_'))
92 Возвращает SanitizedFileName
```

<a id="sym-196787"></a>

## FGLTFFileBuilder::EncodeURI

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFFileBuilder.cpp, строка 95 · function

```
FString FGLTFFileBuilder::EncodeURI(const FString & InFileName)
```

AST · строки 95–133

```
98 Объявляет — static const TCHAR* CharEncodingMap[][2] = { // Always replace "%" first to avoid double-encoding characters { TEXT("%"), TEXT("%25") }, { TEXT(":"), TEXT("%3A") }, { TEXT("/"), TEXT("%2F") }, { TEXT("?"), TEXT("%3F") }, { TEXT("#"), TEXT("%23") }, { TEXT("["), TEXT("%5B") }, { TEXT("]"), TEXT("%5D") }, { TEXT("@"), TEXT("%40") }, { TEXT("!"), TEXT("%21") }, { TEXT("$"), TEXT("%24") }, { TEXT("&"), TEXT("%26") }, { TEXT("'"), TEXT("%27") }, { TEXT("("), TEXT("%28") }, { TEXT(")"), TEXT("%29") }, { TEXT("*"), TEXT("%2A") }, { TEXT("+"), TEXT("%2B") }, { TEXT(","), TEXT("%2C") }, { TEXT(";"), TEXT("%3B") }, { TEXT("="), TEXT("%3D") }, };
122 Объявляет — FString EncodedURI = InFileName;
124 Цикл — for (int32 Index = 0; Index < GetNum(CharEncodingMap); Index++ )
126   Объявляет — const TCHAR* OriginalChar = CharEncodingMap[Index][0];
127   Объявляет — const TCHAR* EncodedChar = CharEncodingMap[Index][1];
129   Вызывает EncodedURI.ReplaceInline(OriginalChar, EncodedChar, ESearchCase::CaseSensitive)
132 Возвращает EncodedURI
```

<a id="sym-196788"></a>

## FGLTFFileBuilder::SaveToFile

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFFileBuilder.cpp, строка 135 · function

```
bool FGLTFFileBuilder::SaveToFile(const FString & FilePath,const TArray64<uint8> & FileData,uint32 WriteFlags)
```

AST · строки 135–144

```
137 Если (!FFileHelper::SaveArrayToFile(FileData, *FilePath, &IFileManager::Get(), WriteFlags))
139   Вызывает LogError(FString::Printf(TEXT("Failed to save file: %s"), *FilePath))
140   Возвращает false
143 Возвращает true
```

<a id="sym-196789"></a>

## FGLTFJsonBuilder::FGLTFJsonBuilder

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFJsonBuilder.cpp, строка 8 · function

```
FGLTFJsonBuilder::FGLTFJsonBuilder(const FString & FileName,const UGLTFExportOptions * ExportOptions)
```

AST · строки 8–17

```
9 Инициализирует — : FGLTFFileBuilder(FileName, ExportOptions) , DefaultScene(JsonRoot.DefaultScene)
12 Записывает в JsonRoot.Asset.Generator значение GetGeneratorString()
13 Если (ExportOptions->bIncludeCopyrightNotice)
15   Записывает в JsonRoot.Asset.Copyright значение GetCopyrightString()
```

<a id="sym-196790"></a>

## FGLTFJsonBuilder::WriteJsonArchive

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFJsonBuilder.cpp, строка 19 · function

```
bool FGLTFJsonBuilder::WriteJsonArchive(FArchive & Archive)
```

AST · строки 19–25

```
21 Вызывает ValidateAndFixGLTFJson()
23 Вызывает JsonRoot.WriteJson(Archive, !bIsGLB, ExportOptions->bSkipNearDefaultValues ? KINDA_SMALL_NUMBER : 0)
24 Возвращает true
```

<a id="sym-196791"></a>

## FGLTFJsonBuilder::AddExtension

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFJsonBuilder.cpp, строка 27 · function

```
void FGLTFJsonBuilder::AddExtension(EGLTFJsonExtension Extension,bool bIsRequired)
```

AST · строки 27–34

```
29 Вызывает JsonRoot.Extensions.Used.Add(Extension)
30 Если (bIsRequired)
32   Вызывает JsonRoot.Extensions.Required.Add(Extension)
```

<a id="sym-196792"></a>

## FGLTFJsonBuilder::AddAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFJsonBuilder.cpp, строка 36 · function

```
FGLTFJsonAccessor * FGLTFJsonBuilder::AddAccessor()
```

Возвращает результат JsonRoot.Accessors.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает JsonRoot.Accessors.Add()
```

<a id="sym-196793"></a>

## FGLTFJsonBuilder::AddAnimation

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFJsonBuilder.cpp, строка 41 · function

```
FGLTFJsonAnimation * FGLTFJsonBuilder::AddAnimation()
```

Возвращает результат JsonRoot.Animations.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает JsonRoot.Animations.Add()
```

<a id="sym-196794"></a>

## FGLTFJsonBuilder::AddBuffer

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFJsonBuilder.cpp, строка 46 · function

```
FGLTFJsonBuffer * FGLTFJsonBuilder::AddBuffer()
```

Возвращает результат JsonRoot.Buffers.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает JsonRoot.Buffers.Add()
```

<a id="sym-196795"></a>

## FGLTFJsonBuilder::AddBufferView

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFJsonBuilder.cpp, строка 51 · function

```
FGLTFJsonBufferView * FGLTFJsonBuilder::AddBufferView()
```

Возвращает результат JsonRoot.BufferViews.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает JsonRoot.BufferViews.Add()
```

<a id="sym-196796"></a>

## FGLTFJsonBuilder::AddCamera

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFJsonBuilder.cpp, строка 56 · function

```
FGLTFJsonCamera * FGLTFJsonBuilder::AddCamera()
```

Возвращает результат JsonRoot.Cameras.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает JsonRoot.Cameras.Add()
```

<a id="sym-196797"></a>

## FGLTFJsonBuilder::AddImage

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFJsonBuilder.cpp, строка 61 · function

```
FGLTFJsonImage * FGLTFJsonBuilder::AddImage()
```

Возвращает результат JsonRoot.Images.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает JsonRoot.Images.Add()
```

<a id="sym-196798"></a>

## FGLTFJsonBuilder::AddMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFJsonBuilder.cpp, строка 66 · function

```
FGLTFJsonMaterial * FGLTFJsonBuilder::AddMaterial()
```

Возвращает результат JsonRoot.Materials.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает JsonRoot.Materials.Add()
```

<a id="sym-196799"></a>

## FGLTFJsonBuilder::AddMesh

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFJsonBuilder.cpp, строка 71 · function

```
FGLTFJsonMesh * FGLTFJsonBuilder::AddMesh()
```

Возвращает результат JsonRoot.Meshes.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает JsonRoot.Meshes.Add()
```

<a id="sym-196800"></a>

## FGLTFJsonBuilder::AddNode

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFJsonBuilder.cpp, строка 76 · function

```
FGLTFJsonNode * FGLTFJsonBuilder::AddNode()
```

Возвращает результат JsonRoot.Nodes.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает JsonRoot.Nodes.Add()
```

<a id="sym-196801"></a>

## FGLTFJsonBuilder::AddSampler

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFJsonBuilder.cpp, строка 81 · function

```
FGLTFJsonSampler * FGLTFJsonBuilder::AddSampler()
```

Возвращает результат JsonRoot.Samplers.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает JsonRoot.Samplers.Add()
```

<a id="sym-196802"></a>

## FGLTFJsonBuilder::AddScene

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFJsonBuilder.cpp, строка 86 · function

```
FGLTFJsonScene * FGLTFJsonBuilder::AddScene()
```

Возвращает результат JsonRoot.Scenes.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает JsonRoot.Scenes.Add()
```

<a id="sym-196803"></a>

## FGLTFJsonBuilder::AddSkin

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFJsonBuilder.cpp, строка 91 · function

```
FGLTFJsonSkin * FGLTFJsonBuilder::AddSkin()
```

Возвращает результат JsonRoot.Skins.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает JsonRoot.Skins.Add()
```

<a id="sym-196804"></a>

## FGLTFJsonBuilder::AddTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFJsonBuilder.cpp, строка 96 · function

```
FGLTFJsonTexture * FGLTFJsonBuilder::AddTexture()
```

Возвращает результат JsonRoot.Textures.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает JsonRoot.Textures.Add()
```

<a id="sym-196805"></a>

## FGLTFJsonBuilder::AddLight

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFJsonBuilder.cpp, строка 101 · function

```
FGLTFJsonLight * FGLTFJsonBuilder::AddLight()
```

Возвращает результат JsonRoot.Lights.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает JsonRoot.Lights.Add()
```

<a id="sym-196806"></a>

## FGLTFJsonBuilder::AddLightMap

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFJsonBuilder.cpp, строка 106 · function

```
FGLTFJsonLightMap * FGLTFJsonBuilder::AddLightMap()
```

Возвращает результат JsonRoot.LightMaps.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает JsonRoot.LightMaps.Add()
```

<a id="sym-196807"></a>

## FGLTFJsonBuilder::AddLightIES

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFJsonBuilder.cpp, строка 111 · function

```
FGLTFJsonLightIES * FGLTFJsonBuilder::AddLightIES()
```

Возвращает результат JsonRoot.LightIESs.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает JsonRoot.LightIESs.Add()
```

<a id="sym-196808"></a>

## FGLTFJsonBuilder::AddLightIESInstance

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFJsonBuilder.cpp, строка 116 · function

```
FGLTFJsonLightIESInstance * FGLTFJsonBuilder::AddLightIESInstance()
```

Возвращает результат JsonRoot.LightIESInstances.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает JsonRoot.LightIESInstances.Add()
```

<a id="sym-196809"></a>

## FGLTFJsonBuilder::AddMaterialVariant

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFJsonBuilder.cpp, строка 121 · function

```
FGLTFJsonMaterialVariant * FGLTFJsonBuilder::AddMaterialVariant()
```

Возвращает результат JsonRoot.MaterialVariants.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает JsonRoot.MaterialVariants.Add()
```

<a id="sym-196810"></a>

## FGLTFJsonBuilder::GetRoot

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFJsonBuilder.cpp, строка 126 · function

```
const FGLTFJsonRoot & FGLTFJsonBuilder::GetRoot() const
```

Границы Ctags · строки 126–129

```
128 Возвращает JsonRoot
```

<a id="sym-196811"></a>

## FGLTFJsonBuilder::GetGeneratorString

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFJsonBuilder.cpp, строка 131 · function

```
FString FGLTFJsonBuilder::GetGeneratorString()
```

AST с фрагментами · строки 131–134

```
133 Возвращает TEXT(EPIC_PRODUCT_NAME)
133 Вызывает TEXT(" ")
133 Операция — ENGINE_VERSION_STRING
```

<a id="sym-196812"></a>

## FGLTFJsonBuilder::GetCopyrightString

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFJsonBuilder.cpp, строка 136 · function

```
FString FGLTFJsonBuilder::GetCopyrightString()
```

AST · строки 136–139

```
138 Возвращает GetDefault<UGeneralProjectSettings>()->CopyrightNotice
```

<a id="sym-196813"></a>

## FGLTFJsonBuilder::ValidateAndFixGLTFJson

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFJsonBuilder.cpp, строка 142 · function

```
void FGLTFJsonBuilder::ValidateAndFixGLTFJson()
```

AST · строки 142–186

```
145 Объявляет — bool bRemovedElement = false;
146 Объявляет — TSet<int32> RemoveOriginalIndices;
147 Цикл — for (int32 MeshIndex = 0, OriginalMeshIndex = 0; MeshIndex < JsonRoot.Meshes.Num(); MeshIndex++, OriginalMeshIndex++)
149   Если (!JsonRoot.Meshes[MeshIndex]->HasValue())
151     Вызывает RemoveOriginalIndices.Add(OriginalMeshIndex)
152     Записывает в bRemovedElement значение true
156 Если (bRemovedElement)
158   Цикл — for (size_t NodeIndex = 0; NodeIndex < JsonRoot.Nodes.Num(); NodeIndex++)
160     Если (JsonRoot.Nodes[NodeIndex]->Mesh)
162       Если (RemoveOriginalIndices.Contains(JsonRoot.Nodes[NodeIndex]->Mesh->Index))
164         Записывает в JsonRoot.Nodes[NodeIndex]->Mesh значение nullptr
169   Объявляет — TArray<int32> RemoveOriginalIndicesSorted = RemoveOriginalIndices.Array();
170   Вызывает RemoveOriginalIndicesSorted.Sort([](int32 A, int32 B) { return A > B; })
174   Перебор — for (int32 RemoveMeshIndex : RemoveOriginalIndicesSorted)
176     Вызывает JsonRoot.Meshes.Remove(RemoveMeshIndex)
179   Если (bRemovedElement)
181     Вызывает JsonRoot.Meshes.FixElementIndices()
```

<a id="sym-196814"></a>

## FGLTFJsonBuilder::ValidateAndFixGLTFJson::__anon8acfc8a20102

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFJsonBuilder.cpp, строка 170 · function

```
FGLTFJsonBuilder::ValidateAndFixGLTFJson::__anon8acfc8a20102(int32 A, int32 B)
```

Лямбда AST · строки 170–172

```
170 Захват лямбды — []
171 Возвращает A > B
```

<a id="sym-196815"></a>

## FGLTFLogBuilder::FGLTFLogBuilder

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFLogBuilder.cpp, строка 12 · function

```
FGLTFLogBuilder::FGLTFLogBuilder(const FString & FileName,const UGLTFExportOptions * ExportOptions)
```

AST · строки 12–26

```
13 Инициализирует — : FGLTFBuilder(FileName, ExportOptions)
15 Ветка препроцессора — #if WITH_EDITOR
16   Если (!FApp::IsUnattended())
18     Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(GLTFEXPORTER_MODULE_NAME);
19     Объявляет — const FString& PluginFriendlyName = Plugin->GetDescriptor().FriendlyName;
21     Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
22     Записывает в LogListing значение MessageLogModule.GetLogListing(GLTFEXPORTER_MODULE_NAME)
23     Вызывает LogListing->SetLabel(FText::FromString(PluginFriendlyName))
```

<a id="sym-196816"></a>

## FGLTFLogBuilder::LogSuggestion

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFLogBuilder.cpp, строка 28 · function

```
void FGLTFLogBuilder::LogSuggestion(const FString & Message)
```

AST · строки 28–32

```
30 Вызывает Suggestions.Add(Message)
31 Вызывает PrintToLog(ELogLevel::Suggestion, Message)
```

<a id="sym-196817"></a>

## FGLTFLogBuilder::LogWarning

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFLogBuilder.cpp, строка 34 · function

```
void FGLTFLogBuilder::LogWarning(const FString & Message)
```

AST · строки 34–38

```
36 Вызывает Warnings.Add(Message)
37 Вызывает PrintToLog(ELogLevel::Warning, Message)
```

<a id="sym-196818"></a>

## FGLTFLogBuilder::LogError

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFLogBuilder.cpp, строка 40 · function

```
void FGLTFLogBuilder::LogError(const FString & Message)
```

AST · строки 40–44

```
42 Вызывает Errors.Add(Message)
43 Вызывает PrintToLog(ELogLevel::Error, Message)
```

<a id="sym-196819"></a>

## FGLTFLogBuilder::GetLoggedSuggestions

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFLogBuilder.cpp, строка 46 · function

```
const TArray<FString> & FGLTFLogBuilder::GetLoggedSuggestions() const
```

Границы Ctags · строки 46–49

```
48 Возвращает Suggestions
```

<a id="sym-196820"></a>

## FGLTFLogBuilder::GetLoggedWarnings

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFLogBuilder.cpp, строка 51 · function

```
const TArray<FString> & FGLTFLogBuilder::GetLoggedWarnings() const
```

Границы Ctags · строки 51–54

```
53 Возвращает Warnings
```

<a id="sym-196821"></a>

## FGLTFLogBuilder::GetLoggedErrors

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFLogBuilder.cpp, строка 56 · function

```
const TArray<FString> & FGLTFLogBuilder::GetLoggedErrors() const
```

Границы Ctags · строки 56–59

```
58 Возвращает Errors
```

<a id="sym-196822"></a>

## FGLTFLogBuilder::HasLoggedMessages

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFLogBuilder.cpp, строка 61 · function

```
bool FGLTFLogBuilder::HasLoggedMessages() const
```

AST · строки 61–64

```
63 Возвращает Suggestions.Num() + Warnings.Num() + Errors.Num() > 0
```

<a id="sym-196823"></a>

## FGLTFLogBuilder::OpenLog

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFLogBuilder.cpp, строка 66 · function

```
void FGLTFLogBuilder::OpenLog() const
```

AST · строки 66–74

```
68 Ветка препроцессора — #if WITH_EDITOR
69   Если (LogListing != nullptr)
71     Вызывает LogListing->Open()
```

<a id="sym-196824"></a>

## FGLTFLogBuilder::ClearLog

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFLogBuilder.cpp, строка 76 · function

```
void FGLTFLogBuilder::ClearLog()
```

AST · строки 76–88

```
78 Вызывает Suggestions.Empty()
79 Вызывает Warnings.Empty()
80 Вызывает Errors.Empty()
82 Ветка препроцессора — #if WITH_EDITOR
83   Если (LogListing != nullptr)
85     Вызывает LogListing->ClearMessages()
```

<a id="sym-196825"></a>

## FGLTFLogBuilder::PrintToLog

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFLogBuilder.cpp, строка 90 · function

```
void FGLTFLogBuilder::PrintToLog(ELogLevel Level,const FString & Message) const
```

AST · строки 90–126

```
92 Ветка препроцессора — #if !NO_LOGGING
93   Объявляет — ELogVerbosity::Type Verbosity;
95   Выбор ветви — switch (Level)
97     Ветка ELogLevel::Suggestion
97       Записывает в Verbosity значение ELogVerbosity::Display
97       Выходит из ближайшего цикла или switch — break;
98     Ветка ELogLevel::Warning
98       Записывает в Verbosity значение ELogVerbosity::Warning
98       Выходит из ближайшего цикла или switch — break;
99     Ветка ELogLevel::Error
99       Записывает в Verbosity значение ELogVerbosity::Error
99       Выходит из ближайшего цикла или switch — break;
100     Ветка default
101       Вызывает checkNoEntry()
102       Завершает вызов без значения
105   Вызывает GWarn->Log(LogGLTFExporter.GetCategoryName(), Verbosity, Message)
108 Ветка препроцессора — #if WITH_EDITOR
109   Если (LogListing != nullptr)
111     Объявляет — EMessageSeverity::Type Severity;
113     Выбор ветви — switch (Level)
115       Ветка ELogLevel::Suggestion
115         Записывает в Severity значение EMessageSeverity::Info
115         Выходит из ближайшего цикла или switch — break;
116       Ветка ELogLevel::Warning
116         Записывает в Severity значение EMessageSeverity::Warning
116         Выходит из ближайшего цикла или switch — break;
117       Ветка ELogLevel::Error
117         Записывает в Severity значение EMessageSeverity::Error
117         Выходит из ближайшего цикла или switch — break;
118       Ветка default
119         Вызывает checkNoEntry()
120         Завершает вызов без значения
123     Вызывает LogListing->AddMessage(FTokenizedMessage::Create(Severity, FText::FromString(Message)), false)
```

<a id="sym-196826"></a>

## FGLTFTaskBuilder::FGLTFTaskBuilder

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFTaskBuilder.cpp, строка 7 · function

```
FGLTFTaskBuilder::FGLTFTaskBuilder(const FString & FileName,const UGLTFExportOptions * ExportOptions)
```

AST · строки 7–11

```
8 Инициализирует — : FGLTFLogBuilder(FileName, ExportOptions) , PriorityIndexLock(INDEX_NONE)
10 Пустое тело функции.
```

<a id="sym-196827"></a>

## FGLTFTaskBuilder::ProcessSlowTasks

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFTaskBuilder.cpp, строка 13 · function

```
void FGLTFTaskBuilder::ProcessSlowTasks(FFeedbackContext * Context)
```

AST · строки 13–66

```
15 Объявляет — const int32 PriorityCount = static_cast<int32>(EGLTFTaskPriority::MAX);
16 Цикл — for (int32 PriorityIndex = 0; PriorityIndex < PriorityCount; PriorityIndex++)
18   Записывает в PriorityIndexLock значение PriorityIndex
19   Объявляет — const EGLTFTaskPriority Priority = static_cast<EGLTFTaskPriority>(PriorityIndex);
21   Объявляет — TArray<TUniquePtr<FGLTFDelayedTask>>* Tasks = TasksByPriority.Find(Priority);
22   Если (Tasks == nullptr)
24     Переходит к следующей итерации — continue;
27   Если (Context != nullptr)
29     Объявляет — const FText MessageFormat = GetPriorityMessageFormat(Priority);
30     Объявляет — const float AmountOfWork = static_cast<float>(Tasks->Num());
31     Объявляет — FScopedSlowTask Progress(AmountOfWork, FText::Format(MessageFormat, FText()), true, *Context);
32     Вызывает Progress.MakeDialog()
34     Перебор — for (TUniquePtr<FGLTFDelayedTask>& Task : *Tasks)
36       Объявляет — const FText Name = FText::FromString(Task->GetName());
37       Объявляет — const FText Message = FText::Format(MessageFormat, Name);
38       Вызывает Progress.EnterProgressFrame(1, Message)
40       Вызывает Task->Process()
43   Иначе
45     Перебор — for (TUniquePtr<FGLTFDelayedTask>& Task : *Tasks)
47       Вызывает Task->Process()
53   Перебор — for (TPair<EGLTFTaskPriority, TArray<TUniquePtr<FGLTFDelayedTask>>>& Entry : TasksByPrioritySecondary)
55     Объявляет — TArray<TUniquePtr<FGLTFDelayedTask>>& TasksToCopyInto = TasksByPriority.FindOrAdd(Entry.Key);
56     Перебор — for (TUniquePtr<FGLTFDelayedTask>& EntryTask : Entry.Value)
58       Вызывает TasksToCopyInto.Add(MoveTemp(EntryTask))
61   Вызывает TasksByPrioritySecondary.Empty()
64 Вызывает TasksByPriority.Empty()
65 Записывает в PriorityIndexLock значение INDEX_NONE
```

<a id="sym-196828"></a>

## FGLTFTaskBuilder::ScheduleSlowTask

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFTaskBuilder.cpp, строка 68 · function

```
bool FGLTFTaskBuilder::ScheduleSlowTask(TUniquePtr<FGLTFDelayedTask> Task)
```

AST · строки 68–93

```
70 Объявляет — const EGLTFTaskPriority Priority = Task->Priority;
71 Если (static_cast<int32>(Priority) >= static_cast<int32>(EGLTFTaskPriority::MAX))
73   Вызывает checkNoEntry()
74   Возвращает false
77 Если (static_cast<int32>(Priority) <= PriorityIndexLock)
79   Вызывает checkNoEntry()
80   Возвращает false
83 Если (PriorityIndexLock == INDEX_NONE)
85   Вызывает TasksByPriority.FindOrAdd(Priority).Add(MoveTemp(Task))
87 Иначе
89   Вызывает TasksByPrioritySecondary.FindOrAdd(Priority).Add(MoveTemp(Task))
92 Возвращает true
```

<a id="sym-196829"></a>

## FGLTFTaskBuilder::GetPriorityMessageFormat

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Builders/GLTFTaskBuilder.cpp, строка 95 · function

```
FText FGLTFTaskBuilder::GetPriorityMessageFormat(EGLTFTaskPriority Priority)
```

AST · строки 95–107

```
97 Выбор ветви — switch (Priority)
99   Ветка EGLTFTaskPriority::Animation
99     Возвращает NSLOCTEXT("GLTFExporter", "AnimationTaskMessage", "Animation(s): {0}")
100   Ветка EGLTFTaskPriority::Mesh
100     Возвращает NSLOCTEXT("GLTFExporter", "MeshTaskMessage", "Mesh(es): {0}")
101   Ветка EGLTFTaskPriority::Material
101     Возвращает NSLOCTEXT("GLTFExporter", "MaterialTaskMessage", "Material(s): {0}")
102   Ветка EGLTFTaskPriority::Texture
102     Возвращает NSLOCTEXT("GLTFExporter", "TextureTaskMessage", "Texture(s): {0}")
103   Ветка default
104     Вызывает checkNoEntry()
105     Возвращает {}
```

<a id="sym-196830"></a>

## __anon26b8f1f00111::TGLTFVertexNormalUtilities::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 17 · function

```
DestinationType __anon26b8f1f00111::TGLTFVertexNormalUtilities::Convert(const SourceType & Normal)
```

Возвращает результат FGLTFCoreUtilities::ConvertNormal с аргументами Normal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает FGLTFCoreUtilities::ConvertNormal(Normal)
```

<a id="sym-196831"></a>

## __anon26b8f1f00111::TGLTFVertexNormalUtilities::ConvertDelta

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 22 · function

```
DestinationType __anon26b8f1f00111::TGLTFVertexNormalUtilities::ConvertDelta(const SourceType & NormalDelta)
```

Возвращает результат FGLTFCoreUtilities::ConvertNormalDelta с аргументами NormalDelta. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает FGLTFCoreUtilities::ConvertNormalDelta(NormalDelta)
```

<a id="sym-196832"></a>

## __anon26b8f1f00111::TGLTFVertexNormalUtilities::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 31 · function

```
FGLTFVector3 __anon26b8f1f00111::TGLTFVertexNormalUtilities::Convert(const SourceType & Normal)
```

AST · строки 31–34

```
33 Возвращает FGLTFCoreUtilities::ConvertNormal(Normal.ToFVector3f())
```

<a id="sym-196833"></a>

## __anon26b8f1f00111::TGLTFVertexNormalUtilities::ConvertDelta

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 36 · function

```
FGLTFVector3 __anon26b8f1f00111::TGLTFVertexNormalUtilities::ConvertDelta(const SourceType & NormalDelta)
```

AST · строки 36–39

```
38 Возвращает FGLTFCoreUtilities::ConvertNormalDelta(NormalDelta.ToFVector3f())
```

<a id="sym-196834"></a>

## __anon26b8f1f00111::TGLTFVertexTangentUtilities::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 45 · function

```
DestinationType __anon26b8f1f00111::TGLTFVertexTangentUtilities::Convert(const SourceType & TangentX,const SourceType & TangentZ)
```

Возвращает результат FGLTFCoreUtilities::ConvertTangent с аргументами TangentX, TangentZ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает FGLTFCoreUtilities::ConvertTangent(TangentX, TangentZ)
```

<a id="sym-196835"></a>

## __anon26b8f1f00111::TGLTFVertexTangentUtilities::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 54 · function

```
FGLTFVector4 __anon26b8f1f00111::TGLTFVertexTangentUtilities::Convert(const SourceType & TangentX,const SourceType & TangentZ)
```

AST · строки 54–57

```
56 Возвращает FGLTFCoreUtilities::ConvertTangent(TangentX.ToFVector3f(), TangentZ.ToFVector4f())
```

<a id="sym-196836"></a>

## __anon26b8f1f00111::ConvertIndexBuffer

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 61 · function

```
FGLTFJsonAccessor * __anon26b8f1f00111::ConvertIndexBuffer(const TArray<IndexBufferType> & IndexBuffer,FGLTFConvertBuilder & Builder)
```

AST · строки 61–84

```
63 Объявляет — const uint32 IndexCount = IndexBuffer.Num();
64 Если (IndexCount == 0)
66   Возвращает nullptr
69 Объявляет — TArray<IndexType> Indices;
70 Вызывает Indices.AddUninitialized(IndexCount)
72 Цикл — for (uint32 Index = 0; Index < IndexCount; ++Index)
74   Записывает в Indices[Index] значение static_cast<IndexType>(IndexBuffer[Index])
77 Объявляет — FGLTFJsonAccessor* JsonAccessor = Builder.AddAccessor();
78 Записывает в JsonAccessor->BufferView значение Builder.AddBufferView(Indices, EGLTFJsonBufferTarget::ElementArrayBuffer, sizeof(IndexType))
79 Записывает в JsonAccessor->ComponentType значение FGLTFCoreUtilities::GetComponentType<IndexType>()
80 Записывает в JsonAccessor->Count значение IndexCount
81 Записывает в JsonAccessor->Type значение EGLTFJsonAccessorType::Scalar
83 Возвращает JsonAccessor
```

<a id="sym-196837"></a>

## __anon26b8f1f00111::ConvertToAccessor

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 87 · function

```
FGLTFJsonAccessor * __anon26b8f1f00111::ConvertToAccessor(FGLTFConvertBuilder & Builder,ContainerClass & Container,bool bNormalized=false)
```

AST · строки 87–102

```
89 Если (Container.Num() == 0)
91   Возвращает nullptr
94 Объявляет — FGLTFJsonAccessor* JsonAccessor = Builder.AddAccessor();
95 Записывает в JsonAccessor->BufferView значение Builder.AddBufferView(Container, EGLTFJsonBufferTarget::ArrayBuffer)
96 Записывает в JsonAccessor->ComponentType значение FGLTFCoreUtilities::GetComponentType<ComponentType>()
97 Записывает в JsonAccessor->Count значение Container.Num()
98 Записывает в JsonAccessor->Type значение AccessorType
99 Записывает в JsonAccessor->bNormalized значение bNormalized
101 Возвращает JsonAccessor
```

<a id="sym-196838"></a>

## FGLTFPositionBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 105 · function

```
FGLTFJsonAccessor * FGLTFPositionBufferConverter::Convert(const FGLTFMeshSection * MeshSection,const FPositionVertexBuffer * VertexBuffer)
```

AST · строки 105–174

```
107 Если (VertexBuffer == nullptr || VertexBuffer->GetNumVertices() == 0)
109   Возвращает nullptr
112 Объявляет — const TUniquePtr<IGLTFBufferAdapter> SourceBuffer = IGLTFBufferAdapter::GetPositions(VertexBuffer);
113 Объявляет — const uint8* SourceData = SourceBuffer->GetData();
115 Если (SourceData == nullptr)
118   Возвращает nullptr
121 Объявляет — const TArray<uint32>& IndexMap = MeshSection->IndexMap;
122 Объявляет — const uint32 VertexCount = IndexMap.Num() > 0 ? IndexMap.Num() : VertexBuffer->GetNumVertices();
123 Объявляет — const uint32 Stride = VertexBuffer->GetStride();
125 Объявляет — TArray<FGLTFVector3> Positions;
126 Вызывает Positions.AddUninitialized(VertexCount)
128 Если (IndexMap.Num() > 0)
130   Цикл — for (uint32 VertexIndex = 0; VertexIndex < VertexCount; ++VertexIndex)
132     Объявляет — const uint32 MappedVertexIndex = IndexMap[VertexIndex];
133     Объявляет — const FVector3f& Position = *reinterpret_cast<const FVector3f*>(SourceData + Stride * MappedVertexIndex);
134     Записывает в Positions[VertexIndex] значение FGLTFCoreUtilities::ConvertPosition(Position, Builder.ExportOptions->ExportUniformScale)
137 Иначе
139   Цикл — for (uint32 VertexIndex = 0; VertexIndex < VertexCount; ++VertexIndex)
141     Объявляет — const FVector3f& Position = *reinterpret_cast<const FVector3f*>(SourceData + Stride * VertexIndex);
142     Записывает в Positions[VertexIndex] значение FGLTFCoreUtilities::ConvertPosition(Position, Builder.ExportOptions->ExportUniformScale)
146 Объявляет — FGLTFJsonAccessor* JsonAccessor = Builder.AddAccessor();
147 Записывает в JsonAccessor->BufferView значение Builder.AddBufferView(Positions, EGLTFJsonBufferTarget::ArrayBuffer)
148 Записывает в JsonAccessor->ComponentType значение EGLTFJsonComponentType::Float
149 Записывает в JsonAccessor->Count значение VertexCount
150 Записывает в JsonAccessor->Type значение EGLTFJsonAccessorType::Vec3
152 Если (VertexCount > 0)
154   Записывает в JsonAccessor->MinMaxLength значение 3
156   Цикл — for (int32 ComponentIndex = 0; ComponentIndex < JsonAccessor->MinMaxLength; ComponentIndex++)
158     Записывает в JsonAccessor->Min[ComponentIndex] значение Positions[0].Components[ComponentIndex]
159     Записывает в JsonAccessor->Max[ComponentIndex] значение Positions[0].Components[ComponentIndex]
162   Цикл — for (uint32 VertexIndex = 1; VertexIndex < VertexCount; ++VertexIndex)
164     Объявляет — const FGLTFVector3& Position = Positions[VertexIndex];
165     Цикл — for (int32 ComponentIndex = 0; ComponentIndex < JsonAccessor->MinMaxLength; ComponentIndex++)
167       Записывает в JsonAccessor->Min[ComponentIndex] значение FMath::Min(JsonAccessor->Min[ComponentIndex], Position.Components[ComponentIndex])
168       Записывает в JsonAccessor->Max[ComponentIndex] значение FMath::Max(JsonAccessor->Max[ComponentIndex], Position.Components[ComponentIndex])
173 Возвращает JsonAccessor
```

<a id="sym-196839"></a>

## FGLTFPositionDeltaBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 176 · function

```
FGLTFJsonAccessor * FGLTFPositionDeltaBufferConverter::Convert(const FGLTFMeshSection * MeshSection,const TMap<uint32,FVector3f> * TargetPositionDeltas)
```

AST · строки 176–240

```
178 Если (!TargetPositionDeltas)
180   Возвращает nullptr
183 Объявляет — const TArray<uint32>& IndexMap = MeshSection->IndexMap;
184 Объявляет — const uint32 VertexCount = IndexMap.Num() > 0 ? IndexMap.Num() : TargetPositionDeltas->Num();
186 Объявляет — TArray<FGLTFVector3> Positions;
187 Вызывает Positions.AddUninitialized(VertexCount)
189 Если (IndexMap.Num() > 0)
191   Цикл — for (uint32 VertexIndex = 0; VertexIndex < VertexCount; ++VertexIndex)
193     Объявляет — const uint32 MappedVertexIndex = IndexMap[VertexIndex];
194     Объявляет — const FVector3f* Delta = TargetPositionDeltas->Find(MappedVertexIndex);
195     Объявляет — FVector3f Position = Delta ? *Delta : FVector3f();
197     Записывает в Positions[VertexIndex] значение FGLTFCoreUtilities::ConvertPosition(Position, Builder.ExportOptions->ExportUniformScale)
200 Иначе
202   Цикл — for (uint32 VertexIndex = 0; VertexIndex < VertexCount; ++VertexIndex)
204     Объявляет — const FVector3f* Delta = TargetPositionDeltas->Find(VertexIndex);
205     Объявляет — FVector3f Position = Delta ? *Delta : FVector3f();
207     Записывает в Positions[VertexIndex] значение FGLTFCoreUtilities::ConvertPosition(Position, Builder.ExportOptions->ExportUniformScale)
211 Объявляет — FGLTFJsonAccessor* JsonAccessor = Builder.AddAccessor();
212 Записывает в JsonAccessor->BufferView значение Builder.AddBufferView(Positions, EGLTFJsonBufferTarget::ArrayBuffer)
213 Записывает в JsonAccessor->ComponentType значение EGLTFJsonComponentType::Float
214 Записывает в JsonAccessor->Count значение VertexCount
215 Записывает в JsonAccessor->Type значение EGLTFJsonAccessorType::Vec3
217 Если (VertexCount > 0)
220   Записывает в JsonAccessor->MinMaxLength значение 3
222   Цикл — for (int32 ComponentIndex = 0; ComponentIndex < JsonAccessor->MinMaxLength; ComponentIndex++)
224     Записывает в JsonAccessor->Min[ComponentIndex] значение Positions[0].Components[ComponentIndex]
225     Записывает в JsonAccessor->Max[ComponentIndex] значение Positions[0].Components[ComponentIndex]
228   Цикл — for (uint32 VertexIndex = 1; VertexIndex < VertexCount; ++VertexIndex)
230     Объявляет — const FGLTFVector3& Position = Positions[VertexIndex];
231     Цикл — for (int32 ComponentIndex = 0; ComponentIndex < JsonAccessor->MinMaxLength; ComponentIndex++)
233       Записывает в JsonAccessor->Min[ComponentIndex] значение FMath::Min(JsonAccessor->Min[ComponentIndex], Position.Components[ComponentIndex])
234       Записывает в JsonAccessor->Max[ComponentIndex] значение FMath::Max(JsonAccessor->Max[ComponentIndex], Position.Components[ComponentIndex])
239 Возвращает JsonAccessor
```

<a id="sym-196840"></a>

## FGLTFColorBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 242 · function

```
FGLTFJsonAccessor * FGLTFColorBufferConverter::Convert(const FGLTFMeshSection * MeshSection,const FColorVertexBuffer * VertexColorBufferBuffer)
```

AST · строки 242–293

```
244 Если (VertexColorBufferBuffer == nullptr || VertexColorBufferBuffer->GetNumVertices() == 0)
246   Возвращает nullptr
249 Объявляет — const TUniquePtr<IGLTFBufferAdapter> SourceBuffer = IGLTFBufferAdapter::GetColors(VertexColorBufferBuffer);
250 Объявляет — const uint8* SourceData = SourceBuffer->GetData();
252 Если (SourceData == nullptr)
255   Возвращает nullptr
258 Объявляет — const TArray<uint32>& IndexMap = MeshSection->IndexMap;
259 Объявляет — const uint32 VertexCount = IndexMap.Num() > 0 ? IndexMap.Num() : VertexColorBufferBuffer->GetNumVertices();
260 Объявляет — const uint32 Stride = VertexColorBufferBuffer->GetStride();
262 Объявляет — TArray<FGLTFUInt8Color4> Colors;
263 Вызывает Colors.AddUninitialized(VertexCount)
265 Если (IndexMap.Num() > 0)
267   Цикл — for (uint32 VertexIndex = 0; VertexIndex < VertexCount; ++VertexIndex)
269     Объявляет — const uint32 MappedVertexIndex = IndexMap[VertexIndex];
270     Объявляет — const FColor& Color = *reinterpret_cast<const FColor*>(SourceData + Stride * MappedVertexIndex);
271     Записывает в Colors[VertexIndex] значение FGLTFCoreUtilities::ConvertColor(Color)
274 Иначе
276   Цикл — for (uint32 VertexIndex = 0; VertexIndex < VertexCount; ++VertexIndex)
278     Объявляет — const FColor& Color = *reinterpret_cast<const FColor*>(SourceData + Stride * VertexIndex);
279     Записывает в Colors[VertexIndex] значение FGLTFCoreUtilities::ConvertColor(Color)
285 Объявляет — FGLTFJsonAccessor* JsonAccessor = Builder.AddAccessor();
286 Записывает в JsonAccessor->BufferView значение Builder.AddBufferView(Colors, EGLTFJsonBufferTarget::ArrayBuffer)
287 Записывает в JsonAccessor->ComponentType значение EGLTFJsonComponentType::UInt8
288 Записывает в JsonAccessor->Count значение VertexCount
289 Записывает в JsonAccessor->Type значение EGLTFJsonAccessorType::Vec4
290 Записывает в JsonAccessor->bNormalized значение true
292 Возвращает JsonAccessor
```

<a id="sym-196841"></a>

## FGLTFNormalBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 295 · function

```
FGLTFJsonAccessor * FGLTFNormalBufferConverter::Convert(const FGLTFMeshSection * MeshSection,const FStaticMeshVertexBuffer * VertexBuffer)
```

AST · строки 295–350

```
297 Если (VertexBuffer == nullptr || VertexBuffer->GetNumVertices() == 0)
299   Возвращает nullptr
302 Объявляет — const TUniquePtr<IGLTFBufferAdapter> SourceBuffer = IGLTFBufferAdapter::GetTangents(VertexBuffer);
303 Объявляет — const uint8* SourceData = SourceBuffer->GetData();
305 Если (SourceData == nullptr)
308   Возвращает nullptr
311 Объявляет — FGLTFJsonBufferView* BufferView;
312 Объявляет — EGLTFJsonComponentType ComponentType;
314 Объявляет — const bool bMeshQuantization = Builder.ExportOptions->bUseMeshQuantization;
315 Объявляет — const bool bHighPrecision = VertexBuffer->GetUseHighPrecisionTangentBasis();
317 Если (bMeshQuantization)
319   Вызывает Builder.AddExtension(EGLTFJsonExtension::KHR_MeshQuantization, true)
321   Если (bHighPrecision)
323     Записывает в ComponentType значение EGLTFJsonComponentType::Int16
324     Записывает в BufferView значение ConvertBufferView<FGLTFInt16Vector4, FPackedRGBA16N>(MeshSection, SourceData)
325     Записывает в BufferView->ByteStride значение sizeof(FGLTFInt16Vector4)
327   Иначе
329     Записывает в ComponentType значение EGLTFJsonComponentType::Int8
330     Записывает в BufferView значение ConvertBufferView<FGLTFInt8Vector4, FPackedNormal>(MeshSection, SourceData)
331     Записывает в BufferView->ByteStride значение sizeof(FGLTFInt8Vector4)
334 Иначе
336   Записывает в ComponentType значение EGLTFJsonComponentType::Float
337   Записывает в BufferView значение bHighPrecision ? ConvertBufferView<FGLTFVector3, FPackedRGBA16N>(MeshSection, SourceData) : ConvertBufferView<FGLTFVector3, FPackedNormal>(MeshSection, SourceData)
342 Объявляет — FGLTFJsonAccessor* JsonAccessor = Builder.AddAccessor();
343 Записывает в JsonAccessor->BufferView значение BufferView
344 Записывает в JsonAccessor->ComponentType значение ComponentType
345 Записывает в JsonAccessor->Count значение MeshSection->IndexMap.Num()
346 Записывает в JsonAccessor->Type значение EGLTFJsonAccessorType::Vec3
347 Записывает в JsonAccessor->bNormalized значение bMeshQuantization
349 Возвращает JsonAccessor
```

<a id="sym-196842"></a>

## FGLTFNormalBufferConverter::ConvertBufferView

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 353 · function

```
FGLTFJsonBufferView * FGLTFNormalBufferConverter::ConvertBufferView(const FGLTFMeshSection * MeshSection,const void * SourceData)
```

AST · строки 353–372

```
355 Объявляет — const TArray<uint32>& IndexMap = MeshSection->IndexMap;
356 Объявляет — const uint32 VertexCount = IndexMap.Num();
358 Операция — typedef TStaticMeshVertexTangentDatum<SourceType> TangentDatumType;
359 Объявляет — const TangentDatumType* TangentData = static_cast<const TangentDatumType*>(SourceData);
361 Объявляет — TArray<DestinationType> Normals;
362 Вызывает Normals.SetNumZeroed(VertexCount)
364 Цикл — for (uint32 VertexIndex = 0; VertexIndex < VertexCount; ++VertexIndex)
366   Объявляет — const uint32 MappedVertexIndex = IndexMap[VertexIndex];
367   Объявляет — const TangentDatumType& TangentDatum = TangentData[MappedVertexIndex];
368   Записывает в Normals[VertexIndex] значение TGLTFVertexNormalUtilities<DestinationType, SourceType>::Convert(TangentDatum.TangentZ)
371 Возвращает Builder.AddBufferView(Normals, EGLTFJsonBufferTarget::ArrayBuffer)
```

<a id="sym-196843"></a>

## FGLTFNormalDeltaBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 375 · function

```
FGLTFJsonAccessor * FGLTFNormalDeltaBufferConverter::Convert(const FGLTFMeshSection * MeshSection,const TMap<uint32,FVector3f> * TargetNormalDeltas,bool bHighPrecision)
```

AST · строки 375–414

```
377 Объявляет — FGLTFJsonBufferView* BufferView;
378 Объявляет — EGLTFJsonComponentType ComponentType;
380 Объявляет — const bool bMeshQuantization = Builder.ExportOptions->bUseMeshQuantization;
381 Если (bMeshQuantization)
383   Вызывает Builder.AddExtension(EGLTFJsonExtension::KHR_MeshQuantization, true)
385   Если (bHighPrecision)
387     Записывает в ComponentType значение EGLTFJsonComponentType::Int16
388     Записывает в BufferView значение ConvertBufferView<FGLTFInt16Vector4, FPackedRGBA16N>(MeshSection, TargetNormalDeltas)
389     Записывает в BufferView->ByteStride значение sizeof(FGLTFInt16Vector4)
391   Иначе
393     Записывает в ComponentType значение EGLTFJsonComponentType::Int8
394     Записывает в BufferView значение ConvertBufferView<FGLTFInt8Vector4, FPackedNormal>(MeshSection, TargetNormalDeltas)
395     Записывает в BufferView->ByteStride значение sizeof(FGLTFInt8Vector4)
398 Иначе
400   Записывает в ComponentType значение EGLTFJsonComponentType::Float
401   Записывает в BufferView значение bHighPrecision ? ConvertBufferView<FGLTFVector3, FPackedRGBA16N>(MeshSection, TargetNormalDeltas) : ConvertBufferView<FGLTFVector3, FPackedNormal>(MeshSection, TargetNormalDeltas)
406 Объявляет — FGLTFJsonAccessor* JsonAccessor = Builder.AddAccessor();
407 Записывает в JsonAccessor->BufferView значение BufferView
408 Записывает в JsonAccessor->ComponentType значение ComponentType
409 Записывает в JsonAccessor->Count значение MeshSection->IndexMap.Num()
410 Записывает в JsonAccessor->Type значение EGLTFJsonAccessorType::Vec3
411 Записывает в JsonAccessor->bNormalized значение bMeshQuantization
413 Возвращает JsonAccessor
```

<a id="sym-196844"></a>

## FGLTFNormalDeltaBufferConverter::ConvertBufferView

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 417 · function

```
FGLTFJsonBufferView * FGLTFNormalDeltaBufferConverter::ConvertBufferView(const FGLTFMeshSection * MeshSection,const TMap<uint32,FVector3f> * TargetNormalDeltas)
```

AST · строки 417–440

```
419 Объявляет — const TArray<uint32>& IndexMap = MeshSection->IndexMap;
420 Объявляет — const uint32 VertexCount = IndexMap.Num();
422 Объявляет — TArray<DestinationType> Normals;
423 Вызывает Normals.SetNumZeroed(VertexCount)
425 Если (TargetNormalDeltas && TargetNormalDeltas->Num())
427   Цикл — for (uint32 VertexIndex = 0; VertexIndex < VertexCount; ++VertexIndex)
429     Объявляет — const uint32 MappedVertexIndex = IndexMap[VertexIndex];
431     Объявляет — const FVector3f* TargetNormalDelta = TargetNormalDeltas->Find(MappedVertexIndex);
432     Если (TargetNormalDelta)
434       Записывает в Normals[VertexIndex] значение TGLTFVertexNormalUtilities<DestinationType, SourceType>::ConvertDelta(*TargetNormalDelta)
439 Возвращает Builder.AddBufferView(Normals, EGLTFJsonBufferTarget::ArrayBuffer)
```

<a id="sym-196845"></a>

## FGLTFTangentBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 442 · function

```
FGLTFJsonAccessor * FGLTFTangentBufferConverter::Convert(const FGLTFMeshSection * MeshSection,const FStaticMeshVertexBuffer * VertexBuffer)
```

AST · строки 442–495

```
444 Если (VertexBuffer == nullptr || VertexBuffer->GetNumVertices() == 0)
446   Возвращает nullptr
449 Объявляет — const TUniquePtr<IGLTFBufferAdapter> SourceBuffer = IGLTFBufferAdapter::GetTangents(VertexBuffer);
450 Объявляет — const uint8* SourceData = SourceBuffer->GetData();
452 Если (SourceData == nullptr)
455   Возвращает nullptr
458 Объявляет — FGLTFJsonBufferView* BufferView;
459 Объявляет — EGLTFJsonComponentType ComponentType;
461 Объявляет — const bool bMeshQuantization = Builder.ExportOptions->bUseMeshQuantization;
462 Объявляет — const bool bHighPrecision = VertexBuffer->GetUseHighPrecisionTangentBasis();
464 Если (bMeshQuantization)
466   Вызывает Builder.AddExtension(EGLTFJsonExtension::KHR_MeshQuantization, true)
468   Если (bHighPrecision)
470     Записывает в ComponentType значение EGLTFJsonComponentType::Int16
471     Записывает в BufferView значение ConvertBufferView<FGLTFInt16Vector4, FPackedRGBA16N>(MeshSection, SourceData)
473   Иначе
475     Записывает в ComponentType значение EGLTFJsonComponentType::Int8
476     Записывает в BufferView значение ConvertBufferView<FGLTFInt8Vector4, FPackedNormal>(MeshSection, SourceData)
479 Иначе
481   Записывает в ComponentType значение EGLTFJsonComponentType::Float
482   Записывает в BufferView значение bHighPrecision ? ConvertBufferView<FGLTFVector4, FPackedRGBA16N>(MeshSection, SourceData) : ConvertBufferView<FGLTFVector4, FPackedNormal>(MeshSection, SourceData)
487 Объявляет — FGLTFJsonAccessor* JsonAccessor = Builder.AddAccessor();
488 Записывает в JsonAccessor->BufferView значение BufferView
489 Записывает в JsonAccessor->ComponentType значение ComponentType
490 Записывает в JsonAccessor->Count значение MeshSection->IndexMap.Num()
491 Записывает в JsonAccessor->Type значение EGLTFJsonAccessorType::Vec4
492 Записывает в JsonAccessor->bNormalized значение bMeshQuantization
494 Возвращает JsonAccessor
```

<a id="sym-196846"></a>

## FGLTFTangentBufferConverter::ConvertBufferView

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 498 · function

```
FGLTFJsonBufferView * FGLTFTangentBufferConverter::ConvertBufferView(const FGLTFMeshSection * MeshSection,const void * SourceData)
```

AST · строки 498–517

```
500 Объявляет — const TArray<uint32>& IndexMap = MeshSection->IndexMap;
501 Объявляет — const uint32 VertexCount = IndexMap.Num();
503 Операция — typedef TStaticMeshVertexTangentDatum<SourceType> TangentDatumType;
504 Объявляет — const TangentDatumType* VertexData = static_cast<const TangentDatumType*>(SourceData);
506 Объявляет — TArray<DestinationType> Tangents;
507 Вызывает Tangents.AddUninitialized(VertexCount)
509 Цикл — for (uint32 VertexIndex = 0; VertexIndex < VertexCount; ++VertexIndex)
511   Объявляет — const uint32 MappedVertexIndex = IndexMap[VertexIndex];
512   Объявляет — const TangentDatumType& TangentDatum = VertexData[MappedVertexIndex];
513   Записывает в Tangents[VertexIndex] значение TGLTFVertexTangentUtilities<DestinationType, SourceType>::Convert(TangentDatum.TangentX, TangentDatum.TangentZ)
516 Возвращает Builder.AddBufferView(Tangents, EGLTFJsonBufferTarget::ArrayBuffer)
```

<a id="sym-196847"></a>

## FGLTFUVBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 519 · function

```
FGLTFJsonAccessor * FGLTFUVBufferConverter::Convert(const FGLTFMeshSection * MeshSection,const FStaticMeshVertexBuffer * VertexBuffer,uint32 UVIndex)
```

AST · строки 519–547

```
521 Если (VertexBuffer == nullptr || VertexBuffer->GetNumVertices() == 0)
523   Возвращает nullptr
526 Объявляет — const uint32 UVCount = VertexBuffer->GetNumTexCoords();
527 Если (UVIndex >= UVCount)
530   Возвращает nullptr
535 Объявляет — const TUniquePtr<IGLTFBufferAdapter> SourceBuffer = IGLTFBufferAdapter::GetUVs(VertexBuffer);
536 Объявляет — const uint8* SourceData = SourceBuffer->GetData();
538 Если (SourceData == nullptr)
541   Возвращает nullptr
544 Возвращает VertexBuffer->GetUseFullPrecisionUVs() ? Convert<FVector2f>(MeshSection, VertexBuffer, UVIndex, SourceData) : Convert<FVector2DHalf>(MeshSection, VertexBuffer, UVIndex, SourceData)
```

<a id="sym-196848"></a>

## FGLTFUVBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 550 · function

```
FGLTFJsonAccessor * FGLTFUVBufferConverter::Convert(const FGLTFMeshSection * MeshSection,const FStaticMeshVertexBuffer * VertexBuffer,uint32 UVIndex,const uint8 * SourceData) const
```

AST · строки 550–569

```
552 Объявляет — const TArray<uint32>& IndexMap = MeshSection->IndexMap;
553 Объявляет — const uint32 VertexCount = IndexMap.Num();
555 Объявляет — TArray<FGLTFVector2> UVs;
556 Вызывает UVs.AddUninitialized(VertexCount)
558 Объявляет — const uint32 UVCount = VertexBuffer->GetNumTexCoords();
559 Объявляет — const SourceType* UVData = reinterpret_cast<const SourceType*>(SourceData);
561 Цикл — for (uint32 VertexIndex = 0; VertexIndex < VertexCount; ++VertexIndex)
563   Объявляет — const uint32 MappedVertexIndex = IndexMap[VertexIndex];
564   Объявляет — const SourceType& UV = UVData[UVCount * MappedVertexIndex + UVIndex];
565   Записывает в UVs[VertexIndex] значение FGLTFCoreUtilities::ConvertUV(UV)
568 Возвращает ConvertToAccessor<float, EGLTFJsonAccessorType::Vec2>(Builder, UVs)
```

<a id="sym-196849"></a>

## FGLTFBoneIndexBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 571 · function

```
FGLTFJsonAccessor * FGLTFBoneIndexBufferConverter::Convert(const FGLTFMeshSection * MeshSection,const FSkinWeightVertexBuffer * VertexBuffer,uint32 InfluenceOffset)
```

AST · строки 571–590

```
573 Если (VertexBuffer == nullptr || VertexBuffer->GetNumVertices() == 0)
575   Возвращает nullptr
578 Объявляет — const TUniquePtr<IGLTFBufferAdapter> SourceBuffer = IGLTFBufferAdapter::GetInfluences(VertexBuffer);
579 Объявляет — const uint8* SourceData = SourceBuffer->GetData();
581 Если (SourceData == nullptr)
584   Возвращает nullptr
587 Возвращает MeshSection->MaxBoneIndex > UINT8_MAX ? Convert<uint16>(MeshSection, VertexBuffer, InfluenceOffset, SourceData) : Convert<uint8>(MeshSection, VertexBuffer, InfluenceOffset, SourceData)
```

<a id="sym-196850"></a>

## FGLTFBoneIndexBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 593 · function

```
FGLTFJsonAccessor * FGLTFBoneIndexBufferConverter::Convert(const FGLTFMeshSection * MeshSection,const FSkinWeightVertexBuffer * VertexBuffer,uint32 InfluenceOffset,const uint8 * SourceData) const
```

AST · строки 593–598

```
595 Возвращает VertexBuffer->Use16BitBoneIndex() ? Convert<DestinationType, uint16>(MeshSection, VertexBuffer, InfluenceOffset, SourceData) : Convert<DestinationType, uint8>(MeshSection, VertexBuffer, InfluenceOffset, SourceData)
```

<a id="sym-196851"></a>

## FGLTFBoneIndexBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 601 · function

```
FGLTFJsonAccessor * FGLTFBoneIndexBufferConverter::Convert(const FGLTFMeshSection * MeshSection,const FSkinWeightVertexBuffer * VertexBuffer,uint32 InfluenceOffset,const uint8 * SourceData) const
```

AST · строки 601–628

```
603 Если (VertexBuffer->GetVariableBonesPerVertex())
605   Объявляет — const TUniquePtr<IGLTFBufferAdapter> LookupBuffer = IGLTFBufferAdapter::GetLookups(VertexBuffer);
606   Объявляет — const uint32* LookupData = reinterpret_cast<const uint32*>(LookupBuffer->GetData());
608   Если (LookupData == nullptr)
611     Возвращает nullptr
614   Возвращает Convert<DestinationType, SourceType>(MeshSection, VertexBuffer, InfluenceOffset, SourceData, [LookupData](uint32 VertexIndex, uint32& VertexDataOffset, uint32& VertexInfluenceCount) { const uint32 Value = LookupData[VertexIndex]; VertexDataOffset = Value >> 8; VertexInfluenceCount = Value & 0xff; })
622 Объявляет — const uint32 MaxBoneInfluences = VertexBuffer->GetMaxBoneInfluences();
623 Возвращает Convert<DestinationType, SourceType>(MeshSection, VertexBuffer, InfluenceOffset, SourceData, [MaxBoneInfluences](uint32 VertexIndex, uint32& VertexDataOffset, uint32& VertexInfluenceCount) { VertexDataOffset = (sizeof(SourceType) + sizeof(uint8)) * MaxBoneInfluences * VertexIndex; VertexInfluenceCount = MaxBoneInfluences; })
```

<a id="sym-196852"></a>

## FGLTFBoneIndexBufferConverter::Convert::__anon26b8f1f00202

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 615 · function

```
FGLTFBoneIndexBufferConverter::Convert::__anon26b8f1f00202(uint32 VertexIndex, uint32& VertexDataOffset, uint32& VertexInfluenceCount)
```

Лямбда AST · строки 615–619

```
614 Захват лямбды — [LookupData]
616 Объявляет — const uint32 Value = LookupData[VertexIndex];
617 Записывает в VertexDataOffset значение Value >> 8
618 Записывает в VertexInfluenceCount значение Value & 0xff
```

<a id="sym-196853"></a>

## FGLTFBoneIndexBufferConverter::Convert::__anon26b8f1f00302

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 624 · function

```
FGLTFBoneIndexBufferConverter::Convert::__anon26b8f1f00302(uint32 VertexIndex, uint32& VertexDataOffset, uint32& VertexInfluenceCount)
```

Лямбда AST · строки 624–627

```
623 Захват лямбды — [MaxBoneInfluences]
625 Записывает в VertexDataOffset значение (sizeof(SourceType) + sizeof(uint8)) * MaxBoneInfluences * VertexIndex
626 Записывает в VertexInfluenceCount значение MaxBoneInfluences
```

<a id="sym-196854"></a>

## FGLTFBoneIndexBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 631 · function

```
FGLTFJsonAccessor * FGLTFBoneIndexBufferConverter::Convert(const FGLTFMeshSection * MeshSection,const FSkinWeightVertexBuffer * VertexBuffer,uint32 InfluenceOffset,const uint8 * SourceData,CallbackType GetVertexInfluenceOffsetCount) const
```

AST · строки 631–670

```
633 Объявляет — const TArray<uint32>& IndexMap = MeshSection->IndexMap;
634 Объявляет — const uint32 VertexCount = IndexMap.Num();
636 Операция — struct FVertexBoneIndices { DestinationType Index[4]; }
641 Объявляет — TArray<FVertexBoneIndices> BoneIndices;
642 Вызывает BoneIndices.AddUninitialized(VertexCount)
644 Цикл — for (uint32 VertexIndex = 0; VertexIndex < VertexCount; ++VertexIndex)
646   Объявляет — const TArray<FBoneIndexType>& BoneMap = MeshSection->BoneMaps[MeshSection->BoneMapLookup[VertexIndex]];
647   Объявляет — const uint32 MappedVertexIndex = IndexMap[VertexIndex];
648   Объявляет — FVertexBoneIndices& VertexBoneIndices = BoneIndices[VertexIndex];
650   Объявляет — uint32 VertexDataOffset;
651   Объявляет — uint32 VertexInfluenceCount;
652   Вызывает GetVertexInfluenceOffsetCount(MappedVertexIndex, VertexDataOffset, VertexInfluenceCount)
654   Объявляет — const SourceType* VertexBoneIndexData = reinterpret_cast<const SourceType*>(SourceData + VertexDataOffset);
655   Объявляет — const int32 InfluenceCount = FMath::Min(static_cast<int32>(VertexInfluenceCount - InfluenceOffset), 4);
657   Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < InfluenceCount; ++InfluenceIndex)
659     Объявляет — const uint32 UnmappedBoneIndex = VertexBoneIndexData[InfluenceOffset + InfluenceIndex];
660     Записывает в VertexBoneIndices.Index[InfluenceIndex] значение static_cast<DestinationType>(BoneMap[UnmappedBoneIndex])
663   Цикл — for (int32 InfluenceIndex = InfluenceCount; InfluenceIndex < 4; ++InfluenceIndex)
665     Записывает в VertexBoneIndices.Index[InfluenceIndex] значение 0
669 Возвращает ConvertToAccessor<DestinationType, EGLTFJsonAccessorType::Vec4>(Builder, BoneIndices)
```

<a id="sym-196855"></a>

## FGLTFBoneWeightBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 672 · function

```
FGLTFJsonAccessor * FGLTFBoneWeightBufferConverter::Convert(const FGLTFMeshSection * MeshSection,const FSkinWeightVertexBuffer * VertexBuffer,uint32 InfluenceOffset)
```

AST · строки 672–691

```
674 Если (VertexBuffer == nullptr || VertexBuffer->GetNumVertices() == 0)
676   Возвращает nullptr
679 Объявляет — const TUniquePtr<IGLTFBufferAdapter> SourceBuffer = IGLTFBufferAdapter::GetInfluences(VertexBuffer);
680 Объявляет — const uint8* SourceData = SourceBuffer->GetData();
682 Если (SourceData == nullptr)
685   Возвращает nullptr
688 Возвращает MeshSection->MaxBoneIndex > UINT8_MAX ? Convert<uint16>(MeshSection, VertexBuffer, InfluenceOffset, SourceData) : Convert<uint8>(MeshSection, VertexBuffer, InfluenceOffset, SourceData)
```

<a id="sym-196856"></a>

## FGLTFBoneWeightBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 694 · function

```
FGLTFJsonAccessor * FGLTFBoneWeightBufferConverter::Convert(const FGLTFMeshSection * MeshSection,const FSkinWeightVertexBuffer * VertexBuffer,uint32 InfluenceOffset,const uint8 * SourceData) const
```

AST · строки 694–721

```
696 Если (VertexBuffer->GetVariableBonesPerVertex())
698   Объявляет — const TUniquePtr<IGLTFBufferAdapter> LookupBuffer = IGLTFBufferAdapter::GetLookups(VertexBuffer);
699   Объявляет — const uint32* LookupData = reinterpret_cast<const uint32*>(LookupBuffer->GetData());
701   Если (LookupData == nullptr)
704     Возвращает nullptr
707   Возвращает Convert<BoneIndexType>(MeshSection, VertexBuffer, InfluenceOffset, SourceData, [LookupData](uint32 VertexIndex, uint32& VertexDataOffset, uint32& VertexInfluenceCount) { const uint32 Value = LookupData[VertexIndex]; VertexDataOffset = Value >> 8; VertexInfluenceCount = Value & 0xff; })
715 Объявляет — const uint32 MaxBoneInfluences = VertexBuffer->GetMaxBoneInfluences();
716 Возвращает Convert<BoneIndexType>(MeshSection, VertexBuffer, InfluenceOffset, SourceData, [MaxBoneInfluences](uint32 VertexIndex, uint32& VertexDataOffset, uint32& VertexInfluenceCount) { VertexDataOffset = (sizeof(BoneIndexType) + sizeof(uint8)) * MaxBoneInfluences * VertexIndex; VertexInfluenceCount = MaxBoneInfluences; })
```

<a id="sym-196857"></a>

## FGLTFBoneWeightBufferConverter::Convert::__anon26b8f1f00402

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 708 · function

```
FGLTFBoneWeightBufferConverter::Convert::__anon26b8f1f00402(uint32 VertexIndex, uint32& VertexDataOffset, uint32& VertexInfluenceCount)
```

Лямбда AST · строки 708–712

```
707 Захват лямбды — [LookupData]
709 Объявляет — const uint32 Value = LookupData[VertexIndex];
710 Записывает в VertexDataOffset значение Value >> 8
711 Записывает в VertexInfluenceCount значение Value & 0xff
```

<a id="sym-196858"></a>

## FGLTFBoneWeightBufferConverter::Convert::__anon26b8f1f00502

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 717 · function

```
FGLTFBoneWeightBufferConverter::Convert::__anon26b8f1f00502(uint32 VertexIndex, uint32& VertexDataOffset, uint32& VertexInfluenceCount)
```

Лямбда AST · строки 717–720

```
716 Захват лямбды — [MaxBoneInfluences]
718 Записывает в VertexDataOffset значение (sizeof(BoneIndexType) + sizeof(uint8)) * MaxBoneInfluences * VertexIndex
719 Записывает в VertexInfluenceCount значение MaxBoneInfluences
```

<a id="sym-196859"></a>

## FGLTFBoneWeightBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 724 · function

```
FGLTFJsonAccessor * FGLTFBoneWeightBufferConverter::Convert(const FGLTFMeshSection * MeshSection,const FSkinWeightVertexBuffer * VertexBuffer,uint32 InfluenceOffset,const uint8 * SourceData,CallbackType GetVertexInfluenceOffsetCount) const
```

AST · строки 724–761

```
726 Объявляет — const TArray<uint32>& IndexMap = MeshSection->IndexMap;
727 Объявляет — const uint32 VertexCount = IndexMap.Num();
729 Операция — struct FVertexBoneWeights { uint8 Weights[4]; }
734 Объявляет — TArray<FVertexBoneWeights> BoneWeights;
735 Вызывает BoneWeights.AddUninitialized(VertexCount)
737 Цикл — for (uint32 VertexIndex = 0; VertexIndex < VertexCount; ++VertexIndex)
739   Объявляет — const uint32 MappedVertexIndex = IndexMap[VertexIndex];
740   Объявляет — FVertexBoneWeights& VertexBoneWeights = BoneWeights[VertexIndex];
742   Объявляет — uint32 VertexDataOffset;
743   Объявляет — uint32 VertexInfluenceCount;
744   Вызывает GetVertexInfluenceOffsetCount(MappedVertexIndex, VertexDataOffset, VertexInfluenceCount)
746   Объявляет — const uint8* VertexBoneWeightsData = SourceData + VertexDataOffset + sizeof(BoneIndexType) * VertexInfluenceCount;
747   Объявляет — const int32 InfluenceCount = FMath::Min(static_cast<int32>(VertexInfluenceCount - InfluenceOffset), 4);
749   Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < InfluenceCount; ++InfluenceIndex)
751     Записывает в VertexBoneWeights.Weights[InfluenceIndex] значение VertexBoneWeightsData[InfluenceOffset + InfluenceIndex]
754   Цикл — for (int32 InfluenceIndex = InfluenceCount; InfluenceIndex < 4; ++InfluenceIndex)
756     Записывает в VertexBoneWeights.Weights[InfluenceIndex] значение 0
760 Возвращает ConvertToAccessor<uint8, EGLTFJsonAccessorType::Vec4>(Builder, BoneWeights, true)
```

<a id="sym-196860"></a>

## FGLTFIndexBufferConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 763 · function

```
FGLTFJsonAccessor * FGLTFIndexBufferConverter::Convert(const FGLTFMeshSection * MeshSection)
```

AST · строки 763–780

```
765 Объявляет — const TArray<uint32>& IndexBuffer = MeshSection->IndexBuffer;
766 Объявляет — const uint32 MaxVertexIndex = MeshSection->IndexMap.Num() - 1;
769 Если (MaxVertexIndex < UINT8_MAX)
769   Возвращает ConvertIndexBuffer<uint8>(IndexBuffer, Builder)
770 Если (MaxVertexIndex < UINT16_MAX)
770   Возвращает ConvertIndexBuffer<uint16>(IndexBuffer, Builder)
771 Если (MaxVertexIndex == UINT32_MAX)
773   Вызывает Builder.LogWarning( FString::Printf(TEXT("Maximum value (%d) used in indices accessor for mesh %s, this may not be supported on some glTF viewers"), UINT32_MAX, *MeshSection->ToString() ))
779 Возвращает ConvertIndexBuffer<uint32>(IndexBuffer, Builder)
```

<a id="sym-196861"></a>

## FGLTFPositionBufferConverterRaw::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 783 · function

```
FGLTFJsonAccessor * FGLTFPositionBufferConverterRaw::Convert(FGLTFPositionArray VertexBuffer)
```

AST · строки 783–825

```
785 Объявляет — const uint32 VertexCount = VertexBuffer.Num();
787 Объявляет — TArray<FGLTFVector3> Positions;
788 Объявляет — FVector3f Min, Max;
790 Вызывает Positions.AddUninitialized(VertexCount)
792 Объявляет — const size_t MinMaxLength = 3;
793 Если (VertexCount > 0)
795   Записывает в Positions[0] значение FGLTFCoreUtilities::ConvertPosition(VertexBuffer[0], Builder.ExportOptions->ExportUniformScale)
797   Цикл — for (size_t ComponentIndex = 0; ComponentIndex < MinMaxLength; ComponentIndex++)
799     Записывает в Min[ComponentIndex] значение Positions[0].Components[ComponentIndex]
800     Записывает в Max[ComponentIndex] значение Positions[0].Components[ComponentIndex]
803   Цикл — for (uint32 PositionIndex = 1; PositionIndex < VertexCount; ++PositionIndex)
805     Записывает в Positions[PositionIndex] значение FGLTFCoreUtilities::ConvertPosition(VertexBuffer[PositionIndex], Builder.ExportOptions->ExportUniformScale)
807     Цикл — for (size_t ComponentIndex = 0; ComponentIndex < MinMaxLength; ComponentIndex++)
809       Записывает в Min[ComponentIndex] значение FMath::Min(Min[ComponentIndex], Positions[PositionIndex].Components[ComponentIndex])
810       Записывает в Max[ComponentIndex] значение FMath::Max(Max[ComponentIndex], Positions[PositionIndex].Components[ComponentIndex])
815 Объявляет — FGLTFJsonAccessor* JsonAccessor = ConvertToAccessor<float, EGLTFJsonAccessorType::Vec3>(Builder, Positions);
817 Записывает в JsonAccessor->MinMaxLength значение MinMaxLength
818 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < JsonAccessor->MinMaxLength; ComponentIndex++)
820   Записывает в JsonAccessor->Min[ComponentIndex] значение Min[ComponentIndex]
821   Записывает в JsonAccessor->Max[ComponentIndex] значение Max[ComponentIndex]
824 Возвращает JsonAccessor
```

<a id="sym-196862"></a>

## FGLTFIndexBufferConverterRaw::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 827 · function

```
FGLTFJsonAccessor * FGLTFIndexBufferConverterRaw::Convert(FGLTFIndexArray IndexBuffer,FString MeshName)
```

AST · строки 827–843

```
829 Объявляет — const uint32 MaxVertexIndex = IndexBuffer.Num() - 1;
832 Если (MaxVertexIndex < UINT8_MAX)
832   Возвращает ConvertIndexBuffer<uint8>(IndexBuffer, Builder)
833 Если (MaxVertexIndex < UINT16_MAX)
833   Возвращает ConvertIndexBuffer<uint16>(IndexBuffer, Builder)
834 Если (MaxVertexIndex == UINT32_MAX)
836   Вызывает Builder.LogWarning( FString::Printf(TEXT("Maximum value (%d) used in indices accessor for mesh %s, this may not be supported on some glTF viewers"), UINT32_MAX, *MeshName ))
842 Возвращает ConvertIndexBuffer<uint32>(IndexBuffer, Builder)
```

<a id="sym-196863"></a>

## FGLTFNormalBufferConverterRaw::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 846 · function

```
FGLTFJsonAccessor * FGLTFNormalBufferConverterRaw::Convert(FGLTFNormalArray NormalsSource,bool bNormalize)
```

AST · строки 846–870

```
848 Объявляет — const uint32 VertexCount = NormalsSource.Num();
850 Объявляет — TArray<FGLTFVector3> Normals;
851 Вызывает Normals.AddUninitialized(VertexCount)
853 Если (bNormalize)
855   Цикл — for (uint32 VertexIndex = 0; VertexIndex < VertexCount; ++VertexIndex)
857     Записывает в Normals[VertexIndex] значение FGLTFCoreUtilities::ConvertNormal(NormalsSource[VertexIndex])
860 Иначе
862   Цикл — for (uint32 VertexIndex = 0; VertexIndex < VertexCount; ++VertexIndex)
864     Записывает в Normals[VertexIndex] значение FGLTFCoreUtilities::ConvertVector(NormalsSource[VertexIndex])
869 Возвращает ConvertToAccessor<float, EGLTFJsonAccessorType::Vec3>(Builder, Normals)
```

<a id="sym-196864"></a>

## FGLTFUVBufferConverterRaw::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 872 · function

```
FGLTFJsonAccessor * FGLTFUVBufferConverterRaw::Convert(FGLTFUVArray UVSource)
```

AST · строки 872–885

```
874 Объявляет — const uint32 VertexCount = UVSource.Num();
876 Объявляет — TArray<FGLTFVector2> UVs;
877 Вызывает UVs.AddUninitialized(VertexCount)
879 Цикл — for (uint32 VertexIndex = 0; VertexIndex < VertexCount; ++VertexIndex)
881   Записывает в UVs[VertexIndex] значение FGLTFCoreUtilities::ConvertUV(UVSource[VertexIndex])
884 Возвращает ConvertToAccessor<float, EGLTFJsonAccessorType::Vec2>(Builder, UVs)
```

<a id="sym-196865"></a>

## FGLTFColorBufferConverterRaw::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 887 · function

```
FGLTFJsonAccessor * FGLTFColorBufferConverterRaw::Convert(FGLTFColorArray VertexColorBuffer)
```

AST · строки 887–900

```
889 Объявляет — const uint32 VertexCount = VertexColorBuffer.Num();
891 Объявляет — TArray<FGLTFUInt8Color4> Colors;
892 Вызывает Colors.AddUninitialized(VertexCount)
894 Цикл — for (uint32 VertexIndex = 0; VertexIndex < VertexCount; ++VertexIndex)
896   Записывает в Colors[VertexIndex] значение FGLTFCoreUtilities::ConvertColor(VertexColorBuffer[VertexIndex])
899 Возвращает ConvertToAccessor<uint8, EGLTFJsonAccessorType::Vec4>(Builder, Colors, true)
```

<a id="sym-196866"></a>

## FGLTFTangentBufferConverterRaw::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 902 · function

```
FGLTFJsonAccessor * FGLTFTangentBufferConverterRaw::Convert(FGLTFTangentArray TangentsSource)
```

AST · строки 902–915

```
904 Объявляет — const uint32 VertexCount = TangentsSource.Num();
906 Объявляет — TArray<FGLTFVector4> Tangents;
907 Вызывает Tangents.AddUninitialized(VertexCount)
909 Цикл — for (uint32 VertexIndex = 0; VertexIndex < VertexCount; ++VertexIndex)
911   Записывает в Tangents[VertexIndex] значение FGLTFCoreUtilities::ConvertTangent(TangentsSource[VertexIndex])
914 Возвращает ConvertToAccessor<float, EGLTFJsonAccessorType::Vec4>(Builder, Tangents)
```

<a id="sym-196867"></a>

## FGLTFBoneIndexBufferConverterRaw::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 917 · function

```
FGLTFJsonAccessor * FGLTFBoneIndexBufferConverterRaw::Convert(FGLTFJointInfluenceArray BoneIndices)
```

AST · строки 917–920

```
919 Возвращает ConvertToAccessor<FBoneIndexType, EGLTFJsonAccessorType::Vec4>(Builder, BoneIndices)
```

<a id="sym-196868"></a>

## FGLTFBoneWeightBufferConverterRaw::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAccessorConverters.cpp, строка 922 · function

```
FGLTFJsonAccessor * FGLTFBoneWeightBufferConverterRaw::Convert(FGLTFJointWeightArray Weights)
```

AST · строки 922–925

```
924 Возвращает ConvertToAccessor<uint16, EGLTFJsonAccessorType::Vec4>(Builder, Weights, true)
```

<a id="sym-196869"></a>

## FGLTFAnimationConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAnimationConverters.cpp, строка 10 · function

```
FGLTFJsonAnimation * FGLTFAnimationConverter::Convert(FGLTFJsonNode * RootNode,const USkeletalMesh * SkeletalMesh,const UAnimSequence * AnimSequence)
```

AST · строки 10–35

```
12 Если (AnimSequence->GetNumberOfSampledKeys() < 0)
15   Возвращает nullptr
18 Объявляет — const USkeleton* AnimSkeleton = AnimSequence->GetSkeleton();
19 Если (AnimSkeleton == nullptr)
22   Возвращает nullptr
25 Объявляет — const USkeleton* MeshSkeleton = SkeletalMesh->GetSkeleton();
26 Если (AnimSkeleton != MeshSkeleton)
29   Возвращает nullptr
32 Объявляет — FGLTFJsonAnimation* JsonAnimation = Builder.AddAnimation();
33 Вызывает Builder.ScheduleSlowTask<FGLTFDelayedAnimSequenceTask>(Builder, RootNode, SkeletalMesh, AnimSequence, JsonAnimation)
34 Возвращает JsonAnimation
```

<a id="sym-196870"></a>

## FGLTFAnimationDataConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAnimationConverters.cpp, строка 37 · function

```
FGLTFJsonAnimation * FGLTFAnimationDataConverter::Convert(FGLTFJsonNode * RootNode,const USkeletalMeshComponent * SkeletalMeshComponent)
```

AST · строки 37–58

```
39 Объявляет — const USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
40 Если (SkeletalMesh == nullptr)
42   Возвращает nullptr
45 Объявляет — const UAnimSequence* AnimSequence = Cast<UAnimSequence>(SkeletalMeshComponent->AnimationData.AnimToPlay);
46 Если (AnimSequence == nullptr)
48   Возвращает nullptr
51 Объявляет — const EAnimationMode::Type AnimationMode = SkeletalMeshComponent->GetAnimationMode();
52 Если (AnimationMode != EAnimationMode::AnimationSingleNode)
54   Возвращает nullptr
57 Возвращает Builder.AddUniqueAnimation(RootNode, SkeletalMesh, AnimSequence)
```

<a id="sym-196871"></a>

## FGLTFLevelSequenceConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAnimationConverters.cpp, строка 60 · function

```
FGLTFJsonAnimation * FGLTFLevelSequenceConverter::Convert(const ULevel * Level,const ULevelSequence * LevelSequence)
```

AST · строки 60–65

```
62 Объявляет — FGLTFJsonAnimation* JsonAnimation = Builder.AddAnimation();
63 Вызывает Builder.ScheduleSlowTask<FGLTFDelayedLevelSequenceTask>(Builder, Level, LevelSequence, JsonAnimation)
64 Возвращает JsonAnimation
```

<a id="sym-196872"></a>

## FGLTFLevelSequenceDataConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFAnimationConverters.cpp, строка 67 · function

```
FGLTFJsonAnimation * FGLTFLevelSequenceDataConverter::Convert(const ALevelSequenceActor * LevelSequenceActor)
```

AST · строки 67–91

```
69 Объявляет — const ULevel* Level = LevelSequenceActor->GetLevel();
70 Если (Level == nullptr)
72   Возвращает nullptr
75 Объявляет — const ULevelSequence* LevelSequence = LevelSequenceActor->GetSequence();
76 Если (LevelSequence == nullptr)
78   Ветка препроцессора — #if WITH_EDITORONLY_DATA
80     Записывает в LevelSequence значение Cast<ULevelSequence>(LevelSequenceActor->LevelSequence_DEPRECATED.TryLoad())
81     Если (LevelSequence == nullptr)
83       Возвращает nullptr
85     Ветка препроцессора — #else
86       Возвращает nullptr
90 Возвращает Builder.AddUniqueAnimation(Level, LevelSequence)
```

<a id="sym-196873"></a>

## FGLTFBoneUtilities::GetBindTransform

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBoneUtilities.cpp, строка 10 · function

```
FTransform FGLTFBoneUtilities::GetBindTransform(const FReferenceSkeleton & ReferenceSkeleton,int32 BoneIndex)
```

AST · строки 10–25

```
12 Объявляет — const TArray<FMeshBoneInfo>& BoneInfos = ReferenceSkeleton.GetRefBoneInfo();
13 Объявляет — const TArray<FTransform>& BonePoses = ReferenceSkeleton.GetRefBonePose();
15 Объявляет — FTransform BindTransform = BonePoses[BoneIndex];
16 Объявляет — int32 ParentBoneIndex = BoneInfos[BoneIndex].ParentIndex;
18 Цикл с условием — while (ParentBoneIndex != INDEX_NONE)
20   Обновляет BindTransform операцией *= с BonePoses[ParentBoneIndex]
21   Записывает в ParentBoneIndex значение BoneInfos[ParentBoneIndex].ParentIndex
24 Возвращает BindTransform
```

<a id="sym-196874"></a>

## FGLTFBoneUtilities::GetBoneIndices

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBoneUtilities.cpp, строка 27 · function

```
void FGLTFBoneUtilities::GetBoneIndices(const FReferenceSkeleton & ReferenceSkeleton,TArray<FBoneIndexType> & OutBoneIndices)
```

AST · строки 27–36

```
29 Объявляет — const int32 BoneCount = ReferenceSkeleton.GetNum();
30 Вызывает OutBoneIndices.AddUninitialized(BoneCount)
32 Цикл — for (int32 BoneIndex = 0; BoneIndex < BoneCount; ++BoneIndex)
34   Записывает в OutBoneIndices[BoneIndex] значение static_cast<FBoneIndexType>(BoneIndex)
```

<a id="sym-196875"></a>

## FGLTFBoneUtilities::GetFrameTimestamps

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBoneUtilities.cpp, строка 38 · function

```
void FGLTFBoneUtilities::GetFrameTimestamps(const UAnimSequence * AnimSequence,TArray<float> & OutFrameTimestamps)
```

AST · строки 38–50

```
40 Объявляет — const int32 FrameCount = AnimSequence->GetNumberOfSampledKeys();
41 Вызывает OutFrameTimestamps.AddUninitialized(FrameCount)
43 Объявляет — const float SequenceLength = AnimSequence->GetPlayLength();
44 Объявляет — const float FrameLength = FrameCount > 1 ? SequenceLength / (FrameCount - 1) : 0;
46 Цикл — for (int32 FrameIndex = 0; FrameIndex < FrameCount; ++FrameIndex)
48   Записывает в OutFrameTimestamps[FrameIndex] значение FMath::Clamp(FrameIndex * FrameLength, 0.0f, SequenceLength)
```

<a id="sym-196876"></a>

## FGLTFBoneUtilities::GetBoneTransformsByFrame

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBoneUtilities.cpp, строка 52 · function

```
void FGLTFBoneUtilities::GetBoneTransformsByFrame(const UObject * SkeletalMeshOrSkeleton,const UAnimSequence * AnimSequence,const TArray<FBoneIndexType> & BoneIndices,const TArray<float> & FrameTimestamps,TArray<TArray<FTransform>> & OutBoneTransformsByFrame)
```

AST · строки 52–83

```
55 Объявляет — FMemMark Mark(FMemStack::Get());
57 Объявляет — FBoneContainer BoneContainer;
58 Вызывает BoneContainer.InitializeTo(BoneIndices, UE::Anim::FCurveFilterSettings(UE::Anim::ECurveFilterMode::DisallowAll), *const_cast<UObject*>(SkeletalMeshOrSkeleton))
60 Объявляет — const int32 FrameCount = FrameTimestamps.Num();
61 Вызывает OutBoneTransformsByFrame.AddDefaulted(FrameCount)
63 Объявляет — FCompactPose Pose;
64 Вызывает Pose.SetBoneContainer(&BoneContainer)
66 Объявляет — FBlendedCurve Curve;
67 Вызывает Curve.InitFrom(BoneContainer)
69 Объявляет — UE::Anim::FStackAttributeContainer Attributes;
70 Объявляет — FAnimationPoseData PoseData(Pose, Curve, Attributes);
72 Цикл — for (int32 Frame = 0; Frame < FrameCount; ++Frame)
74   Объявляет — const FAnimExtractContext ExtractionContext(static_cast<double>(FrameTimestamps[Frame]));
75   Вызывает AnimSequence->GetBonePose(PoseData, ExtractionContext)
76   Вызывает Pose.CopyBonesTo(OutBoneTransformsByFrame[Frame])
80 Вызывает Pose.Empty()
81 Вызывает Curve.Empty()
82 Вызывает Attributes.Empty()
```

<a id="sym-196877"></a>

## FGLTFBoneUtilities::GetBindTransform

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBoneUtilities.h, строка 13 · prototype

```
FTransform FGLTFBoneUtilities::GetBindTransform(const FReferenceSkeleton & ReferenceSkeleton,int32 BoneIndex)
```

[Разбор связанной реализации](symbols-0197.md#sym-196873)

<a id="sym-196878"></a>

## FGLTFBoneUtilities::GetBoneIndices

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBoneUtilities.h, строка 15 · prototype

```
void FGLTFBoneUtilities::GetBoneIndices(const FReferenceSkeleton & ReferenceSkeleton,TArray<FBoneIndexType> & OutBoneIndices)
```

[Разбор связанной реализации](symbols-0197.md#sym-196874)

<a id="sym-196879"></a>

## FGLTFBoneUtilities::GetFrameTimestamps

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBoneUtilities.h, строка 17 · prototype

```
void FGLTFBoneUtilities::GetFrameTimestamps(const UAnimSequence * AnimSequence,TArray<float> & OutFrameTimestamps)
```

[Разбор связанной реализации](symbols-0197.md#sym-196875)

<a id="sym-196880"></a>

## FGLTFBoneUtilities::GetBoneTransformsByFrame

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBoneUtilities.h, строка 19 · prototype

```
void FGLTFBoneUtilities::GetBoneTransformsByFrame(const UObject * SkeletalMeshOrSkeleton,const UAnimSequence * AnimSequence,const TArray<FBoneIndexType> & BoneIndices,const TArray<float> & FrameTimestamps,TArray<TArray<FTransform>> & OutBoneTransformsByFrame)
```

[Разбор связанной реализации](symbols-0197.md#sym-196876)

<a id="sym-196881"></a>

## FGLTFBufferAdapterCPU::FGLTFBufferAdapterCPU

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferAdapter.cpp, строка 15 · function

```
FGLTFBufferAdapterCPU::FGLTFBufferAdapterCPU(const void * Data)
```

AST · строки 15–18

```
16 Инициализирует — : Data(Data)
17 Пустое тело функции.
```

<a id="sym-196882"></a>

## FGLTFBufferAdapterCPU::GetData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferAdapter.cpp, строка 20 · function

```
const uint8 * FGLTFBufferAdapterCPU::GetData()
```

AST · строки 20–23

```
22 Возвращает static_cast<const uint8*>(Data)
```

<a id="sym-196883"></a>

## FGLTFBufferAdapterGPU::FGLTFBufferAdapterGPU

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferAdapter.cpp, строка 32 · function

```
FGLTFBufferAdapterGPU::FGLTFBufferAdapterGPU(FRHIBuffer * RHIBuffer)
```

Передаёт управление FGLTFBufferUtilities::ReadRHIBuffer с аргументами RHIBuffer, DataBuffer. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает FGLTFBufferUtilities::ReadRHIBuffer(RHIBuffer, DataBuffer)
```

<a id="sym-196884"></a>

## FGLTFBufferAdapterGPU::GetData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferAdapter.cpp, строка 37 · function

```
const uint8 * FGLTFBufferAdapterGPU::GetData()
```

AST · строки 37–40

```
39 Возвращает DataBuffer.Num() > 0 ? DataBuffer.GetData() : nullptr
```

<a id="sym-196885"></a>

## IGLTFBufferAdapter::GetIndices

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferAdapter.cpp, строка 45 · function

```
TUniquePtr<IGLTFBufferAdapter> IGLTFBufferAdapter::GetIndices(const FRawStaticIndexBuffer * IndexBuffer)
```

AST · строки 45–50

```
47 Объявляет — const void* IndexData = FGLTFBufferUtilities::GetCPUBuffer(IndexBuffer);
48 Если (IndexData != nullptr && FGLTFBufferUtilities::HasCPUAccess(IndexBuffer))
48   Возвращает MakeUnique<FGLTFBufferAdapterCPU>(IndexData)
49 Возвращает MakeUnique<FGLTFBufferAdapterGPU>(IndexBuffer->IndexBufferRHI)
```

<a id="sym-196886"></a>

## IGLTFBufferAdapter::GetIndices

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferAdapter.cpp, строка 52 · function

```
TUniquePtr<IGLTFBufferAdapter> IGLTFBufferAdapter::GetIndices(const FRawStaticIndexBuffer16or32Interface * IndexBuffer)
```

AST · строки 52–57

```
54 Объявляет — const void* IndexData =FGLTFBufferUtilities::GetCPUBuffer(IndexBuffer);
55 Если (IndexData != nullptr && FGLTFBufferUtilities::HasCPUAccess(IndexBuffer))
55   Возвращает MakeUnique<FGLTFBufferAdapterCPU>(IndexData)
56 Возвращает MakeUnique<FGLTFBufferAdapterGPU>(IndexBuffer->IndexBufferRHI)
```

<a id="sym-196887"></a>

## IGLTFBufferAdapter::GetPositions

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferAdapter.cpp, строка 59 · function

```
TUniquePtr<IGLTFBufferAdapter> IGLTFBufferAdapter::GetPositions(const FPositionVertexBuffer * VertexBuffer)
```

AST · строки 59–64

```
61 Объявляет — const void* PositionData = VertexBuffer->GetVertexData();
62 Если (PositionData != nullptr && FGLTFBufferUtilities::HasCPUAccess(VertexBuffer))
62   Возвращает MakeUnique<FGLTFBufferAdapterCPU>(PositionData)
63 Возвращает MakeUnique<FGLTFBufferAdapterGPU>(VertexBuffer->VertexBufferRHI)
```

<a id="sym-196888"></a>

## IGLTFBufferAdapter::GetColors

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferAdapter.cpp, строка 66 · function

```
TUniquePtr<IGLTFBufferAdapter> IGLTFBufferAdapter::GetColors(const FColorVertexBuffer * VertexBuffer)
```

AST · строки 66–71

```
68 Объявляет — const void* ColorData = VertexBuffer->GetVertexData();
69 Если (ColorData != nullptr && FGLTFBufferUtilities::HasCPUAccess(VertexBuffer))
69   Возвращает MakeUnique<FGLTFBufferAdapterCPU>(ColorData)
70 Возвращает MakeUnique<FGLTFBufferAdapterGPU>(VertexBuffer->VertexBufferRHI)
```

<a id="sym-196889"></a>

## IGLTFBufferAdapter::GetTangents

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferAdapter.cpp, строка 73 · function

```
TUniquePtr<IGLTFBufferAdapter> IGLTFBufferAdapter::GetTangents(const FStaticMeshVertexBuffer * VertexBuffer)
```

AST · строки 73–78

```
75 Объявляет — const void* TangentData = VertexBuffer->GetTangentData();
76 Если (TangentData != nullptr && FGLTFBufferUtilities::HasCPUAccess(VertexBuffer))
76   Возвращает MakeUnique<FGLTFBufferAdapterCPU>(TangentData)
77 Возвращает MakeUnique<FGLTFBufferAdapterGPU>(VertexBuffer->TangentsVertexBuffer.VertexBufferRHI)
```

<a id="sym-196890"></a>

## IGLTFBufferAdapter::GetUVs

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferAdapter.cpp, строка 80 · function

```
TUniquePtr<IGLTFBufferAdapter> IGLTFBufferAdapter::GetUVs(const FStaticMeshVertexBuffer * VertexBuffer)
```

AST · строки 80–85

```
82 Объявляет — const void* UVData = VertexBuffer->GetTexCoordData();
83 Если (UVData != nullptr && FGLTFBufferUtilities::HasCPUAccess(VertexBuffer))
83   Возвращает MakeUnique<FGLTFBufferAdapterCPU>(UVData)
84 Возвращает MakeUnique<FGLTFBufferAdapterGPU>(VertexBuffer->TexCoordVertexBuffer.VertexBufferRHI)
```

<a id="sym-196891"></a>

## IGLTFBufferAdapter::GetInfluences

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferAdapter.cpp, строка 87 · function

```
TUniquePtr<IGLTFBufferAdapter> IGLTFBufferAdapter::GetInfluences(const FSkinWeightVertexBuffer * VertexBuffer)
```

AST · строки 87–93

```
89 Объявляет — const FSkinWeightDataVertexBuffer* InfluenceBuffer = VertexBuffer->GetDataVertexBuffer();
90 Объявляет — const void* InfluenceData = InfluenceBuffer->GetWeightData();
91 Если (InfluenceData != nullptr && FGLTFBufferUtilities::HasCPUAccess(VertexBuffer))
91   Возвращает MakeUnique<FGLTFBufferAdapterCPU>(InfluenceData)
92 Возвращает MakeUnique<FGLTFBufferAdapterGPU>(InfluenceBuffer->VertexBufferRHI)
```

<a id="sym-196892"></a>

## IGLTFBufferAdapter::GetLookups

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferAdapter.cpp, строка 95 · function

```
TUniquePtr<IGLTFBufferAdapter> IGLTFBufferAdapter::GetLookups(const FSkinWeightVertexBuffer * VertexBuffer)
```

AST · строки 95–101

```
97 Объявляет — const FSkinWeightLookupVertexBuffer* LookupBuffer = VertexBuffer->GetLookupVertexBuffer();
98 Объявляет — const void* LookupData = LookupBuffer->GetLookupData();
99 Если (LookupData != nullptr && FGLTFBufferUtilities::HasCPUAccess(VertexBuffer))
99   Возвращает MakeUnique<FGLTFBufferAdapterCPU>(LookupData)
100 Возвращает MakeUnique<FGLTFBufferAdapterGPU>(LookupBuffer->VertexBufferRHI)
```

<a id="sym-196893"></a>

## IGLTFBufferAdapter::~IGLTFBufferAdapter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferAdapter.h, строка 18 · prototype

```
IGLTFBufferAdapter::~IGLTFBufferAdapter()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-196894"></a>

## IGLTFBufferAdapter::GetData

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferAdapter.h, строка 20 · prototype

```
const uint8 * IGLTFBufferAdapter::GetData()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-196895"></a>

## IGLTFBufferAdapter::GetIndices

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferAdapter.h, строка 22 · prototype

```
TUniquePtr<IGLTFBufferAdapter> IGLTFBufferAdapter::GetIndices(const FRawStaticIndexBuffer * IndexBuffer)
```

[Разбор связанной реализации](symbols-0197.md#sym-196885)

<a id="sym-196896"></a>

## IGLTFBufferAdapter::GetIndices

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferAdapter.h, строка 23 · prototype

```
TUniquePtr<IGLTFBufferAdapter> IGLTFBufferAdapter::GetIndices(const FRawStaticIndexBuffer16or32Interface * IndexBuffer)
```

[Разбор связанной реализации](symbols-0197.md#sym-196886)

<a id="sym-196897"></a>

## IGLTFBufferAdapter::GetPositions

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferAdapter.h, строка 24 · prototype

```
TUniquePtr<IGLTFBufferAdapter> IGLTFBufferAdapter::GetPositions(const FPositionVertexBuffer * VertexBuffer)
```

[Разбор связанной реализации](symbols-0197.md#sym-196887)

<a id="sym-196898"></a>

## IGLTFBufferAdapter::GetColors

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferAdapter.h, строка 25 · prototype

```
TUniquePtr<IGLTFBufferAdapter> IGLTFBufferAdapter::GetColors(const FColorVertexBuffer * VertexBuffer)
```

[Разбор связанной реализации](symbols-0197.md#sym-196888)

<a id="sym-196899"></a>

## IGLTFBufferAdapter::GetTangents

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferAdapter.h, строка 26 · prototype

```
TUniquePtr<IGLTFBufferAdapter> IGLTFBufferAdapter::GetTangents(const FStaticMeshVertexBuffer * VertexBuffer)
```

[Разбор связанной реализации](symbols-0197.md#sym-196889)

<a id="sym-196900"></a>

## IGLTFBufferAdapter::GetUVs

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferAdapter.h, строка 27 · prototype

```
TUniquePtr<IGLTFBufferAdapter> IGLTFBufferAdapter::GetUVs(const FStaticMeshVertexBuffer * VertexBuffer)
```

[Разбор связанной реализации](symbols-0197.md#sym-196890)

<a id="sym-196901"></a>

## IGLTFBufferAdapter::GetInfluences

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferAdapter.h, строка 28 · prototype

```
TUniquePtr<IGLTFBufferAdapter> IGLTFBufferAdapter::GetInfluences(const FSkinWeightVertexBuffer * VertexBuffer)
```

[Разбор связанной реализации](symbols-0197.md#sym-196891)

<a id="sym-196902"></a>

## IGLTFBufferAdapter::GetLookups

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferAdapter.h, строка 29 · prototype

```
TUniquePtr<IGLTFBufferAdapter> IGLTFBufferAdapter::GetLookups(const FSkinWeightVertexBuffer * VertexBuffer)
```

[Разбор связанной реализации](symbols-0197.md#sym-196892)

<a id="sym-196903"></a>

## FGLTFBufferUtilities::HasCPUAccess

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferUtilities.cpp, строка 6 · function

```
bool FGLTFBufferUtilities::HasCPUAccess(const FRawStaticIndexBuffer * IndexBuffer)
```

AST · строки 6–13

```
8 Ветка препроцессора — #if WITH_EDITOR
9   Возвращает true
10   Ветка препроцессора — #else
11     Возвращает IndexBuffer->GetAllowCPUAccess()
```

<a id="sym-196904"></a>

## FGLTFBufferUtilities::HasCPUAccess

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferUtilities.cpp, строка 15 · function

```
bool FGLTFBufferUtilities::HasCPUAccess(const FRawStaticIndexBuffer16or32Interface * IndexBuffer)
```

AST · строки 15–22

```
17 Ветка препроцессора — #if WITH_EDITOR
18   Возвращает true
19   Ветка препроцессора — #else
20     Возвращает IndexBuffer->GetNeedsCPUAccess()
```

<a id="sym-196905"></a>

## FGLTFBufferUtilities::HasCPUAccess

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferUtilities.cpp, строка 24 · function

```
bool FGLTFBufferUtilities::HasCPUAccess(const FPositionVertexBuffer * VertexBuffer)
```

AST · строки 24–31

```
26 Ветка препроцессора — #if WITH_EDITOR
27   Возвращает true
28   Ветка препроцессора — #else
29     Возвращает VertexBuffer->GetAllowCPUAccess()
```

<a id="sym-196906"></a>

## FGLTFBufferUtilities::HasCPUAccess

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferUtilities.cpp, строка 33 · function

```
bool FGLTFBufferUtilities::HasCPUAccess(const FColorVertexBuffer * VertexBuffer)
```

AST · строки 33–40

```
35 Ветка препроцессора — #if WITH_EDITOR
36   Возвращает true
37   Ветка препроцессора — #else
38     Возвращает VertexBuffer->GetAllowCPUAccess()
```

<a id="sym-196907"></a>

## FGLTFBufferUtilities::HasCPUAccess

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferUtilities.cpp, строка 42 · function

```
bool FGLTFBufferUtilities::HasCPUAccess(const FStaticMeshVertexBuffer * VertexBuffer)
```

AST · строки 42–49

```
44 Ветка препроцессора — #if WITH_EDITOR
45   Возвращает true
46   Ветка препроцессора — #else
47     Возвращает const_cast<FStaticMeshVertexBuffer*>(VertexBuffer)->GetAllowCPUAccess()
```

<a id="sym-196908"></a>

## FGLTFBufferUtilities::HasCPUAccess

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferUtilities.cpp, строка 51 · function

```
bool FGLTFBufferUtilities::HasCPUAccess(const FSkinWeightVertexBuffer * VertexBuffer)
```

AST · строки 51–58

```
53 Ветка препроцессора — #if WITH_EDITOR
54   Возвращает true
55   Ветка препроцессора — #else
56     Возвращает VertexBuffer->GetNeedsCPUAccess()
```

<a id="sym-196909"></a>

## FGLTFBufferUtilities::GetCPUBuffer

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferUtilities.cpp, строка 60 · function

```
const void * FGLTFBufferUtilities::GetCPUBuffer(const FRawStaticIndexBuffer * IndexBuffer)
```

AST · строки 60–63

```
62 Возвращает IndexBuffer->Is32Bit() ? static_cast<const void*>(IndexBuffer->AccessStream32()) : static_cast<const void*>(IndexBuffer->AccessStream16())
```

<a id="sym-196910"></a>

## FGLTFBufferUtilities::GetCPUBuffer

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferUtilities.cpp, строка 65 · function

```
const void * FGLTFBufferUtilities::GetCPUBuffer(const FRawStaticIndexBuffer16or32Interface * IndexBuffer)
```

AST · строки 65–68

```
67 Возвращает IndexBuffer->GetResourceDataSize() > 0 ? const_cast<FRawStaticIndexBuffer16or32Interface*>(IndexBuffer)->GetPointerTo(0) : nullptr
```

<a id="sym-196911"></a>

## FGLTFBufferUtilities::ReadRHIBuffer

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferUtilities.cpp, строка 70 · function

```
void FGLTFBufferUtilities::ReadRHIBuffer(FRHIBuffer * SourceBuffer,TArray<uint8> & OutData)
```

AST · строки 70–104

```
72 Вызывает OutData.Empty()
74 Если (SourceBuffer == nullptr)
76   Завершает вызов без значения
79 Объявляет — const uint32 NumBytes = SourceBuffer->GetSize();
80 Если (NumBytes == 0)
82   Завершает вызов без значения
85 Объявляет — const EBufferUsageFlags Usage = SourceBuffer->GetUsage();
86 Если ((Usage & BUF_Static) != BUF_Static)
88   Завершает вызов без значения
91 Вызывает OutData.AddUninitialized(NumBytes)
92 Объявляет — void *DstData = OutData.GetData();
94 Вызывает ENQUEUE_RENDER_COMMAND(ReadRHIBuffer)( [SourceBuffer, NumBytes, DstData](FRHICommandListImmediate& RHICmdList) { const void* SrcData = RHICmdList.LockBuffer(SourceBuffer, 0, NumBytes, RLM_ReadOnly); FMemory::Memcpy(DstData, SrcData, NumBytes); RHICmdList.UnlockBuffer(SourceBuffer); } )
103 Вызывает FlushRenderingCommands()
```

<a id="sym-196912"></a>

## FGLTFBufferUtilities::ReadRHIBuffer::__anond8b716080102

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferUtilities.cpp, строка 96 · function

```
FGLTFBufferUtilities::ReadRHIBuffer::__anond8b716080102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 96–100

```
95 Захват лямбды — [SourceBuffer, NumBytes, DstData]
97 Объявляет — const void* SrcData = RHICmdList.LockBuffer(SourceBuffer, 0, NumBytes, RLM_ReadOnly);
98 Вызывает FMemory::Memcpy(DstData, SrcData, NumBytes)
99 Вызывает RHICmdList.UnlockBuffer(SourceBuffer)
```

<a id="sym-196913"></a>

## FGLTFBufferUtilities::HasCPUAccess

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferUtilities.h, строка 19 · prototype

```
bool FGLTFBufferUtilities::HasCPUAccess(const FRawStaticIndexBuffer * IndexBuffer)
```

[Разбор связанной реализации](symbols-0197.md#sym-196903)

<a id="sym-196914"></a>

## FGLTFBufferUtilities::HasCPUAccess

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferUtilities.h, строка 20 · prototype

```
bool FGLTFBufferUtilities::HasCPUAccess(const FRawStaticIndexBuffer16or32Interface * IndexBuffer)
```

[Разбор связанной реализации](symbols-0197.md#sym-196904)

<a id="sym-196915"></a>

## FGLTFBufferUtilities::HasCPUAccess

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferUtilities.h, строка 21 · prototype

```
bool FGLTFBufferUtilities::HasCPUAccess(const FPositionVertexBuffer * VertexBuffer)
```

[Разбор связанной реализации](symbols-0197.md#sym-196905)

<a id="sym-196916"></a>

## FGLTFBufferUtilities::HasCPUAccess

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferUtilities.h, строка 22 · prototype

```
bool FGLTFBufferUtilities::HasCPUAccess(const FColorVertexBuffer * VertexBuffer)
```

[Разбор связанной реализации](symbols-0197.md#sym-196906)

<a id="sym-196917"></a>

## FGLTFBufferUtilities::HasCPUAccess

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferUtilities.h, строка 23 · prototype

```
bool FGLTFBufferUtilities::HasCPUAccess(const FStaticMeshVertexBuffer * VertexBuffer)
```

[Разбор связанной реализации](symbols-0197.md#sym-196907)

<a id="sym-196918"></a>

## FGLTFBufferUtilities::HasCPUAccess

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferUtilities.h, строка 24 · prototype

```
bool FGLTFBufferUtilities::HasCPUAccess(const FSkinWeightVertexBuffer * VertexBuffer)
```

[Разбор связанной реализации](symbols-0197.md#sym-196908)

<a id="sym-196919"></a>

## FGLTFBufferUtilities::GetCPUBuffer

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferUtilities.h, строка 26 · prototype

```
const void * FGLTFBufferUtilities::GetCPUBuffer(const FRawStaticIndexBuffer * IndexBuffer)
```

[Разбор связанной реализации](symbols-0197.md#sym-196909)

<a id="sym-196920"></a>

## FGLTFBufferUtilities::GetCPUBuffer

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferUtilities.h, строка 27 · prototype

```
const void * FGLTFBufferUtilities::GetCPUBuffer(const FRawStaticIndexBuffer16or32Interface * IndexBuffer)
```

[Разбор связанной реализации](symbols-0197.md#sym-196910)

<a id="sym-196921"></a>

## FGLTFBufferUtilities::ReadRHIBuffer

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFBufferUtilities.h, строка 29 · prototype

```
void FGLTFBufferUtilities::ReadRHIBuffer(FRHIBuffer * SourceBuffer,TArray<uint8> & OutData)
```

[Разбор связанной реализации](symbols-0197.md#sym-196911)

<a id="sym-196922"></a>

## FGLTFCameraConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFCameraConverters.cpp, строка 10 · function

```
FGLTFJsonCamera * FGLTFCameraConverter::Convert(const UCameraComponent * CameraComponent)
```

AST · строки 10–55

```
12 Объявляет — const EGLTFJsonCameraType Type = FGLTFCoreUtilities::ConvertCameraType(CameraComponent->ProjectionMode);
13 Если (Type == EGLTFJsonCameraType::None)
16   Возвращает nullptr
19 Объявляет — FGLTFJsonCamera* JsonCamera = Builder.AddCamera();
20 Записывает в JsonCamera->Name значение FGLTFNameUtilities::GetName(CameraComponent)
21 Записывает в JsonCamera->Type значение Type
23 Объявляет — FMinimalViewInfo DesiredView;
24 Вызывает const_cast<UCameraComponent*>(CameraComponent)->GetCameraView(0, DesiredView)
25 Объявляет — const float ExportScale = Builder.ExportOptions->ExportUniformScale;
27 Выбор ветви — switch (JsonCamera->Type)
29   Ветка EGLTFJsonCameraType::Orthographic
30     Если (!DesiredView.bConstrainAspectRatio)
32       Вызывает Builder.LogWarning(FString::Printf(TEXT("Aspect ratio for orthographic camera component %s (in actor %s) will be constrainted in glTF"), *CameraComponent->GetName(), *CameraComponent->GetOwner()->GetName()))
34     Записывает в JsonCamera->Orthographic.XMag значение FGLTFCoreUtilities::ConvertLength(DesiredView.OrthoWidth, ExportScale)
35     Записывает в JsonCamera->Orthographic.YMag значение FGLTFCoreUtilities::ConvertLength(DesiredView.OrthoWidth / DesiredView.AspectRatio, ExportScale)
36     Записывает в JsonCamera->Orthographic.ZFar значение FGLTFCoreUtilities::ConvertLength(DesiredView.OrthoFarClipPlane, ExportScale)
37     Записывает в JsonCamera->Orthographic.ZNear значение FGLTFCoreUtilities::ConvertLength(DesiredView.OrthoNearClipPlane, ExportScale)
38     Выходит из ближайшего цикла или switch — break;
40   Ветка EGLTFJsonCameraType::Perspective
41     Если (DesiredView.bConstrainAspectRatio)
43       Записывает в JsonCamera->Perspective.AspectRatio значение DesiredView.AspectRatio
45     Записывает в JsonCamera->Perspective.YFov значение FGLTFCoreUtilities::ConvertFieldOfView(DesiredView.FOV, DesiredView.AspectRatio)
46     Записывает в JsonCamera->Perspective.ZNear значение FGLTFCoreUtilities::ConvertLength(DesiredView.GetFinalPerspectiveNearClipPlane(), ExportScale)
47     Выходит из ближайшего цикла или switch — break;
49   Ветка default
50     Вызывает checkNoEntry()
51     Выходит из ближайшего цикла или switch — break;
54 Возвращает JsonCamera
```

<a id="sym-196923"></a>

## FGLTFImageConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFImageConverters.cpp, строка 8 · function

```
FGLTFJsonImage * FGLTFImageConverter::Convert(TGLTFSuperfluous<FString> Name,bool bIgnoreAlpha,FIntPoint Size,TGLTFSharedArray<FColor> Pixels)
```

AST · строки 8–46

```
10 Объявляет — const TSharedPtr<FGLTFMemoryArchive> CompressedData = MakeShared<FGLTFMemoryArchive>();
12 Объявляет — const EGLTFJsonMimeType MimeType = GetMimeType(Pixels->GetData(), Size, bIgnoreAlpha);
13 Выбор ветви — switch (MimeType)
15   Ветка EGLTFJsonMimeType::None
16     Возвращает nullptr
18   Ветка EGLTFJsonMimeType::PNG
19     Вызывает FGLTFImageUtilities::CompressToPNG(Pixels->GetData(), Size, *CompressedData)
20     Выходит из ближайшего цикла или switch — break;
22   Ветка EGLTFJsonMimeType::JPEG
23     Вызывает FGLTFImageUtilities::CompressToJPEG(Pixels->GetData(), Size, Builder.ExportOptions->TextureImageQuality, *CompressedData)
24     Выходит из ближайшего цикла или switch — break;
26   Ветка default
27     Вызывает checkNoEntry()
28     Выходит из ближайшего цикла или switch — break;
31 Объявляет — FGLTFJsonImage* JsonImage = Builder.AddImage();
33 Если (Builder.bIsGLB)
35   Записывает в JsonImage->Name значение Name
36   Записывает в JsonImage->MimeType значение MimeType
37   Записывает в JsonImage->BufferView значение Builder.AddBufferView(CompressedData->GetData(), CompressedData->Num())
39 Иначе
41   Объявляет — const TCHAR* Extension = FGLTFImageUtilities::GetFileExtension(MimeType);
42   Записывает в JsonImage->URI значение Builder.AddExternalFile(Name + Extension, CompressedData)
45 Возвращает JsonImage
```

<a id="sym-196924"></a>

## FGLTFImageConverter::GetMimeType

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFImageConverters.cpp, строка 48 · function

```
EGLTFJsonMimeType FGLTFImageConverter::GetMimeType(const FColor * Pixels,FIntPoint Size,bool bIgnoreAlpha) const
```

AST · строки 48–59

```
50 Выбор ветви — switch (Builder.ExportOptions->TextureImageFormat)
52   Ветка EGLTFTextureImageFormat::None
52     Возвращает EGLTFJsonMimeType::None
53   Ветка EGLTFTextureImageFormat::PNG
53     Возвращает EGLTFJsonMimeType::PNG
54   Ветка EGLTFTextureImageFormat::JPEG
54     Возвращает bIgnoreAlpha || FGLTFImageUtilities::NoAlphaNeeded(Pixels, Size) ? EGLTFJsonMimeType::JPEG : EGLTFJsonMimeType::PNG
55   Ветка default
56     Вызывает checkNoEntry()
57     Возвращает EGLTFJsonMimeType::None
```

<a id="sym-196925"></a>

## FGLTFImageUtilities::GetFileExtension

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFImageUtilities.cpp, строка 8 · function

```
const TCHAR * FGLTFImageUtilities::GetFileExtension(EGLTFJsonMimeType MimeType)
```

AST · строки 8–18

```
10 Выбор ветви — switch (MimeType)
12   Ветка EGLTFJsonMimeType::PNG
12     Возвращает TEXT(".png")
13   Ветка EGLTFJsonMimeType::JPEG
13     Возвращает TEXT(".jpg")
14   Ветка default
15     Вызывает checkNoEntry()
16     Возвращает TEXT("")
```

<a id="sym-196926"></a>

## FGLTFImageUtilities::GetUniqueFilename

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFImageUtilities.cpp, строка 20 · function

```
FString FGLTFImageUtilities::GetUniqueFilename(const FString & BaseFilename,const FString & FileExtension,const TSet<FString> & UniqueFilenames)
```

AST · строки 20–37

```
22 Объявляет — FString Filename = BaseFilename + FileExtension;
23 Если (!UniqueFilenames.Contains(Filename))
25   Возвращает Filename
28 Объявляет — int32 Suffix = 1;
29 Тело цикла — do
31   Записывает в Filename значение BaseFilename + TEXT('_') + FString::FromInt(Suffix) + FileExtension
32   Операция — Suffix++
29 Условие продолжения — (UniqueFilenames.Contains(Filename))
36 Возвращает Filename
```

<a id="sym-196927"></a>

## FGLTFImageUtilities::NoAlphaNeeded

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFImageUtilities.cpp, строка 39 · function

```
bool FGLTFImageUtilities::NoAlphaNeeded(const FColor * Pixels,FIntPoint Size)
```

AST · строки 39–52

```
41 Объявляет — const int64 Count = Size.X * Size.Y;
42 Цикл — for (int64 Index = 0; Index < Count; ++Index)
44   Объявляет — const FColor& Pixel = Pixels[Index];
45   Если (Pixel.A < 255)
47     Возвращает false
51 Возвращает true
```

<a id="sym-196928"></a>

## FGLTFImageUtilities::CompressToPNG

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFImageUtilities.cpp, строка 54 · function

```
bool FGLTFImageUtilities::CompressToPNG(const FColor * InPixels,FIntPoint InSize,TArray64<uint8> & OutCompressedData)
```

Возвращает результат CompressToFormat с аргументами InPixels, InSize, EImageFormat::PNG, 0, OutCompressedData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает CompressToFormat(InPixels, InSize, EImageFormat::PNG, 0, OutCompressedData)
```

<a id="sym-196929"></a>

## FGLTFImageUtilities::CompressToJPEG

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFImageUtilities.cpp, строка 59 · function

```
bool FGLTFImageUtilities::CompressToJPEG(const FColor * InPixels,FIntPoint InSize,int32 InCompressionQuality,TArray64<uint8> & OutCompressedData)
```

Возвращает результат CompressToFormat с аргументами InPixels, InSize, EImageFormat::JPEG, InCompressionQuality, OutCompressedData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–63

```
62 Возвращает CompressToFormat(InPixels, InSize, EImageFormat::JPEG, InCompressionQuality, OutCompressedData)
```

<a id="sym-196930"></a>

## FGLTFImageUtilities::CompressToFormat

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFImageUtilities.cpp, строка 65 · function

```
bool FGLTFImageUtilities::CompressToFormat(const FColor * InPixels,FIntPoint InSize,EImageFormat InCompressionFormat,int32 InCompressionQuality,TArray64<uint8> & OutCompressedData)
```

AST · строки 65–69

```
67 Объявляет — const int64 ByteLength = InSize.X * InSize.Y * sizeof(FColor);
68 Возвращает CompressToFormat(InPixels, ByteLength, InSize.X, InSize.Y, ERGBFormat::BGRA, 8, InCompressionFormat, InCompressionQuality, OutCompressedData)
```

<a id="sym-196931"></a>

## FGLTFImageUtilities::CompressToFormat

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFImageUtilities.cpp, строка 71 · function

```
bool FGLTFImageUtilities::CompressToFormat(const void * InRawData,int64 InRawSize,int32 InWidth,int32 InHeight,ERGBFormat InRGBFormat,int32 InBitDepth,EImageFormat InCompressionFormat,int32 InCompressionQuality,TArray64<uint8> & OutCompressedData)
```

AST · строки 71–84

```
73 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::Get().LoadModuleChecked<IImageWrapperModule>(TEXT("ImageWrapper"));
74 Объявляет — const TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(InCompressionFormat);
76 Если (ImageWrapper.IsValid() && ImageWrapper->SetRaw(InRawData, InRawSize, InWidth, InHeight, InRGBFormat, InBitDepth))
78   Объявляет — const TArray64<uint8>& CompressedData = ImageWrapper->GetCompressed(InCompressionQuality);
79   Записывает в OutCompressedData значение MoveTemp(const_cast<TArray64<uint8>&>(CompressedData))
80   Возвращает true
83 Возвращает false
```

<a id="sym-196932"></a>

## FGLTFImageUtilities::GetFileExtension

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFImageUtilities.h, строка 13 · prototype

```
const TCHAR * FGLTFImageUtilities::GetFileExtension(EGLTFJsonMimeType MimeType)
```

[Разбор связанной реализации](symbols-0197.md#sym-196925)

<a id="sym-196933"></a>

## FGLTFImageUtilities::GetUniqueFilename

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFImageUtilities.h, строка 15 · prototype

```
FString FGLTFImageUtilities::GetUniqueFilename(const FString & BaseFilename,const FString & FileExtension,const TSet<FString> & UniqueFilenames)
```

[Разбор связанной реализации](symbols-0197.md#sym-196926)

<a id="sym-196934"></a>

## FGLTFImageUtilities::NoAlphaNeeded

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFImageUtilities.h, строка 17 · prototype

```
bool FGLTFImageUtilities::NoAlphaNeeded(const FColor * Pixels,FIntPoint Size)
```

[Разбор связанной реализации](symbols-0197.md#sym-196927)

<a id="sym-196935"></a>

## FGLTFImageUtilities::CompressToPNG

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFImageUtilities.h, строка 19 · prototype

```
bool FGLTFImageUtilities::CompressToPNG(const FColor * InPixels,FIntPoint InSize,TArray64<uint8> & OutCompressedData)
```

[Разбор связанной реализации](symbols-0197.md#sym-196928)

<a id="sym-196936"></a>

## FGLTFImageUtilities::CompressToJPEG

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFImageUtilities.h, строка 20 · prototype

```
bool FGLTFImageUtilities::CompressToJPEG(const FColor * InPixels,FIntPoint InSize,int32 InCompressionQuality,TArray64<uint8> & OutCompressedData)
```

[Разбор связанной реализации](symbols-0197.md#sym-196929)

<a id="sym-196937"></a>

## FGLTFImageUtilities::CompressToFormat

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFImageUtilities.h, строка 22 · prototype

```
bool FGLTFImageUtilities::CompressToFormat(const FColor * InPixels,FIntPoint InSize,EImageFormat InCompressionFormat,int32 InCompressionQuality,TArray64<uint8> & OutCompressedData)
```

[Разбор связанной реализации](symbols-0197.md#sym-196930)

<a id="sym-196938"></a>

## FGLTFImageUtilities::CompressToFormat

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFImageUtilities.h, строка 23 · prototype

```
bool FGLTFImageUtilities::CompressToFormat(const void * InRawData,int64 InRawSize,int32 InWidth,int32 InHeight,ERGBFormat InRGBFormat,int32 InBitDepth,EImageFormat InCompressionFormat,int32 InCompressionQuality,TArray64<uint8> & OutCompressedData)
```

[Разбор связанной реализации](symbols-0197.md#sym-196931)

<a id="sym-196939"></a>

## FGLTFLightConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFLightConverters.cpp, строка 16 · function

```
FGLTFJsonLight * FGLTFLightConverter::Convert(const ULightComponent * LightComponent)
```

AST · строки 16–53

```
18 Объявляет — const EGLTFJsonLightType Type = FGLTFCoreUtilities::ConvertLightType(LightComponent->GetLightType());
19 Если (Type == EGLTFJsonLightType::None)
22   Возвращает nullptr
25 Объявляет — FGLTFJsonLight* Light = Builder.AddLight();
26 Записывает в Light->Name значение FGLTFNameUtilities::GetName(LightComponent)
27 Записывает в Light->Type значение Type
29 Если (!LightComponent->IESTexture || !LightComponent->bUseIESBrightness)
31   Записывает в Light->Intensity значение LightComponent->Intensity
34 Записывает в Light->Color значение FGLTFCoreUtilities::ConvertColor3(LightComponent->LightColor)
36 Если (const UPointLightComponent* PointLightComponent = Cast<UPointLightComponent>(LightComponent))
38   Записывает в Light->Range значение FGLTFCoreUtilities::ConvertLength(PointLightComponent->AttenuationRadius, Builder.ExportOptions->ExportUniformScale)
41 Если (const USpotLightComponent* SpotLightComponent = Cast<USpotLightComponent>(LightComponent))
43   Записывает в Light->Spot.InnerConeAngle значение FGLTFCoreUtilities::ConvertLightAngle(SpotLightComponent->InnerConeAngle)
44   Записывает в Light->Spot.OuterConeAngle значение FGLTFCoreUtilities::ConvertLightAngle(SpotLightComponent->OuterConeAngle)
47   Записывает в Light->Spot.InnerConeAngle значение FMath::Clamp(Light->Spot.InnerConeAngle, 0.0f, nextafterf(Light->Spot.OuterConeAngle, 0.0f))
49   Записывает в Light->Spot.OuterConeAngle значение FMath::Clamp(Light->Spot.OuterConeAngle, nextafterf(Light->Spot.InnerConeAngle, HALF_PI), HALF_PI)
52 Возвращает Light
```

<a id="sym-196940"></a>

## FGLTFLightIESConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFLightConverters.cpp, строка 55 · function

```
FGLTFJsonLightIES * FGLTFLightIESConverter::Convert(const ULightComponent * LightComponent)
```

AST · строки 55–97

```
57 Ветка препроцессора — #if WITH_EDITORONLY_DATA
58   Если (!LightComponent->IESTexture)
60     Возвращает nullptr
64   Объявляет — FGLTFJsonLightIES* LightIES = Builder.AddLightIES();
66   Объявляет — UTextureLightProfile* TextureLightProfile = LightComponent->IESTexture.Get();
68   Записывает в LightIES->Name значение TextureLightProfile->GetName()
70   Если (TextureLightProfile->AssetImportData)
72     Объявляет — UInterchangeAssetImportData* InterchangeAssetImportData = Cast<UInterchangeAssetImportData>(TextureLightProfile->AssetImportData.Get());
73     Если (UInterchangeTextureLightProfileFactoryNode* LightProfileFactoryNode = Cast<UInterchangeTextureLightProfileFactoryNode>(InterchangeAssetImportData->GetNodeContainer()->GetFactoryNode(InterchangeAssetImportData->NodeUniqueID)))
75       Объявляет — const TSharedPtr<FGLTFMemoryArchive> IESFileContent = MakeShared<FGLTFMemoryArchive>();
76       Вызывает LightProfileFactoryNode->GetIESSourceFileContents(*IESFileContent)
78       Если (Builder.bIsGLB)
80         Записывает в LightIES->BufferView значение Builder.AddBufferView(IESFileContent->GetData(), IESFileContent->Num())
82       Иначе
84         Записывает в LightIES->URI значение Builder.AddExternalFile(LightIES->Name + TEXT(".IES"), IESFileContent)
89   Возвращает LightIES
90   Ветка препроцессора — #else
91     Вызывает Builder.LogWarning(FString::Printf( TEXT("[%s] IES Light Export is not supported at Runtime."), *LightComponent->GetName()))
95     Возвращает nullptr
```

<a id="sym-196941"></a>

## FGLTFLightIESInstanceConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFLightConverters.cpp, строка 99 · function

```
FGLTFJsonLightIESInstance * FGLTFLightIESInstanceConverter::Convert(const ULightComponent * LightComponent)
```

AST · строки 99–127

```
101 Если (!LightComponent->IESTexture)
103   Возвращает nullptr
107 Объявляет — FGLTFJsonLightIES* IESLight = Builder.AddUniqueLightIES(LightComponent);
109 Если (!IESLight)
112   Возвращает nullptr
115 Объявляет — FGLTFJsonLightIESInstance* LightIESInstance = Builder.AddLightIESInstance();
118 Если (LightComponent->bUseIESBrightness)
120   Записывает в LightIESInstance->Multiplier значение LightComponent->IESBrightnessScale
124 Записывает в LightIESInstance->LightIES значение IESLight
126 Возвращает LightIESInstance
```

<a id="sym-196942"></a>

## FGLTFLightMapConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFLightMapConverters.cpp, строка 13 · function

```
FGLTFJsonLightMap * FGLTFLightMapConverter::Convert(const UStaticMeshComponent * StaticMeshComponent)
```

AST · строки 13–81

```
15 Если (Builder.ExportOptions->TextureImageFormat == EGLTFTextureImageFormat::None)
17   Возвращает nullptr
20 Объявляет — const UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
22 Если (StaticMesh == nullptr)
24   Возвращает nullptr
27 Объявляет — const int32 LODIndex = FGLTFMeshUtilities::GetLOD(StaticMesh, StaticMeshComponent, Builder.ExportOptions->DefaultLevelOfDetail);
28 Объявляет — const FStaticMeshLODResources& LODResources = StaticMesh->GetLODForExport(LODIndex);
29 Объявляет — const int32 CoordinateIndex = StaticMesh->GetLightMapCoordinateIndex();
31 Если (CoordinateIndex < 0 || CoordinateIndex >= LODResources.GetNumTexCoords())
33   Возвращает nullptr
36 Объявляет — constexpr int32 LightMapLODIndex = 0;
38 Если (!StaticMeshComponent->LODData.IsValidIndex(LightMapLODIndex))
40   Возвращает nullptr
43 Объявляет — const FStaticMeshComponentLODInfo& ComponentLODInfo = StaticMeshComponent->LODData[LightMapLODIndex];
44 Объявляет — const FMeshMapBuildData* MeshMapBuildData = StaticMeshComponent->GetMeshMapBuildData(ComponentLODInfo);
46 Если (MeshMapBuildData == nullptr || MeshMapBuildData->LightMap == nullptr)
48   Возвращает nullptr
51 Объявляет — const FLightMap2D* LightMap2D = MeshMapBuildData->LightMap->GetLightMap2D();
53 Если (LightMap2D == nullptr)
55   Возвращает nullptr
58 Объявляет — const FLightMapInteraction LightMapInteraction = LightMap2D->GetInteraction(GMaxRHIFeatureLevel);
59 Объявляет — const ULightMapTexture2D* Texture = LightMapInteraction.GetTexture(true);
60 Объявляет — FGLTFJsonTexture* JsonTexture = Builder.AddUniqueTexture(Texture);
62 Если (JsonTexture == nullptr)
64   Возвращает nullptr
67 Объявляет — const FVector2f CoordinateBias = FVector2f(LightMap2D->GetCoordinateBias());
68 Объявляет — const FVector2f CoordinateScale = FVector2f(LightMap2D->GetCoordinateScale());
69 Объявляет — const FVector4f& LightMapAdd = LightMapInteraction.GetAddArray()[0];
70 Объявляет — const FVector4f& LightMapScale = LightMapInteraction.GetScaleArray()[0];
72 Объявляет — FGLTFJsonLightMap* JsonLightMap = Builder.AddLightMap();
73 Вызывает StaticMeshComponent->GetName(JsonLightMap->Name)
74 Записывает в JsonLightMap->Texture.Index значение JsonTexture
75 Записывает в JsonLightMap->Texture.TexCoord значение CoordinateIndex
76 Записывает в JsonLightMap->LightMapScale значение { LightMapScale.X, LightMapScale.Y, LightMapScale.Z, LightMapScale.W }
77 Записывает в JsonLightMap->LightMapAdd значение { LightMapAdd.X, LightMapAdd.Y, LightMapAdd.Z, LightMapAdd.W }
78 Записывает в JsonLightMap->CoordinateScaleBias значение { CoordinateScale.X, CoordinateScale.Y, CoordinateBias.X, CoordinateBias.Y }
80 Возвращает JsonLightMap
```

<a id="sym-196943"></a>

## FGLTFMaterialConverter::Sanitize

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialConverters.cpp, строка 8 · function

```
void FGLTFMaterialConverter::Sanitize(const UMaterialInterface * & Material,const FGLTFMeshData * & MeshData,FGLTFIndexArray & SectionIndices)
```

AST · строки 8–44

```
10 Записывает в Material значение Builder.ResolveProxy(Material)
12 Если (MeshData == nullptr || Builder.ExportOptions->BakeMaterialInputs != EGLTFMaterialBakeMode::UseMeshData || !FGLTFMaterialUtilities::NeedsMeshData(Material))
16   Записывает в MeshData значение nullptr
17   Записывает в SectionIndices значение {}
20 Ветка препроцессора — #if WITH_EDITOR
21   Если (MeshData != nullptr)
23     Объявляет — const FMeshDescription& MeshDescription = MeshData->GetParent()->Description;
25     Объявляет — const float DegenerateUVPercentage = UVDegenerateChecker.GetOrAdd(&MeshDescription, SectionIndices, MeshData->BakeUsingTexCoord);
26     Если (FMath::IsNearlyEqual(DegenerateUVPercentage, 1))
28       Объявляет — FString SectionString = TEXT("mesh section");
29       Обновляет SectionString операцией += с SectionIndices.Num() > 1 ? TEXT("s ") : TEXT(" ")
30       Обновляет SectionString операцией += с FString::JoinBy(SectionIndices, TEXT(", "), FString::FromInt)
32       Вызывает Builder.LogWarning(FString::Printf( TEXT("Material %s uses mesh data from %s but the lightmap UVs (channel %d) are nearly 100%% degenerate (in %s). Simple baking will be used as fallback"), *Material->GetName(), *MeshData->GetParent()->Name, MeshData->BakeUsingTexCoord, *SectionString))
39       Записывает в MeshData значение nullptr
40       Записывает в SectionIndices значение {}
```

<a id="sym-196944"></a>

## FGLTFMaterialConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialConverters.cpp, строка 46 · function

```
FGLTFJsonMaterial * FGLTFMaterialConverter::Convert(const UMaterialInterface * Material,const FGLTFMeshData * MeshData,FGLTFIndexArray SectionIndices)
```

AST · строки 46–56

```
48 Если (Material != FGLTFMaterialUtilities::GetDefaultMaterial())
50   Объявляет — FGLTFJsonMaterial* JsonMaterial = Builder.AddMaterial();
51   Вызывает Builder.ScheduleSlowTask<FGLTFDelayedMaterialTask>(Builder, UVOverlapChecker, UVBoundsCalculator, Material, MeshData, SectionIndices, JsonMaterial)
52   Возвращает JsonMaterial
55 Возвращает nullptr
```

<a id="sym-196945"></a>

## FGLTFMaterialProxyFactory::FGLTFMaterialProxyFactory

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.cpp, строка 17 · function

```
FGLTFMaterialProxyFactory::FGLTFMaterialProxyFactory(const UGLTFProxyOptions * Options)
```

AST · строки 17–22

```
18 Инициализирует — : Builder(TEXT(""), CreateExportOptions(Options))
20 Записывает в Builder.Texture2DConverter значение CreateTextureConverter()
21 Записывает в Builder.ImageConverter значение CreateImageConverter()
```

<a id="sym-196946"></a>

## FGLTFMaterialProxyFactory::Create

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.cpp, строка 24 · function

```
UMaterialInterface * FGLTFMaterialProxyFactory::Create(UMaterialInterface * OriginalMaterial)
```

AST · строки 24–57

```
26 Если (FGLTFProxyMaterialUtilities::IsProxyMaterial(OriginalMaterial))
28   Возвращает OriginalMaterial
31 Если (FGLTFMaterialUtilities::NeedsMeshData(OriginalMaterial))
33   Вызывает Builder.LogWarning(FString::Printf( TEXT("Material %s uses mesh data but prebaking will only use a simple quad as mesh data currently"), *OriginalMaterial->GetName()))
38 Объявляет — FGLTFJsonMaterial* JsonMaterial = Builder.AddUniqueMaterial(OriginalMaterial);
39 Если (JsonMaterial == nullptr)
42   Возвращает nullptr
45 Вызывает MakeDirectory(RootPath)
46 Вызывает Builder.ProcessSlowTasks()
48 Объявляет — UMaterialInstanceConstant* ProxyMaterial = CreateInstancedMaterial(OriginalMaterial, JsonMaterial->ShadingModel);
49 Если (ProxyMaterial != nullptr)
51   Вызывает FGLTFProxyMaterialUtilities::SetProxyMaterial(OriginalMaterial, ProxyMaterial)
52   Вызывает SetBaseProperties(ProxyMaterial, OriginalMaterial)
53   Вызывает SetProxyParameters(ProxyMaterial, *JsonMaterial)
56 Возвращает ProxyMaterial
```

<a id="sym-196947"></a>

## FGLTFMaterialProxyFactory::OpenLog

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.cpp, строка 59 · function

```
void FGLTFMaterialProxyFactory::OpenLog()
```

AST · строки 59–65

```
61 Если (Builder.HasLoggedMessages())
63   Вызывает Builder.OpenLog()
```

<a id="sym-196948"></a>

## FGLTFMaterialProxyFactory::SetBaseProperties

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.cpp, строка 67 · function

```
void FGLTFMaterialProxyFactory::SetBaseProperties(UMaterialInstanceConstant * ProxyMaterial,UMaterialInterface * OriginalMaterial)
```

AST · строки 67–98

```
69 Объявляет — const UMaterial* BaseMaterial = ProxyMaterial->GetMaterial();
71 Объявляет — const bool bTwoSided = OriginalMaterial->IsTwoSided();
72 Если (bTwoSided != BaseMaterial->IsTwoSided())
74   Записывает в ProxyMaterial->BasePropertyOverrides.bOverride_TwoSided значение true
75   Записывает в ProxyMaterial->BasePropertyOverrides.TwoSided значение bTwoSided
78 Объявляет — const bool bIsThinSurface = OriginalMaterial->IsThinSurface();
79 Если (bIsThinSurface != BaseMaterial->IsThinSurface())
81   Записывает в ProxyMaterial->BasePropertyOverrides.bOverride_bIsThinSurface значение true
82   Записывает в ProxyMaterial->BasePropertyOverrides.bIsThinSurface значение bIsThinSurface
85 Объявляет — const EBlendMode BlendMode = OriginalMaterial->GetBlendMode();
86 Если (BlendMode != BaseMaterial->GetBlendMode())
88   Записывает в ProxyMaterial->BasePropertyOverrides.bOverride_BlendMode значение true
89   Записывает в ProxyMaterial->BasePropertyOverrides.BlendMode значение BlendMode
92 Объявляет — const float OpacityMaskClipValue = OriginalMaterial->GetOpacityMaskClipValue();
93 Если (OpacityMaskClipValue != BaseMaterial->GetOpacityMaskClipValue())
95   Записывает в ProxyMaterial->BasePropertyOverrides.bOverride_OpacityMaskClipValue значение true
96   Записывает в ProxyMaterial->BasePropertyOverrides.OpacityMaskClipValue значение OpacityMaskClipValue
```

<a id="sym-196949"></a>

## FGLTFMaterialProxyFactory::SetProxyParameters

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.cpp, строка 100 · function

```
void FGLTFMaterialProxyFactory::SetProxyParameters(UMaterialInstanceConstant * ProxyMaterial,const FGLTFJsonMaterial & JsonMaterial)
```

AST · строки 100–166

```
102 Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::BaseColor, JsonMaterial.PBRMetallicRoughness.BaseColorTexture)
103 Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::BaseColorFactor, JsonMaterial.PBRMetallicRoughness.BaseColorFactor)
105 Если (JsonMaterial.ShadingModel != EGLTFJsonShadingModel::None && JsonMaterial.ShadingModel != EGLTFJsonShadingModel::Unlit && (int)JsonMaterial.ShadingModel < (int)EGLTFJsonShadingModel::NumShadingModels)
109   Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::Emissive, JsonMaterial.EmissiveTexture)
110   Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::EmissiveFactor, JsonMaterial.EmissiveFactor)
111   Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::EmissiveStrength, JsonMaterial.EmissiveStrength)
113   Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::MetallicRoughness, JsonMaterial.PBRMetallicRoughness.MetallicRoughnessTexture)
114   Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::MetallicFactor, JsonMaterial.PBRMetallicRoughness.MetallicFactor)
115   Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::RoughnessFactor, JsonMaterial.PBRMetallicRoughness.RoughnessFactor)
117   Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::Normal, JsonMaterial.NormalTexture)
118   Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::NormalScale, JsonMaterial.NormalTexture.Scale)
120   Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::Occlusion, JsonMaterial.OcclusionTexture)
121   Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::OcclusionStrength, JsonMaterial.OcclusionTexture.Strength)
123   Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::SpecularFactor, JsonMaterial.Specular.Factor)
124   Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::SpecularTexture, JsonMaterial.Specular.Texture)
126   Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::IOR, JsonMaterial.IOR.Value)
128   Если (JsonMaterial.ShadingModel == EGLTFJsonShadingModel::ClearCoat)
130     Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::ClearCoat, JsonMaterial.ClearCoat.ClearCoatTexture)
131     Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::ClearCoatFactor, JsonMaterial.ClearCoat.ClearCoatFactor)
133     Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::ClearCoatRoughness, JsonMaterial.ClearCoat.ClearCoatRoughnessTexture)
134     Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::ClearCoatRoughnessFactor, JsonMaterial.ClearCoat.ClearCoatRoughnessFactor)
136     Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::ClearCoatNormal, JsonMaterial.ClearCoat.ClearCoatNormalTexture)
137     Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::ClearCoatNormalScale, JsonMaterial.ClearCoat.ClearCoatNormalTexture.Scale)
139   Иначе
139     Если (JsonMaterial.ShadingModel == EGLTFJsonShadingModel::Sheen)
141       Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::SheenColorFactor, JsonMaterial.Sheen.ColorFactor)
142       Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::SheenColorTexture, JsonMaterial.Sheen.ColorTexture)
143       Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::SheenRoughnessFactor, JsonMaterial.Sheen.RoughnessFactor)
144       Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::SheenRoughnessTexture, JsonMaterial.Sheen.RoughnessTexture)
146     Иначе
146       Если (JsonMaterial.ShadingModel == EGLTFJsonShadingModel::Transmission)
148         Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::TransmissionFactor, JsonMaterial.Transmission.Factor)
149         Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::TransmissionTexture, JsonMaterial.Transmission.Texture)
152   Если (JsonMaterial.ShadingModel != EGLTFJsonShadingModel::SpecularGlossiness)
154     Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::IridescenceFactor, JsonMaterial.Iridescence.IridescenceFactor)
155     Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::IridescenceTexture, JsonMaterial.Iridescence.IridescenceTexture)
156     Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::IridescenceIOR, JsonMaterial.Iridescence.IridescenceIOR)
157     Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::IridescenceThicknessMinimum, JsonMaterial.Iridescence.IridescenceThicknessMinimum)
158     Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::IridescenceThicknessMaximum, JsonMaterial.Iridescence.IridescenceThicknessMaximum)
159     Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::IridescenceThicknessTexture, JsonMaterial.Iridescence.IridescenceThicknessTexture)
161     Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::AnisotropyStrength, JsonMaterial.Anisotropy.AnisotropyStrength)
162     Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::AnisotropyRotation, JsonMaterial.Anisotropy.AnisotropyRotation)
163     Вызывает SetProxyParameter(ProxyMaterial, FGLTFProxyMaterialInfo::AnisotropyTexture, JsonMaterial.Anisotropy.AnisotropyTexture)
```

<a id="sym-196950"></a>

## FGLTFMaterialProxyFactory::SetProxyParameter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.cpp, строка 168 · function

```
void FGLTFMaterialProxyFactory::SetProxyParameter(UMaterialInstanceConstant * ProxyMaterial,const TGLTFProxyMaterialParameterInfo<float> & ParameterInfo,float Scalar)
```

Передаёт управление ParameterInfo.Set с аргументами ProxyMaterial, Scalar, true. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает ParameterInfo.Set(ProxyMaterial, Scalar, true)
```

<a id="sym-196951"></a>

## FGLTFMaterialProxyFactory::SetProxyParameter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.cpp, строка 173 · function

```
void FGLTFMaterialProxyFactory::SetProxyParameter(UMaterialInstanceConstant * ProxyMaterial,const TGLTFProxyMaterialParameterInfo<FLinearColor> & ParameterInfo,const FGLTFJsonColor3 & Color)
```

AST · строки 173–176

```
175 Вызывает ParameterInfo.Set(ProxyMaterial, FLinearColor(Color.R, Color.G, Color.B), true)
```

<a id="sym-196952"></a>

## FGLTFMaterialProxyFactory::SetProxyParameter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.cpp, строка 178 · function

```
void FGLTFMaterialProxyFactory::SetProxyParameter(UMaterialInstanceConstant * ProxyMaterial,const TGLTFProxyMaterialParameterInfo<FLinearColor> & ParameterInfo,const FGLTFJsonColor4 & Color)
```

AST · строки 178–181

```
180 Вызывает ParameterInfo.Set(ProxyMaterial, FLinearColor(Color.R, Color.G, Color.B, Color.A), true)
```

<a id="sym-196953"></a>

## FGLTFMaterialProxyFactory::SetProxyParameter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.cpp, строка 183 · function

```
void FGLTFMaterialProxyFactory::SetProxyParameter(UMaterialInstanceConstant * ProxyMaterial,const FGLTFProxyMaterialTextureParameterInfo & ParameterInfo,const FGLTFJsonTextureInfo & TextureInfo)
```

AST · строки 183–197

```
185 Объявляет — UTexture* Texture = FindOrCreateTexture(TextureInfo.Index, ParameterInfo);
186 Если (Texture == nullptr)
188   Завершает вызов без значения
191 Вызывает ParameterInfo.Texture.Set(ProxyMaterial, Texture, true)
192 Вызывает ParameterInfo.UVIndex.Set(ProxyMaterial, static_cast<float>(TextureInfo.TexCoord), true)
193 Вызывает ParameterInfo.UVOffset.Set(ProxyMaterial, FLinearColor(TextureInfo.Transform.Offset.X, TextureInfo.Transform.Offset.Y, 0, 0), true)
194 Вызывает ParameterInfo.UVScale.Set(ProxyMaterial, FLinearColor(TextureInfo.Transform.Scale.X, TextureInfo.Transform.Scale.Y, 0, 0), true)
195 Вызывает ParameterInfo.UVRotation.Set(ProxyMaterial, TextureInfo.Transform.Rotation, true)
196 Вызывает ParameterInfo.TilingMethod.Set(ProxyMaterial, FLinearColor(FGLTFMaterialUtilities::FromTextureWrap(TextureInfo.Index->Sampler->WrapS), FGLTFMaterialUtilities::FromTextureWrap(TextureInfo.Index->Sampler->WrapT), 0, 0), true)
```

<a id="sym-196954"></a>

## FGLTFMaterialProxyFactory::FindOrCreateTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.cpp, строка 199 · function

```
UTexture2D * FGLTFMaterialProxyFactory::FindOrCreateTexture(FGLTFJsonTexture * JsonTexture,const FGLTFProxyMaterialTextureParameterInfo & ParameterInfo)
```

AST · строки 199–225

```
201 Если (JsonTexture == nullptr)
203   Возвращает nullptr
208 Объявляет — UTexture2D** FoundPtr = Textures.Find(JsonTexture);
209 Если (FoundPtr != nullptr)
211   Возвращает *FoundPtr
214 Объявляет — const FGLTFImageData* ImageData = Images.Find(JsonTexture->Source);
215 Если (ImageData == nullptr)
218   Возвращает nullptr
221 Объявляет — const FGLTFJsonSampler& JsonSampler = *JsonTexture->Sampler;
222 Объявляет — UTexture2D* Texture = CreateTexture(ImageData, JsonSampler, ParameterInfo);
223 Вызывает Textures.Add(JsonTexture, Texture)
224 Возвращает Texture
```

<a id="sym-196955"></a>

## FGLTFMaterialProxyFactory::CreateTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.cpp, строка 227 · function

```
UTexture2D * FGLTFMaterialProxyFactory::CreateTexture(const FGLTFImageData * ImageData,const FGLTFJsonSampler & JsonSampler,const FGLTFProxyMaterialTextureParameterInfo & ParameterInfo)
```

AST · строки 227–252

```
229 Объявляет — const bool bSRGB = ParameterInfo == FGLTFProxyMaterialInfo::BaseColor || ParameterInfo == FGLTFProxyMaterialInfo::Emissive;
230 Объявляет — const bool bNormalMap = ParameterInfo == FGLTFProxyMaterialInfo::Normal || ParameterInfo == FGLTFProxyMaterialInfo::ClearCoatNormal;
232 Объявляет — FCreateTexture2DParameters TexParams;
233 Записывает в TexParams.bUseAlpha значение !ImageData->bIgnoreAlpha
234 Записывает в TexParams.CompressionSettings значение bNormalMap ? TC_Normalmap : TC_Default
235 Записывает в TexParams.bDeferCompression значение true
236 Записывает в TexParams.bSRGB значение bSRGB
237 Записывает в TexParams.TextureGroup значение bNormalMap ? TEXTUREGROUP_WorldNormalMap : TEXTUREGROUP_World
238 Записывает в TexParams.SourceGuidHash значение FGuid()
240 Объявляет — const FString BaseName = TEXT("T_GLTF_") + ImageData->Filename;
241 Объявляет — UPackage* Package = FindOrCreatePackage(BaseName);
243 Объявляет — UTexture2D* Texture = FImageUtils::CreateTexture2D(ImageData->Size.X, ImageData->Size.Y, *ImageData->Pixels, Package, BaseName, RF_Public | RF_Standalone, TexParams);
245 Вызывает Texture->PreEditChange(nullptr)
246 Записывает в Texture->Filter значение ConvertFilter(JsonSampler.MagFilter)
247 Записывает в Texture->AddressX значение ConvertWrap(JsonSampler.WrapS)
248 Записывает в Texture->AddressY значение ConvertWrap(JsonSampler.WrapT)
249 Вызывает Texture->PostEditChange()
251 Возвращает Texture
```

<a id="sym-196956"></a>

## FGLTFMaterialProxyFactory::CreateInstancedMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.cpp, строка 254 · function

```
UMaterialInstanceConstant * FGLTFMaterialProxyFactory::CreateInstancedMaterial(UMaterialInterface * OriginalMaterial,EGLTFJsonShadingModel ShadingModel)
```

AST · строки 254–259

```
256 Объявляет — const FString BaseName = TEXT("MI_GLTF_") + OriginalMaterial->GetName();
257 Объявляет — UPackage* Package = FindOrCreatePackage(BaseName);
258 Возвращает FGLTFProxyMaterialUtilities::CreateProxyMaterial(ShadingModel, Package, *BaseName, RF_Public | RF_Standalone)
```

<a id="sym-196957"></a>

## FGLTFMaterialProxyFactory::FindOrCreatePackage

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.cpp, строка 261 · function

```
UPackage * FGLTFMaterialProxyFactory::FindOrCreatePackage(const FString & BaseName)
```

AST · строки 261–269

```
263 Объявляет — const FString PackageName = RootPath / BaseName;
264 Объявляет — UPackage* Package = CreatePackage(*PackageName);
265 Вызывает Package->FullyLoad()
266 Вызывает Package->Modify()
268 Возвращает Package
```

<a id="sym-196958"></a>

## FGLTFMaterialProxyFactory::CreateTextureConverter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.cpp, строка 271 · function

```
TUniquePtr<IGLTFTexture2DConverter> FGLTFMaterialProxyFactory::CreateTextureConverter()
```

AST · строки 271–300

```
273 Операция — class FGLTFCustomTexture2DConverter final: public IGLTFTexture2DConverter { public: FGLTFMaterialProxyFactory& Factory; FGLTFCustomTexture2DConverter(FGLTFMaterialProxyFactory& Factory) : Factory(Factory) { } protected: virtual void Sanitize(const UTexture2D*& Texture2D, bool& bToSRGB, TextureAddress& WrapS, TextureAddress& WrapT) override { bToSRGB = false; // ignore } virtual FGLTFJsonTexture* Convert(const UTexture2D* Texture2D, bool bToSRGB, TextureAddress WrapS, TextureAddress WrapT) override { FGLTFJsonTexture* Texture = Factory.Builder.AddTexture(); Factory.Textures.Add(Texture, const_cast<UTexture2D*>(Texture2D)); return Texture; } }
299 Возвращает MakeUnique<FGLTFCustomTexture2DConverter>(*this)
```

<a id="sym-196959"></a>

## FGLTFMaterialProxyFactory::CreateTextureConverter::FGLTFCustomTexture2DConverter::FGLTFCustomTexture2DConverter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.cpp, строка 279 · function

```
FGLTFMaterialProxyFactory::CreateTextureConverter::FGLTFCustomTexture2DConverter::FGLTFCustomTexture2DConverter(FGLTFMaterialProxyFactory & Factory)
```

AST · строки 279–282

```
280 Инициализирует — : Factory(Factory)
281 Пустое тело функции.
```

<a id="sym-196960"></a>

## FGLTFMaterialProxyFactory::CreateTextureConverter::FGLTFCustomTexture2DConverter::Sanitize

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.cpp, строка 286 · function

```
void FGLTFMaterialProxyFactory::CreateTextureConverter::FGLTFCustomTexture2DConverter::Sanitize(const UTexture2D * & Texture2D,bool & bToSRGB,TextureAddress & WrapS,TextureAddress & WrapT)
```

Выполняет присваивание bToSRGB из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 286–289

```
288 Записывает в bToSRGB значение false
```

<a id="sym-196961"></a>

## FGLTFMaterialProxyFactory::CreateTextureConverter::FGLTFCustomTexture2DConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.cpp, строка 291 · function

```
FGLTFJsonTexture * FGLTFMaterialProxyFactory::CreateTextureConverter::FGLTFCustomTexture2DConverter::Convert(const UTexture2D * Texture2D,bool bToSRGB,TextureAddress WrapS,TextureAddress WrapT)
```

AST · строки 291–296

```
293 Объявляет — FGLTFJsonTexture* Texture = Factory.Builder.AddTexture();
294 Вызывает Factory.Textures.Add(Texture, const_cast<UTexture2D*>(Texture2D))
295 Возвращает Texture
```

<a id="sym-196962"></a>

## FGLTFMaterialProxyFactory::CreateImageConverter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.cpp, строка 302 · function

```
TUniquePtr<IGLTFImageConverter> FGLTFMaterialProxyFactory::CreateImageConverter()
```

AST · строки 302–330

```
304 Операция — class FGLTFCustomImageConverter final: public IGLTFImageConverter { public: FGLTFMaterialProxyFactory& Factory; TSet<FString> UniqueFilenames; FGLTFCustomImageConverter(FGLTFMaterialProxyFactory& Factory) : Factory(Factory) { } protected: virtual FGLTFJsonImage* Convert(TGLTFSuperfluous<FString> Name, bool bIgnoreAlpha, FIntPoint Size, TGLTFSharedArray<FColor> Pixels) override { const FString Filename = FGLTFImageUtilities::GetUniqueFilename(Name, TEXT(""), UniqueFilenames); UniqueFilenames.Add(Filename); FGLTFJsonImage* Image = Factory.Builder.AddImage(); Factory.Images.Add(Image, { Filename, bIgnoreAlpha, Size, Pixels }); return Image; } }
329 Возвращает MakeUnique<FGLTFCustomImageConverter>(*this)
```

<a id="sym-196963"></a>

## FGLTFMaterialProxyFactory::CreateImageConverter::FGLTFCustomImageConverter::FGLTFCustomImageConverter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.cpp, строка 311 · function

```
FGLTFMaterialProxyFactory::CreateImageConverter::FGLTFCustomImageConverter::FGLTFCustomImageConverter(FGLTFMaterialProxyFactory & Factory)
```

AST · строки 311–314

```
312 Инициализирует — : Factory(Factory)
313 Пустое тело функции.
```

<a id="sym-196964"></a>

## FGLTFMaterialProxyFactory::CreateImageConverter::FGLTFCustomImageConverter::Convert

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.cpp, строка 318 · function

```
FGLTFJsonImage * FGLTFMaterialProxyFactory::CreateImageConverter::FGLTFCustomImageConverter::Convert(TGLTFSuperfluous<FString> Name,bool bIgnoreAlpha,FIntPoint Size,TGLTFSharedArray<FColor> Pixels)
```

AST · строки 318–326

```
320 Объявляет — const FString Filename = FGLTFImageUtilities::GetUniqueFilename(Name, TEXT(""), UniqueFilenames);
321 Вызывает UniqueFilenames.Add(Filename)
323 Объявляет — FGLTFJsonImage* Image = Factory.Builder.AddImage();
324 Вызывает Factory.Images.Add(Image, { Filename, bIgnoreAlpha, Size, Pixels })
325 Возвращает Image
```

<a id="sym-196965"></a>

## FGLTFMaterialProxyFactory::MakeDirectory

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.cpp, строка 332 · function

```
bool FGLTFMaterialProxyFactory::MakeDirectory(const FString & PackagePath)
```

AST · строки 332–353

```
334 Объявляет — const FString DirPath = FPaths::ConvertRelativePathToFull(FPackageName::LongPackageNameToFilename(PackagePath + TEXT("/")));
335 Если (DirPath.IsEmpty())
337   Возвращает false
340 Объявляет — bool bResult = true;
341 Если (!IFileManager::Get().DirectoryExists(*DirPath))
343   Записывает в bResult значение IFileManager::Get().MakeDirectory(*DirPath, true)
346 Если (bResult)
348   Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
349   Вызывает AssetRegistryModule.Get().AddPath(PackagePath)
352 Возвращает bResult
```

<a id="sym-196966"></a>

## FGLTFMaterialProxyFactory::CreateExportOptions

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.cpp, строка 355 · function

```
UGLTFExportOptions * FGLTFMaterialProxyFactory::CreateExportOptions(const UGLTFProxyOptions * ProxyOptions)
```

AST · строки 355–368

```
357 Объявляет — UGLTFExportOptions* ExportOptions = NewObject<UGLTFExportOptions>();
358 Вызывает ExportOptions->ResetToDefault()
359 Записывает в ExportOptions->bExportProxyMaterials значение false
360 Записывает в ExportOptions->BakeMaterialInputs значение ProxyOptions->bBakeMaterialInputs ? EGLTFMaterialBakeMode::Simple : EGLTFMaterialBakeMode::Disabled
361 Записывает в ExportOptions->bExportThinTranslucentMaterials значение ProxyOptions->bUseThinTranslucentShadingModel
362 Записывает в ExportOptions->DefaultMaterialBakeSize значение ProxyOptions->DefaultMaterialBakeSize
363 Записывает в ExportOptions->DefaultMaterialBakeFilter значение ProxyOptions->DefaultMaterialBakeFilter
364 Записывает в ExportOptions->DefaultMaterialBakeTiling значение ProxyOptions->DefaultMaterialBakeTiling
365 Записывает в ExportOptions->DefaultInputBakeSettings значение ProxyOptions->DefaultInputBakeSettings
366 Записывает в ExportOptions->bAdjustNormalmaps значение false
367 Возвращает ExportOptions
```

<a id="sym-196967"></a>

## FGLTFMaterialProxyFactory::ConvertWrap

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.cpp, строка 370 · function

```
TextureAddress FGLTFMaterialProxyFactory::ConvertWrap(EGLTFJsonTextureWrap Wrap)
```

AST · строки 370–381

```
372 Выбор ветви — switch (Wrap)
374   Ветка EGLTFJsonTextureWrap::Repeat
374     Возвращает TA_Wrap
375   Ветка EGLTFJsonTextureWrap::MirroredRepeat
375     Возвращает TA_Mirror
376   Ветка EGLTFJsonTextureWrap::ClampToEdge
376     Возвращает TA_Clamp
377   Ветка default
378     Вызывает checkNoEntry()
379     Возвращает TA_MAX
```

<a id="sym-196968"></a>

## FGLTFMaterialProxyFactory::ConvertFilter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.cpp, строка 383 · function

```
TextureFilter FGLTFMaterialProxyFactory::ConvertFilter(EGLTFJsonTextureFilter Filter)
```

AST · строки 383–397

```
385 Выбор ветви — switch (Filter)
387   Ветка EGLTFJsonTextureFilter::Nearest
387     Возвращает TF_Nearest
388   Ветка EGLTFJsonTextureFilter::NearestMipmapNearest
388     Возвращает TF_Nearest
389   Ветка EGLTFJsonTextureFilter::LinearMipmapNearest
389     Возвращает TF_Bilinear
390   Ветка EGLTFJsonTextureFilter::NearestMipmapLinear
390     Возвращает TF_Bilinear
391   Ветка EGLTFJsonTextureFilter::Linear
391     Возвращает TF_Trilinear
392   Ветка EGLTFJsonTextureFilter::LinearMipmapLinear
392     Возвращает TF_Trilinear
393   Ветка default
394     Вызывает checkNoEntry()
395     Возвращает TF_MAX
```

<a id="sym-196969"></a>

## FGLTFMaterialProxyFactory::FGLTFMaterialProxyFactory

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.h, строка 18 · prototype

```
FGLTFMaterialProxyFactory::FGLTFMaterialProxyFactory(const UGLTFProxyOptions * Options=nullptr)
```

[Разбор связанной реализации](symbols-0197.md#sym-196945)

<a id="sym-196970"></a>

## FGLTFMaterialProxyFactory::Create

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.h, строка 20 · prototype

```
UMaterialInterface * FGLTFMaterialProxyFactory::Create(UMaterialInterface * OriginalMaterial)
```

[Разбор связанной реализации](symbols-0197.md#sym-196946)

<a id="sym-196971"></a>

## FGLTFMaterialProxyFactory::OpenLog

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.h, строка 21 · prototype

```
void FGLTFMaterialProxyFactory::OpenLog()
```

[Разбор связанной реализации](symbols-0197.md#sym-196947)

<a id="sym-196972"></a>

## FGLTFMaterialProxyFactory::SetBaseProperties

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.h, строка 35 · prototype

```
void FGLTFMaterialProxyFactory::SetBaseProperties(UMaterialInstanceConstant * ProxyMaterial,UMaterialInterface * OriginalMaterial)
```

[Разбор связанной реализации](symbols-0197.md#sym-196948)

<a id="sym-196973"></a>

## FGLTFMaterialProxyFactory::SetProxyParameters

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.h, строка 36 · prototype

```
void FGLTFMaterialProxyFactory::SetProxyParameters(UMaterialInstanceConstant * ProxyMaterial,const FGLTFJsonMaterial & JsonMaterial)
```

[Разбор связанной реализации](symbols-0197.md#sym-196949)

<a id="sym-196974"></a>

## FGLTFMaterialProxyFactory::SetProxyParameter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.h, строка 38 · prototype

```
void FGLTFMaterialProxyFactory::SetProxyParameter(UMaterialInstanceConstant * ProxyMaterial,const TGLTFProxyMaterialParameterInfo<float> & ParameterInfo,float Scalar)
```

[Разбор связанной реализации](symbols-0197.md#sym-196950)

<a id="sym-196975"></a>

## FGLTFMaterialProxyFactory::SetProxyParameter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.h, строка 39 · prototype

```
void FGLTFMaterialProxyFactory::SetProxyParameter(UMaterialInstanceConstant * ProxyMaterial,const TGLTFProxyMaterialParameterInfo<FLinearColor> & ParameterInfo,const FGLTFJsonColor3 & Color)
```

[Разбор связанной реализации](symbols-0197.md#sym-196951)

<a id="sym-196976"></a>

## FGLTFMaterialProxyFactory::SetProxyParameter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.h, строка 40 · prototype

```
void FGLTFMaterialProxyFactory::SetProxyParameter(UMaterialInstanceConstant * ProxyMaterial,const TGLTFProxyMaterialParameterInfo<FLinearColor> & ParameterInfo,const FGLTFJsonColor4 & Color)
```

[Разбор связанной реализации](symbols-0197.md#sym-196952)

<a id="sym-196977"></a>

## FGLTFMaterialProxyFactory::SetProxyParameter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.h, строка 41 · prototype

```
void FGLTFMaterialProxyFactory::SetProxyParameter(UMaterialInstanceConstant * ProxyMaterial,const FGLTFProxyMaterialTextureParameterInfo & ParameterInfo,const FGLTFJsonTextureInfo & TextureInfo)
```

[Разбор связанной реализации](symbols-0197.md#sym-196953)

<a id="sym-196978"></a>

## FGLTFMaterialProxyFactory::FindOrCreateTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.h, строка 43 · prototype

```
UTexture2D * FGLTFMaterialProxyFactory::FindOrCreateTexture(FGLTFJsonTexture * JsonTexture,const FGLTFProxyMaterialTextureParameterInfo & ParameterInfo)
```

[Разбор связанной реализации](symbols-0197.md#sym-196954)

<a id="sym-196979"></a>

## FGLTFMaterialProxyFactory::CreateTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.h, строка 44 · prototype

```
UTexture2D * FGLTFMaterialProxyFactory::CreateTexture(const FGLTFImageData * ImageData,const FGLTFJsonSampler & JsonSampler,const FGLTFProxyMaterialTextureParameterInfo & ParameterInfo)
```

[Разбор связанной реализации](symbols-0197.md#sym-196955)

<a id="sym-196980"></a>

## FGLTFMaterialProxyFactory::CreateInstancedMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.h, строка 46 · prototype

```
UMaterialInstanceConstant * FGLTFMaterialProxyFactory::CreateInstancedMaterial(UMaterialInterface * OriginalMaterial,EGLTFJsonShadingModel ShadingModel)
```

[Разбор связанной реализации](symbols-0197.md#sym-196956)

<a id="sym-196981"></a>

## FGLTFMaterialProxyFactory::FindOrCreatePackage

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.h, строка 48 · prototype

```
UPackage * FGLTFMaterialProxyFactory::FindOrCreatePackage(const FString & BaseName)
```

[Разбор связанной реализации](symbols-0197.md#sym-196957)

<a id="sym-196982"></a>

## FGLTFMaterialProxyFactory::CreateTextureConverter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.h, строка 50 · prototype

```
TUniquePtr<IGLTFTexture2DConverter> FGLTFMaterialProxyFactory::CreateTextureConverter()
```

[Разбор связанной реализации](symbols-0197.md#sym-196958)

<a id="sym-196983"></a>

## FGLTFMaterialProxyFactory::CreateImageConverter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.h, строка 51 · prototype

```
TUniquePtr<IGLTFImageConverter> FGLTFMaterialProxyFactory::CreateImageConverter()
```

[Разбор связанной реализации](symbols-0197.md#sym-196962)

<a id="sym-196984"></a>

## FGLTFMaterialProxyFactory::MakeDirectory

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.h, строка 53 · prototype

```
bool FGLTFMaterialProxyFactory::MakeDirectory(const FString & String)
```

[Разбор связанной реализации](symbols-0197.md#sym-196965)

<a id="sym-196985"></a>

## FGLTFMaterialProxyFactory::CreateExportOptions

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.h, строка 55 · prototype

```
UGLTFExportOptions * FGLTFMaterialProxyFactory::CreateExportOptions(const UGLTFProxyOptions * ProxyOptions)
```

[Разбор связанной реализации](symbols-0197.md#sym-196966)

<a id="sym-196986"></a>

## FGLTFMaterialProxyFactory::ConvertWrap

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.h, строка 57 · prototype

```
TextureAddress FGLTFMaterialProxyFactory::ConvertWrap(EGLTFJsonTextureWrap Wrap)
```

[Разбор связанной реализации](symbols-0197.md#sym-196967)

<a id="sym-196987"></a>

## FGLTFMaterialProxyFactory::ConvertFilter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialProxyFactory.h, строка 58 · prototype

```
TextureFilter FGLTFMaterialProxyFactory::ConvertFilter(EGLTFJsonTextureFilter Filter)
```

[Разбор связанной реализации](symbols-0197.md#sym-196968)

<a id="sym-196988"></a>

## FGLTFMaterialUtilities::GetDefaultMaterial

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 38 · function

```
UMaterialInterface * FGLTFMaterialUtilities::GetDefaultMaterial()
```

AST · строки 38–42

```
40 Объявляет — static UMaterial* DefaultMaterial = FGLTFProxyMaterialUtilities::GetBaseMaterial(EGLTFJsonShadingModel::Default);
41 Возвращает DefaultMaterial
```

<a id="sym-196989"></a>

## FGLTFMaterialUtilities::IsClearCoatBottomNormalEnabled

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 44 · function

```
bool FGLTFMaterialUtilities::IsClearCoatBottomNormalEnabled()
```

AST · строки 44–47

```
46 Возвращает GetDefault<URendererSettings>()->bClearCoatEnableSecondNormal != 0
```

<a id="sym-196990"></a>

## FGLTFMaterialUtilities::IsNormalMap

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 52 · function

```
bool FGLTFMaterialUtilities::IsNormalMap(const FMaterialPropertyEx & Property)
```

AST · строки 52–55

```
54 Возвращает Property == MP_Normal || Property == FMaterialPropertyEx::ClearCoatBottomNormal
```

<a id="sym-196991"></a>

## FGLTFMaterialUtilities::IsSRGB

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 57 · function

```
bool FGLTFMaterialUtilities::IsSRGB(const FMaterialPropertyEx & Property)
```

AST · строки 57–60

```
59 Возвращает Property == MP_BaseColor || Property == MP_EmissiveColor || Property == MP_SubsurfaceColor || Property == FMaterialPropertyEx::TransmittanceColor
```

<a id="sym-196992"></a>

## FGLTFMaterialUtilities::GetAttributeID

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 62 · function

```
FGuid FGLTFMaterialUtilities::GetAttributeID(const FMaterialPropertyEx & Property)
```

AST · строки 62–67

```
64 Возвращает Property.IsCustomOutput() ? FMaterialAttributeDefinitionMap::GetCustomAttributeID(Property.CustomOutput.ToString()) : FMaterialAttributeDefinitionMap::GetID(Property.Type)
```

<a id="sym-196993"></a>

## FGLTFMaterialUtilities::GetAttributeIDChecked

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 69 · function

```
FGuid FGLTFMaterialUtilities::GetAttributeIDChecked(const FMaterialPropertyEx & Property)
```

AST · строки 69–74

```
71 Объявляет — const FGuid AttributeID = GetAttributeID(Property);
72 Вызывает check(AttributeID != FMaterialAttributeDefinitionMap::GetDefaultID())
73 Возвращает AttributeID
```

<a id="sym-196994"></a>

## FGLTFMaterialUtilities::GetPropertyDefaultValue

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 76 · function

```
FVector4f FGLTFMaterialUtilities::GetPropertyDefaultValue(const FMaterialPropertyEx & Property)
```

AST · строки 76–79

```
78 Возвращает FMaterialAttributeDefinitionMap::GetDefaultValue(GetAttributeIDChecked(Property))
```

<a id="sym-196995"></a>

## FGLTFMaterialUtilities::GetPropertyMask

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 81 · function

```
FVector4f FGLTFMaterialUtilities::GetPropertyMask(const FMaterialPropertyEx & Property)
```

AST · строки 81–94

```
83 Выбор ветви — switch (FMaterialAttributeDefinitionMap::GetValueType(GetAttributeIDChecked(Property)))
85   Ветка MCT_Float
86   Ветка MCT_Float1
86     Возвращает FVector4f(1, 0, 0, 0)
87   Ветка MCT_Float2
87     Возвращает FVector4f(1, 1, 0, 0)
88   Ветка MCT_Float3
88     Возвращает FVector4f(1, 1, 1, 0)
89   Ветка MCT_Float4
89     Возвращает FVector4f(1, 1, 1, 1)
90   Ветка default
91     Вызывает checkNoEntry()
92     Возвращает FVector4f()
```

<a id="sym-196996"></a>

## FGLTFMaterialUtilities::GetInputForProperty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 96 · function

```
const FExpressionInput * FGLTFMaterialUtilities::GetInputForProperty(const UMaterialInterface * Material,const FMaterialPropertyEx & Property)
```

AST · строки 96–113

```
98 Если (Property.IsCustomOutput())
100   Объявляет — const FString FunctionName = Property.CustomOutput.ToString();
101   Объявляет — const UMaterialExpressionCustomOutput* CustomOutput = GetCustomOutputByName(Material, FunctionName);
102   Если (CustomOutput == nullptr)
104     Возвращает nullptr
108   Возвращает const_cast<UMaterialExpressionCustomOutput*>(CustomOutput)->GetInput(0)
111 Объявляет — UMaterial* UnderlyingMaterial = const_cast<UMaterial*>(Material->GetMaterial());
112 Возвращает UnderlyingMaterial->GetExpressionInputForProperty(Property.Type)
```

<a id="sym-196997"></a>

## FGLTFMaterialUtilities::GetCustomOutputByName

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 115 · function

```
UMaterialExpressionCustomOutput * FGLTFMaterialUtilities::GetCustomOutputByName(const UMaterialInterface * Material,const FString & FunctionName)
```

AST · строки 115–127

```
117 Перебор — for (const TObjectPtr<UMaterialExpression>& Expression : Material->GetMaterial()->GetExpressions())
119   Объявляет — UMaterialExpressionCustomOutput* CustomOutput = Cast<UMaterialExpressionCustomOutput>(Expression);
120   Если (CustomOutput != nullptr && CustomOutput->GetFunctionName() == FunctionName)
122     Возвращает CustomOutput
126 Возвращает nullptr
```

<a id="sym-196998"></a>

## FGLTFMaterialUtilities::BakeMaterialProperty

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 129 · function

```
FGLTFPropertyBakeOutput FGLTFMaterialUtilities::BakeMaterialProperty(const FIntPoint & OutputSize,const FMaterialPropertyEx & Property,const UMaterialInterface * Material,const FBox2f & TexCoordBounds,int32 TexCoordIndex,const FGLTFMeshData * MeshData,const FGLTFIndexArray & MeshSectionIndices,bool bFillAlpha,bool bAdjustNormalmaps)
```

AST · строки 129–191

```
131 Объявляет — FMeshData MeshSet;
132 Записывает в MeshSet.TextureCoordinateBox значение FBox2D(TexCoordBounds)
133 Записывает в MeshSet.TextureCoordinateIndex значение TexCoordIndex
134 Записывает в MeshSet.MaterialIndices значение MeshSectionIndices
135 Если (MeshData != nullptr)
137   Записывает в MeshSet.MeshDescription значение const_cast<FMeshDescription*>(&MeshData->Description)
138   Записывает в MeshSet.LightMap значение MeshData->LightMap
139   Записывает в MeshSet.LightMapIndex значение MeshData->LightMapTexCoord
140   Записывает в MeshSet.LightmapResourceCluster значение MeshData->LightMapResourceCluster
141   Записывает в MeshSet.PrimitiveData значение MeshData->PrimitiveData
144 Объявляет — FMaterialDataEx MatSet;
145 Записывает в MatSet.Material значение const_cast<UMaterialInterface*>(Material)
146 Вызывает MatSet.PropertySizes.Add(Property, OutputSize)
147 Записывает в MatSet.bTangentSpaceNormal значение true
149 Объявляет — TArray<FMeshData*> MeshSettings;
150 Объявляет — TArray<FMaterialDataEx*> MatSettings;
151 Вызывает MeshSettings.Add(&MeshSet)
152 Вызывает MatSettings.Add(&MatSet)
154 Объявляет — TArray<FBakeOutputEx> BakeOutputs;
155 Объявляет — IMaterialBakingModule& Module = FModuleManager::Get().LoadModuleChecked<IMaterialBakingModule>("MaterialBaking");
157 Вызывает Module.SetLinearBake(true)
158 Вызывает Module.BakeMaterials(MatSettings, MeshSettings, BakeOutputs)
159 Объявляет — const bool bIsLinearBake = Module.IsLinearBake(Property);
160 Вызывает Module.SetLinearBake(false)
162 Объявляет — FBakeOutputEx& BakeOutput = BakeOutputs[0];
164 Объявляет — TGLTFSharedArray<FColor> BakedPixels = MakeShared<TArray<FColor>>(MoveTemp(BakeOutput.PropertyData.FindChecked(Property)));
165 Объявляет — const FIntPoint BakedSize = BakeOutput.PropertySizes.FindChecked(Property);
166 Объявляет — const float EmissiveScale = BakeOutput.EmissiveScale;
168 Если (bFillAlpha)
172   Перебор — for (FColor& Pixel: *BakedPixels)
174     Записывает в Pixel.A значение 255
178 Если (bAdjustNormalmaps && IsNormalMap(Property))
181   Вызывает FGLTFTextureUtilities::FlipGreenChannel(*BakedPixels)
184 Объявляет — bool bFromSRGB = !bIsLinearBake;
185 Объявляет — FGLTFPropertyBakeOutput PropertyBakeOutput(BakedPixels, BakedSize, EmissiveScale, bFromSRGB);
187 Объявляет — bool bToSRGB = IsSRGB(Property);
188 Вызывает FGLTFTextureUtilities::TransformColorSpace(*BakedPixels, bFromSRGB, bToSRGB)
190 Возвращает PropertyBakeOutput
```

<a id="sym-196999"></a>

## FGLTFMaterialUtilities::AddTexture

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 193 · function

```
FGLTFJsonTexture * FGLTFMaterialUtilities::AddTexture(FGLTFConvertBuilder & Builder,TGLTFSharedArray<FColor> & Pixels,const FIntPoint & TextureSize,bool bIgnoreAlpha,bool bIsNormalMap,const FString & TextureName,TextureAddress TextureAddress,TextureFilter TextureFilter)
```

AST · строки 193–202

```
196 Объявляет — FGLTFJsonTexture* JsonTexture = Builder.AddTexture();
197 Записывает в JsonTexture->Name значение TextureName
198 Записывает в JsonTexture->Sampler значение Builder.AddUniqueSampler(TextureAddress, TextureFilter)
199 Записывает в JsonTexture->Source значение Builder.AddUniqueImage(Pixels, TextureSize, bIgnoreAlpha, TextureName)
201 Возвращает JsonTexture
```

<a id="sym-197000"></a>

## FGLTFMaterialUtilities::GetMask

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/Private/Converters/GLTFMaterialUtilities.cpp, строка 204 · function

```
FLinearColor FGLTFMaterialUtilities::GetMask(const FExpressionInput & ExpressionInput)
```

AST · строки 204–212

```
206 Возвращает FLinearColor( static_cast<float>(ExpressionInput.MaskR), static_cast<float>(ExpressionInput.MaskG), static_cast<float>(ExpressionInput.MaskB), static_cast<float>(ExpressionInput.MaskA) )
```

