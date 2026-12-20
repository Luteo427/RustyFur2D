# Записи 403001–404000

[По модулям](README.md) · [Предыдущий том](symbols-0403.md) · [Следующий том](symbols-0405.md)

<a id="sym-403001"></a>

## NiagaraShaderMapAppendKeyString

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 524 · function

```
void NiagaraShaderMapAppendKeyString(EShaderPlatform Platform,FString & KeyString)
```

AST · строки 524–528

```
525 Пустое тело функции.
```

<a id="sym-403002"></a>

## GetNiagaraShaderMapKeyString

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 531 · function

```
FString GetNiagaraShaderMapKeyString(const FNiagaraShaderMapId & ShaderMapId,EShaderPlatform Platform)
```

AST · строки 531–542

```
533 Объявляет — static const FString NIAGARASHADERMAP_DERIVEDDATA_VER = FDevSystemGuids::GetSystemGuid(FDevSystemGuids::Get().NIAGARASHADERMAP_DERIVEDDATA_VER).ToString(EGuidFormats::DigitsWithHyphens);
535 Объявляет — FName Format = LegacyShaderPlatformToShaderFormat(Platform);
536 Объявляет — FString ShaderMapKeyString = Format.ToString() + TEXT("_") + FString(FString::FromInt(GetTargetPlatformManagerRef().ShaderFormatVersion(Format))) + TEXT("_");
537 Вызывает NiagaraShaderMapAppendKeyString(Platform, ShaderMapKeyString)
538 Вызывает ShaderMapAppendKeyString(Platform, ShaderMapKeyString)
539 Вызывает ShaderMapId.AppendKeyString(ShaderMapKeyString)
540 Объявляет — static UE::DerivedData::FCacheBucket LegacyBucket(TEXTVIEW("LegacyNIAGARASM"), TEXTVIEW("NiagaraShader"));
541 Возвращает FDerivedDataCacheInterface::BuildCacheKey(TEXT("NIAGARASM"), *NIAGARASHADERMAP_DERIVEDDATA_VER, *ShaderMapKeyString)
```

<a id="sym-403003"></a>

## FNiagaraShaderMap::LoadFromDerivedDataCache

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 544 · function

```
void FNiagaraShaderMap::LoadFromDerivedDataCache(const FNiagaraShaderScript * Script,const FNiagaraShaderMapId & ShaderMapId,EShaderPlatform Platform,FNiagaraShaderMapRef & InOutShaderMap)
```

AST с фрагментами · строки 544–591

```
546 Если (InOutShaderMap != NULL)
548   Вызывает check(InOutShaderMap->GetShaderPlatform() == Platform)
550 Иначе
553   Вложенное определение — STAT(double NiagaraShaderDDCTime = 0);
589   Вызывает INC_FLOAT_STAT_BY(STAT_ShaderCompiling_DDCLoading,(float)NiagaraShaderDDCTime)
```

<a id="sym-403004"></a>

## FNiagaraShaderMap::SaveToDerivedDataCache

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 593 · function

```
void FNiagaraShaderMap::SaveToDerivedDataCache(const FNiagaraShaderScript * Script)
```

AST с фрагментами · строки 593–603

```
595 Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = NiagaraShaderCookStats::UsageStats.TimeSyncWork())
595 Операция — ;
596 Объявляет — TArray<uint8> SaveData;
597 Объявляет — FMemoryWriter Ar(SaveData, true);
598 Объявляет — FShaderSerializeContext Ctx(Ar);
599 Вызывает Serialize(Ctx)
601 Вызывает GetDerivedDataCacheRef().Put(*GetNiagaraShaderMapKeyString(GetContent()->ShaderMapId, GetShaderPlatform()), SaveData, Script ? Script->GetFriendlyName() : TEXT(""))
602 Вызывает COOK_STAT(Timer.AddMiss(SaveData.Num()))
```

<a id="sym-403005"></a>

## FNiagaraShaderMap::Compile

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 611 · function

```
void FNiagaraShaderMap::Compile(FNiagaraShaderScript * Script,const FNiagaraShaderMapId & InShaderMapId,TRefCountPtr<FSharedShaderCompilerEnvironment> CompilationEnvironment,EShaderPlatform InPlatform,bool bSynchronousCompile,bool bApplyCompletedShaderMapForRendering)
```

AST · строки 611–725

```
619 Если (FPlatformProperties::RequiresCookedData())
621   Вызывает UE_LOGF(LogShaders, Fatal, "Trying to compile Niagara shader %ls at run-time, which is not supported on consoles!", *Script->GetFriendlyName() )
623 Иначе
627   Вызывает check(NumRefs > 0)
630   Вызывает check(IsInGameThread())
632   Объявляет — TArray<FNiagaraShaderScript*>* CorrespondingScripts = NiagaraShaderMapsBeingCompiled.Find(this);
634   Если (CorrespondingScripts)
636     Вызывает check(!bSynchronousCompile)
637     Вызывает CorrespondingScripts->AddUnique(Script)
639   Иначе
641     Вызывает Script->RemoveOutstandingCompileId(CompilingId)
643     Записывает в CompilingId значение FShaderCommonCompileJob::GetNextJobId()
644     Вызывает Script->AddCompileId(CompilingId)
646     Объявляет — TArray<FNiagaraShaderScript*> NewCorrespondingScripts;
647     Вызывает NewCorrespondingScripts.Add(Script)
648     Вызывает NiagaraShaderMapsBeingCompiled.Add(this, NewCorrespondingScripts)
650     Вызывает Script->SetupShaderCompilationEnvironment(InPlatform, *CompilationEnvironment)
653     Объявляет — FNiagaraShaderMapContent* NewContent = new FNiagaraShaderMapContent(InPlatform);
654     Записывает в NewContent->ShaderMapId значение InShaderMapId
655     Вызывает AssignContent(NewContent)
657     Объявляет — uint32 NumShaders = 0;
658     Объявляет — TArray<FShaderCommonCompileJobPtr> NewJobs;
661     Цикл — for(TLinkedList<FShaderType*>::TIterator ShaderTypeIt(FShaderType::GetTypeList());ShaderTypeIt;ShaderTypeIt.Next())
663       Объявляет — FNiagaraShaderType* ShaderType = ShaderTypeIt->GetNiagaraShaderType();
664       Если (ShaderType && ShouldCacheNiagaraShader(ShaderType, InPlatform, Script))
667         Объявляет — TArray<FString> ShaderErrors;
669         Цикл — for (int32 PermutationId = 0; PermutationId < Script->GetNumPermutations(); ++PermutationId)
672           Если (!NewContent->HasShader(ShaderType, PermutationId))
674             Вызывает ShaderType->BeginCompileShader( CompilingId, PermutationId, Script, CompilationEnvironment, InPlatform, NewJobs, FShaderTarget(ShaderType->GetFrequency(), InPlatform) )
684           Операция — NumShaders++
687       Иначе
687         Если (ShaderType)
689           Вызывает UE_LOGF(LogShaders, Display, "Skipping compilation of %ls as it isn't supported on this target type.", *Script->SourceName)
690           Вызывает Script->RemoveOutstandingCompileId(CompilingId)
693           Если (!FUObjectThreadContext::Get().IsRoutingPostLoad)
695             Вызывает Script->NotifyCompilationFinished()
700     Если (!CorrespondingScripts)
702       Вызывает UE_LOGF(LogShaders, Log, "		%u Shaders", NumShaders)
706     Вызывает Register(InPlatform)
709     Записывает в bCompilationFinalized значение false
712     Записывает в bCompiledSuccessfully значение false
714     Вызывает GNiagaraShaderCompilationManager.AddJobs(NewJobs)
717     Если (bSynchronousCompile)
719       Объявляет — TArray<int32> CurrentShaderMapId;
720       Вызывает CurrentShaderMapId.Add(CompilingId)
721       Вызывает GNiagaraShaderCompilationManager.FinishCompilation(CurrentShaderMapId)
```

<a id="sym-403006"></a>

## FNiagaraShaderMap::CreateCompileJobs

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 734 · function

```
void FNiagaraShaderMap::CreateCompileJobs(const FNiagaraShaderType * ShaderType,FStringView FriendlyName,const FNiagaraShaderMapId & InShaderMapId,FStringView ScriptSource,TRefCountPtr<FSharedShaderCompilerEnvironment> CompilationEnvironment,TConstArrayView<FSimulationStageMetaData> StageMetaData,int32 PermutationCount,EShaderPlatform InPlatform,TSharedPtr<FNiagaraShaderScriptParametersMetadata> ShaderParameters,TArray<TRefCountPtr<FShaderCommonCompileJob>> & CompileJobs)
```

AST · строки 734–788

```
746 Если (FPlatformProperties::RequiresCookedData())
748   Завершает вызов без значения
753 Вызывает check(NumRefs > 0)
756 Записывает в CompilingId значение FShaderCommonCompileJob::GetNextJobId()
759 Объявляет — FNiagaraShaderMapContent* NewContent = new FNiagaraShaderMapContent(InPlatform);
760 Записывает в NewContent->ShaderMapId значение InShaderMapId
761 Вызывает AssignContent(NewContent)
764 Цикл — for (int32 PermutationId = 0; PermutationId < PermutationCount; ++PermutationId)
766   Вызывает ShaderType->BeginCompileShaderFromSource( FriendlyName, CompilingId, PermutationId, ShaderParameters.ToSharedRef(), CompilationEnvironment, ScriptSource, InPlatform, StageMetaData[PermutationId], FShaderTarget(ShaderType->GetFrequency(), InPlatform), CompileJobs )
781 Вызывает Register(InPlatform)
784 Записывает в bCompilationFinalized значение false
787 Записывает в bCompiledSuccessfully значение false
```

<a id="sym-403007"></a>

## FNiagaraShaderMap::ProcessCompilationResultsForSingleJob

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 790 · function

```
FShader * FNiagaraShaderMap::ProcessCompilationResultsForSingleJob(const TRefCountPtr<class FShaderCommonCompileJob> & SingleJob,uint64 ShaderMapHash)
```

AST · строки 790–810

```
792 Объявляет — auto CurrentJob = SingleJob->GetSingleShaderJob();
793 Вызывает check(CurrentJob->Id == CompilingId)
795 Вызывает GetResourceCode()->AddShaderCompilerOutput(CurrentJob->Output, CurrentJob->Key, SingleJob->GetSingleShaderJob()->Input.GenerateDebugInfo())
797 Объявляет — FShader* Shader = nullptr;
799 Объявляет — const FNiagaraShaderType* NiagaraShaderType = CurrentJob->Key.ShaderType->GetNiagaraShaderType();
800 Вызывает check(NiagaraShaderType)
801 Записывает в Shader значение NiagaraShaderType->FinishCompileShader(ShaderMapHash, *CurrentJob)
802 Записывает в bCompiledSuccessfully значение CurrentJob->bSucceeded
804 Объявляет — FNiagaraShader* NiagaraShader = static_cast<FNiagaraShader*>(Shader);
807 Вызывает check(Shader && Shader->GetCodeSize() > 0)
808 Вызывает check(!GetContent()->HasShader(NiagaraShaderType, CurrentJob->Key.PermutationId))
809 Возвращает GetMutableContent()->FindOrAddShader(NiagaraShaderType->GetHashedName(), CurrentJob->Key.PermutationId, Shader)
```

<a id="sym-403008"></a>

## FNiagaraShaderMap::ProcessAndFinalizeShaderCompileJob

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 812 · function

```
void FNiagaraShaderMap::ProcessAndFinalizeShaderCompileJob(const TRefCountPtr<FShaderCommonCompileJob> & SingleJob)
```

AST · строки 812–822

```
814 Объявляет — uint64 ShaderMapHash = GetContent()->ShaderMapId.GetScriptHash();
816 Вызывает ProcessCompilationResultsForSingleJob(SingleJob, ShaderMapHash)
818 Вызывает FinalizeContent()
821 Записывает в bCompilationFinalized значение true
```

<a id="sym-403009"></a>

## FNiagaraShaderMap::ProcessCompilationResults

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 824 · function

```
bool FNiagaraShaderMap::ProcessCompilationResults(const TArray<FNiagaraShaderScript * > & InScripts,const TArray<FShaderCommonCompileJobPtr> & InCompilationResults,int32 & InOutJobIndex,float & TimeBudget)
```

AST · строки 824–857

```
826 Вызывает check(InOutJobIndex < InCompilationResults.Num())
828 Объявляет — double StartTime = FPlatformTime::Seconds();
830 Объявляет — uint64 ShaderMapHash = GetContent()->ShaderMapId.GetScriptHash();
832 Тело цикла — do
835   Вызывает ProcessCompilationResultsForSingleJob(InCompilationResults[InOutJobIndex], ShaderMapHash)
838   Операция — InOutJobIndex++
840   Объявляет — double NewStartTime = FPlatformTime::Seconds();
841   Обновляет TimeBudget операцией -= с NewStartTime - StartTime
842   Записывает в StartTime значение NewStartTime
832 Условие продолжения — ((TimeBudget > 0.0f) && (InOutJobIndex < InCompilationResults.Num()))
846 Если (InOutJobIndex == InCompilationResults.Num())
848   Вызывает FinalizeContent()
850   Вызывает SaveToDerivedDataCache(InScripts.IsEmpty() ? nullptr : InScripts.Top())
852   Записывает в bCompilationFinalized значение true
853   Возвращает true
856 Возвращает false
```

<a id="sym-403010"></a>

## FNiagaraShaderMap::TryToAddToExistingCompilationTask

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 859 · function

```
bool FNiagaraShaderMap::TryToAddToExistingCompilationTask(FNiagaraShaderScript * Script)
```

AST · строки 859–876

```
861 Вызывает check(NumRefs > 0)
863 Вызывает check(IsInGameThread())
864 Объявляет — TArray<FNiagaraShaderScript*>* CorrespondingScripts = FNiagaraShaderMap::NiagaraShaderMapsBeingCompiled.Find(this);
866 Если (CorrespondingScripts)
868   Вызывает CorrespondingScripts->AddUnique(Script)
870   Вызывает UE_LOGF(LogShaders, Log, "TryToAddToExistingCompilationTask %p %d", Script, GetCompilingId())
872   Возвращает true
875 Возвращает false
```

<a id="sym-403011"></a>

## FNiagaraShaderMap::IsNiagaraShaderComplete

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 878 · function

```
bool FNiagaraShaderMap::IsNiagaraShaderComplete(const FNiagaraShaderScript * Script,const FNiagaraShaderType * ShaderType,bool bSilent)
```

AST · строки 878–897

```
881 Если (ShouldCacheNiagaraShader(ShaderType, GetShaderPlatform(), Script))
883   Цикл — for (int32 PermutationId = 0; PermutationId < Script->GetNumPermutations(); ++PermutationId)
885     Если (!GetContent()->HasShader((FShaderType*)ShaderType, PermutationId))
887       Если (!bSilent)
889         Вызывает UE_LOGF(LogShaders, Warning, "Incomplete shader %ls, missing FNiagaraShader %ls.", *Script->GetFriendlyName(), ShaderType->GetName())
891       Возвращает false
896 Возвращает true
```

<a id="sym-403012"></a>

## FNiagaraShaderMap::IsComplete

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 899 · function

```
bool FNiagaraShaderMap::IsComplete(const FNiagaraShaderScript * Script,bool bSilent)
```

AST · строки 899–927

```
901 Вызывает check(!GIsThreadedRendering || !IsInActualRenderingThread())
904 Вызывает check(NumRefs > 0)
906 Вызывает check(IsInGameThread())
907 Объявляет — const TArray<FNiagaraShaderScript*>* CorrespondingScripts = FNiagaraShaderMap::NiagaraShaderMapsBeingCompiled.Find(this);
909 Если (CorrespondingScripts)
911   Вызывает check(!bCompilationFinalized)
912   Возвращает false
916 Цикл — for(TLinkedList<FShaderType*>::TIterator ShaderTypeIt(FShaderType::GetTypeList());ShaderTypeIt;ShaderTypeIt.Next())
919   Объявляет — const FNiagaraShaderType* ShaderType = ShaderTypeIt->GetNiagaraShaderType();
920   Если (ShaderType && !IsNiagaraShaderComplete(Script, ShaderType, bSilent))
922     Возвращает false
926 Возвращает true
```

<a id="sym-403013"></a>

## FNiagaraShaderMap::GetShaderList

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 931 · function

```
void FNiagaraShaderMap::GetShaderList(TMap<FShaderId,TShaderRef<FShader>> & OutShaders) const
```

AST · строки 931–934

```
933 Вызывает GetContent()->GetShaderList(*this, 0u, OutShaders)
```

<a id="sym-403014"></a>

## FNiagaraShaderMap::GetShaderList

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 936 · function

```
void FNiagaraShaderMap::GetShaderList(TMap<FHashedName,TShaderRef<FShader>> & OutShaders) const
```

AST · строки 936–939

```
938 Вызывает GetContent()->GetShaderList(*this, OutShaders)
```

<a id="sym-403015"></a>

## FNiagaraShaderMap::GetShaderPipelineList

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 941 · function

```
void FNiagaraShaderMap::GetShaderPipelineList(TArray<FShaderPipelineRef> & OutShaderPipelines) const
```

AST · строки 941–944

```
943 Вызывает GetContent()->GetShaderPipelineList(*this, OutShaderPipelines, FShaderPipeline::EAll)
```

<a id="sym-403016"></a>

## FNiagaraShaderMap::Register

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 949 · function

```
void FNiagaraShaderMap::Register(EShaderPlatform InShaderPlatform)
```

AST · строки 949–967

```
951 Объявляет — extern int32 GCreateNiagaraShadersOnLoad;
952 Если (GCreateNiagaraShadersOnLoad && GetShaderPlatform() == InShaderPlatform)
957 Если (!bRegistered)
959   Вызывает INC_DWORD_STAT(STAT_Shaders_NumShaderMaps)
963 Объявляет — FScopeLock ScopeLock(&GIdToNiagaraShaderMapCS);
964 Вызывает GIdToNiagaraShaderMap[GetShaderPlatform()].Add(GetContent()->ShaderMapId, this)
965 Записывает в bRegistered значение true
```

<a id="sym-403017"></a>

## FNiagaraShaderMap::AddRef

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 969 · function

```
void FNiagaraShaderMap::AddRef()
```

AST · строки 969–974

```
971 Объявляет — FScopeLock ScopeLock(&GIdToNiagaraShaderMapCS);
972 Вызывает check(!bDeletedThroughDeferredCleanup)
973 Операция — ++NumRefs
```

<a id="sym-403018"></a>

## FNiagaraShaderMap::Release

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 976 · function

```
void FNiagaraShaderMap::Release()
```

AST · строки 976–1000

```
979 Объявляет — FScopeLock ScopeLock(&GIdToNiagaraShaderMapCS);
981 Вызывает check(NumRefs > 0)
982 Если (--NumRefs == 0)
984   Если (bRegistered)
986     Вызывает DEC_DWORD_STAT(STAT_Shaders_NumShaderMaps)
988     Вызывает GIdToNiagaraShaderMap[GetShaderPlatform()].Remove(GetContent()->ShaderMapId)
989     Записывает в bRegistered значение false
992   Вызывает check(!bDeletedThroughDeferredCleanup)
993   Записывает в bDeletedThroughDeferredCleanup значение true
996 Если (bDeletedThroughDeferredCleanup)
998   Вызывает BeginCleanup(this)
```

<a id="sym-403019"></a>

## FNiagaraShaderMap::FNiagaraShaderMap

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 1002 · function

```
FNiagaraShaderMap::FNiagaraShaderMap()
```

AST · строки 1002–1012

```
1002 Инициализирует — : CompilingId(1), NumRefs(0), bDeletedThroughDeferredCleanup(false), bRegistered(false), bCompilationFinalized(true), bCompiledSuccessfully(true), bIsPersistent(true)
1011 Вызывает checkSlow(IsInGameThread() || IsAsyncLoading())
```

<a id="sym-403020"></a>

## FNiagaraShaderMap::FNiagaraShaderMap

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 1015 · function

```
FNiagaraShaderMap::FNiagaraShaderMap(EWorkerThread)
```

AST · строки 1015–1024

```
1016 Инициализирует — : CompilingId(1) , NumRefs(0) , bDeletedThroughDeferredCleanup(false) , bRegistered(false) , bCompilationFinalized(true) , bCompiledSuccessfully(true) , bIsPersistent(true)
1023 Пустое тело функции.
```

<a id="sym-403021"></a>

## FNiagaraShaderMap::~FNiagaraShaderMap

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 1027 · function

```
FNiagaraShaderMap::~FNiagaraShaderMap()
```

AST · строки 1027–1032

```
1029 Вызывает checkSlow(IsInGameThread() || IsAsyncLoading())
1030 Вызывает check(bDeletedThroughDeferredCleanup)
1031 Вызывает check(!bRegistered)
```

<a id="sym-403022"></a>

## FNiagaraShaderMap::Serialize

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 1035 · function

```
bool FNiagaraShaderMap::Serialize(FArchive & Ar,bool bInlineShaderResources,bool bLoadingCooked)
```

AST · строки 1035–1040

```
1037 Объявляет — FShaderSerializeContext Ctx(Ar);
1038 Записывает в Ctx.bLoadingCooked значение bLoadingCooked
1039 Возвращает Serialize(Ctx)
```

<a id="sym-403023"></a>

## FNiagaraShaderMap::Serialize

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 1042 · function

```
bool FNiagaraShaderMap::Serialize(FShaderSerializeContext & Ctx)
```

Возвращает результат Super::Serialize с аргументами Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1042–1048

```
1047 Возвращает Super::Serialize(Ctx)
```

<a id="sym-403024"></a>

## FNiagaraShaderMap::RemovePendingScript

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 1051 · function

```
bool FNiagaraShaderMap::RemovePendingScript(FNiagaraShaderScript * Script)
```

AST · строки 1051–1074

```
1053 Объявляет — bool bRemoved = false;
1055 Вызывает check(IsInGameThread())
1056 Цикл — for (TMap<FNiagaraShaderMapRef, TArray<FNiagaraShaderScript*> >::TIterator It(NiagaraShaderMapsBeingCompiled); It; ++It)
1058   Объявляет — TArray<FNiagaraShaderScript*>& Scripts = It.Value();
1059   Объявляет — int32 Result = Scripts.Remove(Script);
1060   Если (Result)
1062     Вызывает Script->RemoveOutstandingCompileId(It.Key()->CompilingId)
1065     Если (!FUObjectThreadContext::Get().IsRoutingPostLoad)
1067       Вызывает Script->NotifyCompilationFinished()
1069     Записывает в bRemoved значение true
1073 Возвращает bRemoved
```

<a id="sym-403025"></a>

## FNiagaraShaderMap::RemovePendingMap

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 1077 · function

```
void FNiagaraShaderMap::RemovePendingMap(FNiagaraShaderMap * Map)
```

AST · строки 1077–1097

```
1080 Вызывает check(IsInGameThread())
1081 Объявляет — TArray<FNiagaraShaderScript*>* Scripts = NiagaraShaderMapsBeingCompiled.Find(Map);
1082 Если (Scripts)
1084   Перебор — for (FNiagaraShaderScript* Script : *Scripts)
1086     Вызывает Script->RemoveOutstandingCompileId(Map->CompilingId)
1089     Если (!FUObjectThreadContext::Get().IsRoutingPostLoad)
1091       Вызывает Script->NotifyCompilationFinished()
1096 Вызывает NiagaraShaderMapsBeingCompiled.Remove(Map)
```

<a id="sym-403026"></a>

## FNiagaraShaderMap::GetShaderMapBeingCompiled

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 1099 · function

```
const FNiagaraShaderMap * FNiagaraShaderMap::GetShaderMapBeingCompiled(const FNiagaraShaderScript * Script)
```

AST · строки 1099–1118

```
1103 Вызывает check(IsInGameThread())
1104 Цикл — for (TMap<FNiagaraShaderMapRef, TArray<FNiagaraShaderScript*> >::TIterator It(NiagaraShaderMapsBeingCompiled); It; ++It)
1106   Объявляет — TArray<FNiagaraShaderScript*>& Scripts = It.Value();
1108   Цикл — for (int32 ScriptIndex = 0; ScriptIndex < Scripts.Num(); ScriptIndex++)
1110     Если (Scripts[ScriptIndex] == Script)
1112       Возвращает It.Key()
1117 Возвращает NULL
```

<a id="sym-403027"></a>

## FNiagaraShader::FNiagaraShader

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 1123 · function

```
FNiagaraShader::FNiagaraShader(const FNiagaraShaderType::CompiledShaderInitializerType & Initializer)
```

AST · строки 1123–1178

```
1124 Инициализирует — : FShader(Initializer)
1127 Записывает в bNeedsViewUniformBuffer значение Initializer.ParameterMap.ContainsParameterAllocation(TEXT("View"))
1130 Вызывает ExternalConstantBufferParam[0].Bind(Initializer.ParameterMap, TEXT("FNiagaraExternalParameters"))
1131 Вызывает ExternalConstantBufferParam[1].Bind(Initializer.ParameterMap, TEXT("PREV_FNiagaraExternalParameters"))
1135 Объявляет — const FNiagaraShaderType::FParameters* InitializerParameters = static_cast<const FNiagaraShaderType::FParameters*>(Initializer.Parameters);
1136 Объявляет — INiagaraShaderModule* ShaderModule = INiagaraShaderModule::Get();
1137 Объявляет — bool bShouldBindEverything = true;
1139 Если (GNiagaraShaderForceBindEverything == 0)
1141   Обновляет bShouldBindEverything операцией &= с ExternalConstantBufferParam[0].IsBound() == false
1142   Обновляет bShouldBindEverything операцией &= с ExternalConstantBufferParam[1].IsBound() == false
1146 Вызывает Bindings.BindForLegacyShaderParameters( this, Initializer.PermutationId, Initializer.ParameterMap, *InitializerParameters->ScriptParametersMetadata->ShaderParametersMetadata.Get(), bShouldBindEverything )
1155 Записывает в MiscUsageBitMask значение 0
1156 Вызывает DataInterfaceParameters.Empty(InitializerParameters->ScriptParametersMetadata->DataInterfaceParamInfo.Num())
1157 Перебор — for (const FNiagaraDataInterfaceGPUParamInfo& DataInterfaceParamInfo : InitializerParameters->ScriptParametersMetadata->DataInterfaceParamInfo)
1159   Объявляет — FNiagaraDataInterfaceParamRef& DataInterfaceParamRef = DataInterfaceParameters.AddDefaulted_GetRef();
1160   Записывает в DataInterfaceParamRef.ShaderParametersOffset значение DataInterfaceParamInfo.ShaderParametersOffset
1162   Объявляет — UNiagaraDataInterfaceBase* CDODataInterface = ShaderModule->RequestDefaultDataInterface(*DataInterfaceParamInfo.DIClassName);
1163   Если (CDODataInterface == nullptr)
1165     Переходит к следующей итерации — continue;
1168   Перебор — for (auto& GeneratedFunction : DataInterfaceParamInfo.GeneratedFunctions)
1170     Обновляет MiscUsageBitMask операцией |= с GeneratedFunction.MiscUsageBitMask
1173   Записывает в DataInterfaceParamRef.DIType значение TIndexedPtr<UNiagaraDataInterfaceBase>(CDODataInterface)
1174   Записывает в DataInterfaceParamRef.Parameters значение CDODataInterface->CreateShaderStorage(DataInterfaceParamInfo, Initializer.ParameterMap)
1175   Вызывает checkf(DataInterfaceParamRef.Parameters == nullptr || CDODataInterface->GetShaderStorageType() != nullptr, TEXT("DataInterface(%s) provides shader storage but did not implement GetShaderStorageType"), *GetNameSafe(CDODataInterface->GetClass()))
1176   Вызывает checkf(DataInterfaceParamRef.Parameters == nullptr || CDODataInterface->GetShaderStorageType()->Interface == ETypeLayoutInterface::NonVirtual, TEXT("DataInterface(%s) shader storage is either abstract or virtual which is not allowed"), *GetNameSafe(CDODataInterface->GetClass()))
```

<a id="sym-403028"></a>

## FNiagaraShader::BuildClassSchema

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 1181 · function

```
void FNiagaraShader::BuildClassSchema(FAppendToClassSchemaContext & Context)
```

AST · строки 1181–1214

```
1186 Объявляет — FShaderKeyGenerator KeyGen([&Context](const void* Data, uint64 Size) { Context.Update(Data, Size); });
1188 Объявляет — FPlatformTypeLayoutParameters DefaultLayoutParams;
1189 Вызывает DefaultLayoutParams.Append(KeyGen)
1191 Объявляет — const FSHAHash ContentLayoutHash = GetShaderTypeLayoutHash(StaticGetTypeLayoutDesc<FNiagaraShaderMapContent>(), DefaultLayoutParams);
1192 Вызывает Context.Update(&ContentLayoutHash, sizeof(ContentLayoutHash))
1194 Объявляет — const FSHAHash ShaderLayoutHash = GetShaderTypeLayoutHash(StaticGetTypeLayoutDesc<FNiagaraShader>(), DefaultLayoutParams);
1195 Вызывает Context.Update(&ShaderLayoutHash, sizeof(ShaderLayoutHash))
1197 Объявляет — const uint32 ShaderParamStructHash = TShaderParameterStructTypeInfo<FNiagaraShader::FParameters>::GetStructMetadata()->GetLayoutHash();
1198 Вызывает Context.Update(&ShaderParamStructHash, sizeof(ShaderParamStructHash))
1201 Если (AllowShaderCompiling())
1203   Объявляет — const FSHAHash InstanceShaderHash = GetShaderFileHash((TEXT("/Plugin/FX/Niagara/Private/NiagaraEmitterInstanceShader.usf")), EShaderPlatform::SP_PCD3D_SM5);
1204   Вызывает Context.Update(&InstanceShaderHash, sizeof(InstanceShaderHash))
1206   Объявляет — const FSHAHash NiagaraShaderVersionHash = GetShaderFileHash((TEXT("/Plugin/FX/Niagara/Private/NiagaraShaderVersion.ush")), EShaderPlatform::SP_PCD3D_SM5);
1207   Вызывает Context.Update(&NiagaraShaderVersionHash, sizeof(NiagaraShaderVersionHash))
1209   Объявляет — const FSHAHash ShaderVersionHash = GetShaderFileHash((TEXT("/Engine/Public/ShaderVersion.ush")), EShaderPlatform::SP_PCD3D_SM5);
1210   Вызывает Context.Update(&ShaderVersionHash, sizeof(ShaderVersionHash))
1213 Вызывает Context.Update(&GNiagaraSkipVectorVMBackendOptimizations, sizeof(GNiagaraSkipVectorVMBackendOptimizations))
```

<a id="sym-403029"></a>

## FNiagaraShader::BuildClassSchema::__anon035725630202

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 1186 · function

```
FNiagaraShader::BuildClassSchema::__anon035725630202(const void* Data, uint64 Size)
```

Лямбда AST · строки 1186–1186

```
1186 Захват лямбды — [&Context]
1186 Вызывает Context.Update(Data, Size)
```

<a id="sym-403030"></a>

## FNiagaraDataInterfaceGeneratedFunction::Serialize

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 1219 · function

```
bool FNiagaraDataInterfaceGeneratedFunction::Serialize(FArchive & Ar)
```

AST · строки 1219–1240

```
1221 Вызывает Ar.UsingCustomVersion(FNiagaraCustomVersion::GUID)
1222 Объявляет — const int32 NiagaraVer = Ar.CustomVer(FNiagaraCustomVersion::GUID);
1224 Операция — Ar << DefinitionName
1225 Операция — Ar << InstanceName
1226 Операция — Ar << Specifiers
1228 Если (NiagaraVer >= FNiagaraCustomVersion::AddVariadicParametersToGPUFunctionInfo)
1230   Операция — Ar << VariadicInputs
1231   Операция — Ar << VariadicOutputs
1234 Если (NiagaraVer >= FNiagaraCustomVersion::SerializeUsageBitMaskToGPUFunctionInfo)
1236   Операция — Ar << MiscUsageBitMask
1239 Возвращает true
```

<a id="sym-403031"></a>

## operator <<

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 1242 · function

```
bool operator <<(FArchive & Ar,FNiagaraDataInterfaceGeneratedFunction & DIFunction)
```

Возвращает результат DIFunction.Serialize с аргументами Ar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1242–1245

```
1244 Возвращает DIFunction.Serialize(Ar)
```

<a id="sym-403032"></a>

## FNiagaraDataInterfaceParamRef::WriteFrozenParameters

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 1247 · function

```
void FNiagaraDataInterfaceParamRef::WriteFrozenParameters(FMemoryImageWriter & Writer,const TMemoryImagePtr<FNiagaraDataInterfaceParametersCS> & InParameters) const
```

AST · строки 1247–1251

```
1249 Объявляет — const UNiagaraDataInterfaceBase* Base = DIType.Get(Writer.TryGetPrevPointerTable());
1250 Вызывает InParameters.WriteMemoryImageWithDerivedType(Writer, Base->GetShaderStorageType())
```

<a id="sym-403033"></a>

## FNiagaraDataInterfaceGPUParamInfo::IsExternalParameter

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 1253 · function

```
bool FNiagaraDataInterfaceGPUParamInfo::IsExternalParameter() const
```

AST · строки 1253–1256

```
1255 Возвращает DataInterfaceHLSLSymbol.StartsWith(TEXT("User_")) || DataInterfaceHLSLSymbol.StartsWith(TEXT("NPC_"))
```

<a id="sym-403034"></a>

## FNiagaraDataInterfaceGPUParamInfo::IsUserParameter

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 1258 · function

```
bool FNiagaraDataInterfaceGPUParamInfo::IsUserParameter() const
```

AST · строки 1258–1261

```
1260 Возвращает DataInterfaceHLSLSymbol.StartsWith(TEXT("User_"))
```

<a id="sym-403035"></a>

## FNiagaraDataInterfaceGPUParamInfo::Serialize

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShader.cpp, строка 1263 · function

```
bool FNiagaraDataInterfaceGPUParamInfo::Serialize(FArchive & Ar)
```

AST · строки 1263–1283

```
1265 Вызывает Ar.UsingCustomVersion(FNiagaraCustomVersion::GUID)
1266 Объявляет — const int32 NiagaraVer = Ar.CustomVer(FNiagaraCustomVersion::GUID);
1268 Операция — Ar << DataInterfaceHLSLSymbol
1269 Операция — Ar << DIClassName
1276 Объявляет — const bool SkipGeneratedFunctions = Ar.IsLoading() && (NiagaraVer < FNiagaraCustomVersion::AddGeneratedFunctionsToGPUParamInfo);
1277 Если (!SkipGeneratedFunctions)
1279   Операция — Ar << GeneratedFunctions
1282 Возвращает true
```

<a id="sym-403036"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderCompilationManager.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogNiagaraShaderCompiler,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-403037"></a>

## FNiagaraShaderCompilationManager::AddJobs

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderCompilationManager.cpp, строка 26 · function

```
void FNiagaraShaderCompilationManager::AddJobs(TArray<FShaderCommonCompileJobPtr> InNewJobs)
```

AST · строки 26–58

```
28 Вызывает check(IsInGameThread())
29 Вызывает JobQueue.Append(InNewJobs)
31 Перебор — for (FShaderCommonCompileJobPtr& Job : InNewJobs)
33   Объявляет — FNiagaraShaderMapCompileResults& ShaderMapInfo = NiagaraShaderMapJobs.FindOrAdd(Job->Id);
36   Операция — ShaderMapInfo.NumJobsQueued++
38   Объявляет — auto CurrentJob = Job->GetSingleShaderJob();
41   Если (IsMetalPlatform((EShaderPlatform)CurrentJob->Input.Target.Platform))
43     Вызывает CurrentJob->Input.Environment.CompilerFlags.Add(CFLAG_NoFastMath)
46   Вызывает UE_LOGF(LogNiagaraShaderCompiler, Verbose, "Adding niagara gpu shader compile job... %ls", *CurrentJob->Input.DebugGroupName)
48   Записывает в CurrentJob->Input.DumpDebugInfoRootPath значение GShaderCompilingManager->GetAbsoluteShaderDebugInfoDirectory() / CurrentJob->Input.ShaderPlatformName.ToString()
49   Вызывает FPaths::NormalizeDirectoryName(CurrentJob->Input.DumpDebugInfoRootPath)
50   Вызывает CurrentJob->Input.DebugExtension.Empty()
51   Вызывает CurrentJob->Input.DumpDebugInfoPath.Empty()
52   Если (GShaderCompilingManager->GetDumpShaderDebugInfo() == FShaderCompilingManager::EDumpShaderDebugInfo::Always)
54     Записывает в CurrentJob->Input.DumpDebugInfoPath значение GShaderCompilingManager->CreateShaderDebugInfoPath(CurrentJob->Input)
57 Вызывает GShaderCompilingManager->SubmitJobs(InNewJobs, FString(), FString())
```

<a id="sym-403038"></a>

## FNiagaraShaderCompilationManager::ProcessAsyncResults

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderCompilationManager.cpp, строка 60 · function

```
void FNiagaraShaderCompilationManager::ProcessAsyncResults()
```

AST · строки 60–107

```
62 Вызывает check(IsInGameThread())
65 Цикл — for (int32 JobIndex = JobQueue.Num() - 1; JobIndex >= 0; JobIndex--)
67   Объявляет — auto CurrentJob = JobQueue[JobIndex]->GetSingleShaderJob();
69   Если (CurrentJob->GetStatus() != EShaderCompileJobStatus::Released)
71     Переходит к следующей итерации — continue;
74   Записывает в CurrentJob->bSucceeded значение CurrentJob->Output.bSucceeded
75   Если (CurrentJob->Output.bSucceeded)
77     Вызывает UE_LOGF(LogNiagaraShaderCompiler, Verbose, "GPU shader compile succeeded. Id %d", CurrentJob->Id)
79   Иначе
81     Вызывает UE_LOGF(LogNiagaraShaderCompiler, Warning, "GPU shader compile failed! Id: %d Name: %ls", CurrentJob->Id, *CurrentJob->Input.DebugGroupName)
84   Объявляет — FNiagaraShaderMapCompileResults& ShaderMapResults = NiagaraShaderMapJobs.FindChecked(CurrentJob->Id);
85   Вызывает ShaderMapResults.FinishedJobs.Add(JobQueue[JobIndex])
86   Записывает в ShaderMapResults.bAllJobsSucceeded значение ShaderMapResults.bAllJobsSucceeded && CurrentJob->bSucceeded
87   Вызывает JobQueue.RemoveAt(JobIndex)
92 Цикл — for (TMap<int32, FNiagaraShaderMapCompileResults>::TIterator It(NiagaraShaderMapJobs); It; ++It)
94   Объявляет — const FNiagaraShaderMapCompileResults& Results = It.Value();
96   Если (Results.FinishedJobs.Num() == Results.NumJobsQueued)
98     Вызывает PendingFinalizeNiagaraShaderMaps.Add(It.Key(), FNiagaraShaderMapFinalizeResults(Results))
99     Вызывает It.RemoveCurrent()
103 Если (PendingFinalizeNiagaraShaderMaps.Num() > 0)
105   Вызывает ProcessCompiledNiagaraShaderMaps(PendingFinalizeNiagaraShaderMaps, 10)
```

<a id="sym-403039"></a>

## FNiagaraShaderCompilationManager::ProcessCompiledNiagaraShaderMaps

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderCompilationManager.cpp, строка 110 · function

```
void FNiagaraShaderCompilationManager::ProcessCompiledNiagaraShaderMaps(TMap<int32,FNiagaraShaderMapFinalizeResults> & CompiledShaderMaps,float TimeBudget)
```

AST с фрагментами · строки 110–307

```
112 Вызывает check(IsInGameThread())
115 Объявляет — TArray<FNiagaraShaderMapRef> LocalShaderMapReferences;
116 Объявляет — TMap<FNiagaraShaderScript*, FNiagaraShaderMap*> ScriptsToUpdate;
120 Цикл — for (TMap<int32, FNiagaraShaderMapFinalizeResults>::TIterator ProcessIt(CompiledShaderMaps); ProcessIt; ++ProcessIt)
122   Объявляет — FNiagaraShaderMapRef ShaderMap = NULL;
123   Объявляет — TArray<FNiagaraShaderScript*>* Scripts = NULL;
125   Цикл — for (TMap<FNiagaraShaderMapRef, TArray<FNiagaraShaderScript*> >::TIterator ShaderMapIt(FNiagaraShaderMap::GetInFlightShaderMaps()); ShaderMapIt; ++ShaderMapIt)
127     Если (ShaderMapIt.Key()->GetCompilingId() == ProcessIt.Key())
129       Записывает в ShaderMap значение ShaderMapIt.Key()
130       Записывает в Scripts значение &ShaderMapIt.Value()
131       Выходит из ближайшего цикла или switch — break;
135   Если (ShaderMap && Scripts)
137     Объявляет — TArray<FString> Errors;
138     Объявляет — FNiagaraShaderMapFinalizeResults& CompileResults = ProcessIt.Value();
139     Объявляет — TArray<FShaderCommonCompileJobPtr>& ResultArray = CompileResults.FinishedJobs;
142     Объявляет — TArray<FNiagaraShaderScript*> ScriptArray = *Scripts;
143     Объявляет — bool bSuccess = true;
145     Цикл — for (int32 JobIndex = 0; JobIndex < ResultArray.Num(); JobIndex++)
147       Объявляет — auto CurrentJob = ResultArray[JobIndex]->GetSingleShaderJob();
148       Записывает в bSuccess значение bSuccess && CurrentJob->bSucceeded
150       Если (bSuccess)
152         Вызывает check(CurrentJob->Output.ShaderCode.GetShaderCodeSize() > 0)
155       Если (GShowNiagaraShaderWarnings || !CurrentJob->bSucceeded)
157         Цикл — for (int32 ErrorIndex = 0; ErrorIndex < CurrentJob->Output.Errors.Num(); ErrorIndex++)
159           Вызывает Errors.AddUnique(CurrentJob->Output.Errors[ErrorIndex].GetErrorString().Replace(TEXT("Error"), TEXT("Err0r")))
162         Если (CurrentJob->Output.Errors.Num())
164           Вызывает UE_LOGF(LogNiagaraShaderCompiler, Display, "There were issues for job \"%ls\"", *CurrentJob->Input.DebugGroupName)
165           Перебор — for (const FShaderCompilerError& Error : CurrentJob->Output.Errors)
167             Вызывает UE_LOGF(LogNiagaraShaderCompiler, Warning, "%ls", *Error.GetErrorString())
171       Иначе
173         Вызывает UE_LOGF(LogNiagaraShaderCompiler, Verbose, "Shader compile job \"%ls\" completed.", *CurrentJob->Input.DebugGroupName)
177     Объявляет — bool bShaderMapComplete = true;
178     Если (bSuccess)
180       Записывает в bShaderMapComplete значение ShaderMap->ProcessCompilationResults(ScriptArray, ResultArray, CompileResults.FinalizeJobIndex, TimeBudget)
183     Если (bShaderMapComplete)
185       Вызывает ShaderMap->SetCompiledSuccessfully(bSuccess)
188       Вызывает LocalShaderMapReferences.Add(ShaderMap)
189       Вызывает FNiagaraShaderMap::GetInFlightShaderMaps().Remove(ShaderMap)
191       Перебор — for (FNiagaraShaderScript* Script : ScriptArray)
193         Объявляет — FNiagaraShaderMap* CompletedShaderMap = ShaderMap;
195         Вызывает Script->RemoveOutstandingCompileId(ShaderMap->GetCompilingId())
199         Если (Script->IsSame(CompletedShaderMap->GetShaderMapId()))
201           Если (Errors.Num() != 0)
203             Объявляет — FString SourceCode;
204             Вызывает Script->GetScriptHLSLSource(SourceCode)
205             Вызывает UE_LOGF(LogNiagaraShaderCompiler, Verbose, "Compile output as text:")
206             Вызывает UE_LOGF(LogNiagaraShaderCompiler, Verbose, "===================================================================================")
207             Объявляет — TArray<FString> OutputByLines;
208             Вызывает SourceCode.ParseIntoArrayLines(OutputByLines, false)
209             Цикл — for (int32 i = 0; i < OutputByLines.Num(); i++)
211               Вызывает UE_LOGF(LogNiagaraShaderCompiler, Verbose, "/*%04d*/\t\t%ls", i + 1, *OutputByLines[i])
213             Вызывает UE_LOGF(LogNiagaraShaderCompiler, Verbose, "===================================================================================")
216           Если (!bSuccess)
219             Вызывает Script->SetCompileErrors(Errors)
220             Вызывает ScriptsToUpdate.Add(Script, NULL)
222             Цикл — for (int32 ErrorIndex = 0; ErrorIndex < Errors.Num(); ErrorIndex++)
224               Объявляет — FString ErrorMessage = Errors[ErrorIndex];
226               Вызывает ErrorMessage.ReplaceInline(TEXT("error "), TEXT("err0r "), ESearchCase::CaseSensitive)
227               Вызывает UE_LOGF(LogNiagaraShaderCompiler, Warning, "	%ls", *ErrorMessage)
230           Иначе
232             Вызывает Script->SetCompileErrors(Errors)
237             Если (CompletedShaderMap->IsComplete(Script, true))
239               Вызывает ScriptsToUpdate.Add(Script, CompletedShaderMap)
242             Если (GShowNiagaraShaderWarnings && Errors.Num() > 0)
244               Вызывает UE_LOGF(LogNiagaraShaderCompiler, Warning, "Warnings while compiling Niagara Script %ls for platform %ls:", *Script->GetFriendlyName(), *LegacyShaderPlatformToShaderFormat(ShaderMap->GetShaderPlatform()).ToString())
247               Цикл — for (int32 ErrorIndex = 0; ErrorIndex < Errors.Num(); ErrorIndex++)
249                 Вызывает UE_LOGF(LogNiagaraShaderCompiler, Warning, "	%ls", *Errors[ErrorIndex])
255           Если (!FUObjectThreadContext::Get().IsRoutingPostLoad)
257             Вызывает Script->NotifyCompilationFinished()
260         Иначе
264           Если (CompletedShaderMap->IsComplete(Script, true) && !FUObjectThreadContext::Get().IsRoutingPostLoad)
266             Вызывает Script->NotifyCompilationFinished()
272       Вызывает ResultArray.Empty()
273       Вызывает ProcessIt.RemoveCurrent()
276     Если (TimeBudget < 0)
278       Выходит из ближайшего цикла или switch — break;
283 Если (ScriptsToUpdate.Num() > 0)
285   Цикл — for (TMap<FNiagaraShaderScript*, FNiagaraShaderMap*>::TConstIterator It(ScriptsToUpdate); It; ++It)
287     Объявляет — FNiagaraShaderScript* Script = It.Key();
288     Объявляет — FNiagaraShaderMap* ShaderMap = It.Value();
291     Вызывает Script->SetGameThreadShaderMap(It.Value())
293     Вызывает ENQUEUE_RENDER_COMMAND(FSetShaderMapOnScriptResources)( [Script, ShaderMap](FRHICommandListImmediate& RHICmdList) { Script->SetRenderingThreadShaderMap(ShaderMap); })
301     Если (!FUObjectThreadContext::Get().IsRoutingPostLoad)
303       Вызывает Script->NotifyCompilationFinished()
```

<a id="sym-403040"></a>

## FNiagaraShaderCompilationManager::ProcessCompiledNiagaraShaderMaps::__anon63fa9b5d0102

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderCompilationManager.cpp, строка 295 · function

```
FNiagaraShaderCompilationManager::ProcessCompiledNiagaraShaderMaps::__anon63fa9b5d0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 295–297

```
294 Захват лямбды — [Script, ShaderMap]
296 Вызывает Script->SetRenderingThreadShaderMap(ShaderMap)
```

<a id="sym-403041"></a>

## FNiagaraShaderCompilationManager::FinishCompilation

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderCompilationManager.cpp, строка 310 · function

```
void FNiagaraShaderCompilationManager::FinishCompilation(const TArray<int32> & ShaderMapIdsToFinishCompiling)
```

AST · строки 310–315

```
312 Вызывает check(!FPlatformProperties::RequiresCookedData())
313 Вызывает GShaderCompilingManager->FinishCompilation(NULL, ShaderMapIdsToFinishCompiling)
314 Вызывает ProcessAsyncResults()
```

<a id="sym-403042"></a>

## FNiagaraShaderProcessorTickable::GetTickableTickType

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderCompilationManager.cpp, строка 321 · function

```
ETickableTickType FNiagaraShaderProcessorTickable::GetTickableTickType() const
```

AST · строки 321–324

```
323 Возвращает ETickableTickType::Always
```

<a id="sym-403043"></a>

## FNiagaraShaderProcessorTickable::IsTickableInEditor

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderCompilationManager.cpp, строка 326 · function

```
bool FNiagaraShaderProcessorTickable::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 326–329

```
328 Возвращает true
```

<a id="sym-403044"></a>

## FNiagaraShaderProcessorTickable::Tick

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderCompilationManager.cpp, строка 331 · function

```
void FNiagaraShaderProcessorTickable::Tick(float DeltaSeconds)
```

Передаёт управление GNiagaraShaderCompilationManager.ProcessAsyncResults без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 331–334

```
333 Вызывает GNiagaraShaderCompilationManager.ProcessAsyncResults()
```

<a id="sym-403045"></a>

## FNiagaraShaderProcessorTickable::GetStatId

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderCompilationManager.cpp, строка 336 · function

```
TStatId FNiagaraShaderProcessorTickable::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FNiagaraShaderQueueTickable, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 336–339

```
338 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FNiagaraShaderQueueTickable, STATGROUP_Tickables)
```

<a id="sym-403046"></a>

## IMPLEMENT_MODULE

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderModule.cpp, строка 9 · prototype

```
IMPLEMENT_MODULE(INiagaraShaderModule,NiagaraShader)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-403047"></a>

## INiagaraShaderModule::Singleton

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderModule.cpp, строка 11 · prototype

```
INiagaraShaderModule * INiagaraShaderModule::Singleton(nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-403048"></a>

## INiagaraShaderModule::StartupModule

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderModule.cpp, строка 13 · function

```
void INiagaraShaderModule::StartupModule()
```

AST · строки 13–21

```
15 Записывает в Singleton значение this
18 Объявляет — FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("Niagara"))->GetBaseDir(), TEXT("Shaders"));
19 Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/FX/Niagara"), PluginShaderDir)
20 Вызывает AddShaderSourceSharedVirtualDirectory(TEXT("/Plugin/FX/Niagara/Shared/"))
```

<a id="sym-403049"></a>

## INiagaraShaderModule::SetOnProcessShaderCompilationQueue

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderModule.cpp, строка 23 · function

```
FDelegateHandle INiagaraShaderModule::SetOnProcessShaderCompilationQueue(FOnProcessQueue InOnProcessQueue)
```

AST · строки 23–28

```
25 Вызывает checkf(OnProcessQueue.IsBound() == false, TEXT("Shader processing queue delegate already set."))
26 Записывает в OnProcessQueue значение InOnProcessQueue
27 Возвращает OnProcessQueue.GetHandle()
```

<a id="sym-403050"></a>

## INiagaraShaderModule::ResetOnProcessShaderCompilationQueue

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderModule.cpp, строка 30 · function

```
void INiagaraShaderModule::ResetOnProcessShaderCompilationQueue(FDelegateHandle DelegateHandle)
```

AST · строки 30–34

```
32 Вызывает checkf(OnProcessQueue.GetHandle() == DelegateHandle, TEXT("Can only reset the process compilation queue delegate with the handle it was created with."))
33 Вызывает OnProcessQueue.Unbind()
```

<a id="sym-403051"></a>

## INiagaraShaderModule::ProcessShaderCompilationQueue

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderModule.cpp, строка 36 · function

```
void INiagaraShaderModule::ProcessShaderCompilationQueue()
```

AST · строки 36–40

```
38 Вызывает checkf(OnProcessQueue.IsBound(), TEXT("Can not process shader queue.  Delegate was never set."))
39 Возвращает OnProcessQueue.Execute()
```

<a id="sym-403052"></a>

## INiagaraShaderModule::SetOnRequestDefaultDataInterfaceHandler

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderModule.cpp, строка 42 · function

```
FDelegateHandle INiagaraShaderModule::SetOnRequestDefaultDataInterfaceHandler(FOnRequestDefaultDataInterface InHandler)
```

AST · строки 42–47

```
44 Вызывает checkf(OnRequestDefaultDataInterface.IsBound() == false, TEXT("Shader OnRequestDefaultDataInterface delegate already set."))
45 Записывает в OnRequestDefaultDataInterface значение InHandler
46 Возвращает OnRequestDefaultDataInterface.GetHandle()
```

<a id="sym-403053"></a>

## INiagaraShaderModule::ResetOnRequestDefaultDataInterfaceHandler

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderModule.cpp, строка 49 · function

```
void INiagaraShaderModule::ResetOnRequestDefaultDataInterfaceHandler()
```

Передаёт управление OnRequestDefaultDataInterface.Unbind без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает OnRequestDefaultDataInterface.Unbind()
```

<a id="sym-403054"></a>

## INiagaraShaderModule::RequestDefaultDataInterface

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderModule.cpp, строка 54 · function

```
UNiagaraDataInterfaceBase * INiagaraShaderModule::RequestDefaultDataInterface(const FString & DIClassName)
```

AST · строки 54–74

```
56 Если (!OnRequestDefaultDataInterface.IsBound())
58   Вызывает UE_LOGF(LogTemp, Log, "NiagaraShader requires data interface '%ls' and is serialized before Niagara module startup, attempting to load Niagara module.", *DIClassName)
60   Объявляет — EModuleLoadResult LoadResult;
61   Вызывает FModuleManager::Get().LoadModuleWithFailureReason(TEXT("Niagara"), LoadResult)
62   Если (LoadResult != EModuleLoadResult::Success)
64     Вызывает UE_LOGF(LogTemp, Warning, "Module manager failed to load Niagara module LoadResult(%d).", int(LoadResult))
67   Если ( !OnRequestDefaultDataInterface.IsBound() )
69     Вызывает UE_LOGF(LogTemp, Fatal, "Failed to start Niagara module for serialization of shader that requires data interface '%ls'.  This is a load order issue that can not be resolved, content dependencies will need fixing.", *DIClassName)
73 Возвращает OnRequestDefaultDataInterface.Execute(DIClassName)
```

<a id="sym-403055"></a>

## FNiagaraInitFreeIDBufferCS::DECLARE_GLOBAL_SHADER

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderParticleID.cpp, строка 20 · prototype

```
FNiagaraInitFreeIDBufferCS::DECLARE_GLOBAL_SHADER(FNiagaraInitFreeIDBufferCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-403056"></a>

## FNiagaraInitFreeIDBufferCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderParticleID.cpp, строка 21 · prototype

```
FNiagaraInitFreeIDBufferCS::SHADER_USE_PARAMETER_STRUCT(FNiagaraInitFreeIDBufferCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-403057"></a>

## FNiagaraInitFreeIDBufferCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderParticleID.cpp, строка 25 · function

```
void FNiagaraInitFreeIDBufferCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 25–29

```
27 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
28 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), ThreadGroupSize)
```

<a id="sym-403058"></a>

## NiagaraInitGPUFreeIDList

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderParticleID.cpp, строка 41 · function

```
void NiagaraInitGPUFreeIDList(FRHICommandList & RHICmdList,ERHIFeatureLevel::Type FeatureLevel,FRHIUnorderedAccessView * NewBufferUAV,uint32 NewBufferNumElements,FRHIShaderResourceView * ExistingBufferSRV,uint32 ExistingBufferNumElements)
```

AST · строки 41–60

```
44 Вызывает check(NewBufferNumElements % FNiagaraInitFreeIDBufferCS::ThreadGroupSize == 0)
47 Вызывает check(NewBufferNumElements >= ExistingBufferNumElements)
48 Объявляет — const uint32 NumNewElements = NewBufferNumElements - ExistingBufferNumElements;
50 Объявляет — TShaderMapRef<FNiagaraInitFreeIDBufferCS> ComputeShader(GetGlobalShaderMap(FeatureLevel));
51 Объявляет — const uint32 NumThreadGroups = FMath::DivideAndRoundUp(NewBufferNumElements, FNiagaraInitFreeIDBufferCS::ThreadGroupSize);
53 Объявляет — FNiagaraInitFreeIDBufferCS::FParameters Parameters;
54 Записывает в Parameters.RWNewBuffer значение NewBufferUAV
55 Записывает в Parameters.ExistingBuffer значение ExistingBufferSRV
56 Записывает в Parameters.NumNewElements значение NumNewElements
57 Записывает в Parameters.NumExistingElements значение ExistingBufferNumElements
59 Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, Parameters, FIntVector(NumThreadGroups, 1, 1))
```

<a id="sym-403059"></a>

## NiagaraComputeFreeIDsCS::DECLARE_GLOBAL_SHADER

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderParticleID.cpp, строка 66 · prototype

```
NiagaraComputeFreeIDsCS::DECLARE_GLOBAL_SHADER(NiagaraComputeFreeIDsCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-403060"></a>

## NiagaraComputeFreeIDsCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderParticleID.cpp, строка 67 · prototype

```
NiagaraComputeFreeIDsCS::SHADER_USE_PARAMETER_STRUCT(NiagaraComputeFreeIDsCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-403061"></a>

## NiagaraComputeFreeIDsCS::ShouldCompilePermutation

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderParticleID.cpp, строка 75 · function

```
bool NiagaraComputeFreeIDsCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 75–85

```
77 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
78 Если (PermutationVector.Get<FWaveIntrinsicsDim>() && !FDataDrivenShaderPlatformInfo::GetSupportsIntrinsicWaveOnce(Parameters.Platform))
81   Возвращает false
84 Возвращает true
```

<a id="sym-403062"></a>

## NiagaraComputeFreeIDsCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderParticleID.cpp, строка 87 · function

```
void NiagaraComputeFreeIDsCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 87–96

```
89 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
91 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
92 Объявляет — const bool bWithWaveIntrinsics = PermutationVector.Get<FWaveIntrinsicsDim>();
94 Вызывает OutEnvironment.SetDefine(TEXT("USE_WAVE_INTRINSICS"), bWithWaveIntrinsics ? 1 : 0)
95 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), bWithWaveIntrinsics ? ThreadGroupSize_WaveEnabled : ThreadGroupSize_WaveDisabled)
```

<a id="sym-403063"></a>

## NiagaraComputeGPUFreeIDs

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderParticleID.cpp, строка 108 · function

```
void NiagaraComputeGPUFreeIDs(FRHICommandList & RHICmdList,ERHIFeatureLevel::Type FeatureLevel,FRHIShaderResourceView * IDToIndexTableSRV,uint32 NumIDs,FRHIUnorderedAccessView * FreeIDUAV,FRHIUnorderedAccessView * FreeIDListSizesUAV,uint32 FreeIDListIndex)
```

AST · строки 108–129

```
110 Объявляет — const EShaderPlatform Platform = GShaderPlatformForFeatureLevel[FeatureLevel];
111 Объявляет — const bool bUseWaveOps = FDataDrivenShaderPlatformInfo::GetSupportsIntrinsicWaveOnce(Platform) && GNiagaraWaveIntrinsics != 0;
112 Объявляет — const uint32 ThreadGroupSize = bUseWaveOps ? NiagaraComputeFreeIDsCS::ThreadGroupSize_WaveEnabled : NiagaraComputeFreeIDsCS::ThreadGroupSize_WaveDisabled;
114 Вызывает check(NumIDs % ThreadGroupSize == 0)
116 Объявляет — NiagaraComputeFreeIDsCS::FPermutationDomain PermutationVector;
117 Вызывает PermutationVector.Set<NiagaraComputeFreeIDsCS::FWaveIntrinsicsDim>(bUseWaveOps)
119 Объявляет — TShaderMapRef<NiagaraComputeFreeIDsCS> ComputeShader(GetGlobalShaderMap(FeatureLevel), PermutationVector);
120 Объявляет — const uint32 NumThreadGroups = FMath::DivideAndRoundUp(NumIDs, ThreadGroupSize);
122 Объявляет — NiagaraComputeFreeIDsCS::FParameters Parameters;
123 Записывает в Parameters.IDToIndexTable значение IDToIndexTableSRV
124 Записывает в Parameters.RWFreeIDList значение FreeIDUAV
125 Записывает в Parameters.RWFreeIDListSizes значение FreeIDListSizesUAV
126 Записывает в Parameters.FreeIDListIndex значение FreeIDListIndex
128 Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, Parameters, FIntVector(NumThreadGroups, 1, 1))
```

<a id="sym-403064"></a>

## NiagaraFillIntBufferCS::DECLARE_GLOBAL_SHADER

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderParticleID.cpp, строка 135 · prototype

```
NiagaraFillIntBufferCS::DECLARE_GLOBAL_SHADER(NiagaraFillIntBufferCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-403065"></a>

## NiagaraFillIntBufferCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderParticleID.cpp, строка 136 · prototype

```
NiagaraFillIntBufferCS::SHADER_USE_PARAMETER_STRUCT(NiagaraFillIntBufferCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-403066"></a>

## NiagaraFillIntBufferCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderParticleID.cpp, строка 140 · function

```
void NiagaraFillIntBufferCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 140–144

```
142 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
143 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), ThreadGroupSize)
```

<a id="sym-403067"></a>

## NiagaraFillGPUIntBuffer

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShaderParticleID.cpp, строка 155 · function

```
void NiagaraFillGPUIntBuffer(FRHICommandList & RHICmdList,ERHIFeatureLevel::Type FeatureLevel,FRHIUnorderedAccessView * BufferUAV,uint32 NumElements,int32 FillValue)
```

AST · строки 155–166

```
157 Объявляет — TShaderMapRef<NiagaraFillIntBufferCS> ComputeShader(GetGlobalShaderMap(FeatureLevel));
158 Объявляет — const uint32 NumThreadGroups = FMath::DivideAndRoundUp(NumElements, NiagaraFillIntBufferCS::ThreadGroupSize);
160 Объявляет — NiagaraFillIntBufferCS::FParameters Parameters;
161 Записывает в Parameters.BufferUAV значение BufferUAV
162 Записывает в Parameters.NumElements значение NumElements
163 Записывает в Parameters.FillValue значение FillValue
165 Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, Parameters, FIntVector(NumThreadGroups, 1, 1))
```

<a id="sym-403068"></a>

## IMPLEMENT_TYPE_LAYOUT

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 33 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FNiagaraDataInterfaceParamRef)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-403069"></a>

## IMPLEMENT_TYPE_LAYOUT

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 34 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FNiagaraShaderMapContent)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-403070"></a>

## IMPLEMENT_TYPE_LAYOUT

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 35 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FNiagaraShaderMapId)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-403071"></a>

## FNiagaraShaderScript::FNiagaraShaderScript

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 57 · function

```
FNiagaraShaderScript::FNiagaraShaderScript()
```

AST · строки 57–69

```
58 Инициализирует — : BaseVMScript(nullptr) , GameThreadShaderMap(nullptr) , RenderingThreadShaderMap(nullptr) , ScriptParametersMetadata(MakeShared<FNiagaraShaderScriptParametersMetadata>()) , ScriptParametersMetadata_RT(ScriptParametersMetadata) , FeatureLevel(GMaxRHIFeatureLevel) , ShaderPlatform(SP_NumPlatforms) , bLoadedCookedShaderMapId(false) , bLoadedFromCookedMaterial(false) , bQueuedForRelease(false)
68 Пустое тело функции.
```

<a id="sym-403072"></a>

## FNiagaraShaderScript::~FNiagaraShaderScript

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 71 · function

```
FNiagaraShaderScript::~FNiagaraShaderScript()
```

AST · строки 71–79

```
73 Ветка препроцессора — #if WITH_EDITOR
74   Если (OutstandingCompileShaderMapIds.Num() > 0)
76     Вызывает CancelCompilation()
```

<a id="sym-403073"></a>

## FNiagaraShaderScript::SetupShaderCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 83 · function

```
void FNiagaraShaderScript::SetupShaderCompilationEnvironment(EShaderPlatform Platform,FShaderCompilerEnvironment & OutEnvironment) const
```

AST · строки 83–89

```
88 Вызывает OutEnvironment.SetDefine(TEXT("GPU_SIMULATION_SHADER"), TEXT("1"))
```

<a id="sym-403074"></a>

## FNiagaraShaderScript::ShouldCache

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 92 · function

```
bool FNiagaraShaderScript::ShouldCache(EShaderPlatform Platform,const FShaderType * ShaderType) const
```

AST · строки 92–103

```
94 Вызывает check(ShaderType->GetNiagaraShaderType() != nullptr)
95 Если (BaseVMScript)
97   Если (!BaseVMScript->ShouldCompile(Platform))
99     Возвращает false
102 Возвращает true
```

<a id="sym-403075"></a>

## FNiagaraShaderScript::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 105 · function

```
void FNiagaraShaderScript::ModifyCompilationEnvironment(EShaderPlatform Platform,struct FShaderCompilerEnvironment & OutEnvironment) const
```

AST · строки 105–111

```
107 Если ( BaseVMScript )
109   Вызывает BaseVMScript->ModifyCompilationEnvironment(Platform, OutEnvironment)
```

<a id="sym-403076"></a>

## FNiagaraShaderScript::GetUsesCompressedAttributes

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 113 · function

```
bool FNiagaraShaderScript::GetUsesCompressedAttributes() const
```

AST · строки 113–116

```
115 Возвращает AdditionalDefines.Contains(TEXT("CompressAttributes"))
```

<a id="sym-403077"></a>

## FNiagaraShaderScript::NotifyCompilationFinished

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 119 · function

```
void FNiagaraShaderScript::NotifyCompilationFinished()
```

AST · строки 119–124

```
121 Вызывает UpdateCachedData_PostCompile()
123 Вызывает OnCompilationCompleteDelegate.Broadcast()
```

<a id="sym-403078"></a>

## FNiagaraShaderScript::CancelCompilation

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 126 · function

```
void FNiagaraShaderScript::CancelCompilation()
```

AST · строки 126–138

```
128 Вызывает check(IsInGameThread())
129 Объявляет — bool bWasPending = FNiagaraShaderMap::RemovePendingScript(this);
130 Вызывает FNiagaraCompilationQueue::Get()->RemovePending(this)
133 Если (bWasPending)
135   Вызывает UE_LOGF(LogShaders, Log, "CancelCompilation %p.", this)
137 Вызывает OutstandingCompileShaderMapIds.Empty()
```

<a id="sym-403079"></a>

## FNiagaraShaderScript::RemoveOutstandingCompileId

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 140 · function

```
void FNiagaraShaderScript::RemoveOutstandingCompileId(const int32 OldOutstandingCompileShaderMapId)
```

AST · строки 140–147

```
142 Вызывает check(IsInGameThread())
143 Если (0 <= OutstandingCompileShaderMapIds.Remove(OldOutstandingCompileShaderMapId))
```

<a id="sym-403080"></a>

## FNiagaraShaderScript::Invalidate

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 150 · function

```
void FNiagaraShaderScript::Invalidate()
```

AST · строки 150–160

```
152 Ветка препроцессора — #if WITH_EDITOR
153   Вызывает CancelCompilation()
155 Вызывает ReleaseShaderMap()
156 Ветка препроцессора — #if WITH_EDITOR
157   Вызывает CompileErrors.Empty()
158   Вызывает HlslOutput.Empty()
```

<a id="sym-403081"></a>

## FNiagaraShaderScript::IsSame

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 162 · function

```
bool FNiagaraShaderScript::IsSame(const FNiagaraShaderMapId & InId) const
```

AST · строки 162–199

```
164 Если (InId.ReferencedCompileHashes.Num() != ReferencedCompileHashes.Num() || InId.AdditionalDefines.Num() != AdditionalDefines.Num() || InId.AdditionalVariables.Num() != AdditionalVariables.Num())
168   Возвращает false
171 Цикл — for (int32 i = 0; i < ReferencedCompileHashes.Num(); ++i)
173   Если (ReferencedCompileHashes[i] != InId.ReferencedCompileHashes[i])
175     Возвращает false
178 Цикл — for (int32 i = 0; i < AdditionalDefines.Num(); ++i)
180   Если (AdditionalDefines[i] != *InId.AdditionalDefines[i])
182     Возвращает false
185 Цикл — for (int32 i = 0; i < AdditionalVariables.Num(); ++i)
187   Если (AdditionalVariables[i] != *InId.AdditionalVariables[i])
189     Возвращает false
193 Возвращает InId.FeatureLevel == FeatureLevel &&/* InId.BaseScriptID == BaseScriptId &&*/ InId.bUsesRapidIterationParams == bUsesRapidIterationParams && InId.BaseCompileHash == BaseCompileHash && InId.CompilerVersionID == CompilerVersionId
```

<a id="sym-403082"></a>

## FNiagaraShaderScript::IsShaderMapComplete

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 201 · function

```
bool FNiagaraShaderScript::IsShaderMapComplete() const
```

AST · строки 201–228

```
203 Если (GameThreadShaderMap == nullptr)
205   Возвращает false
208 Ветка препроцессора — #if WITH_EDITOR
209   Если (FNiagaraShaderMap::GetShaderMapBeingCompiled(this) != nullptr)
211     Возвращает false
215 Если (!GameThreadShaderMap->IsValid())
217   Возвращает false
220 Цикл — for (int i=0; i < GetNumPermutations(); ++i)
222   Если (GameThreadShaderMap->GetShader<FNiagaraShader>(i).IsNull())
224     Возвращает false
227 Возвращает true
```

<a id="sym-403083"></a>

## FNiagaraShaderScript::GetDependentShaderTypes

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 231 · function

```
void FNiagaraShaderScript::GetDependentShaderTypes(EShaderPlatform Platform,TArray<FShaderType * > & OutShaderTypes) const
```

AST · строки 231–242

```
233 Цикл — for (TLinkedList<FShaderType*>::TIterator ShaderTypeIt(FShaderType::GetTypeList()); ShaderTypeIt; ShaderTypeIt.Next())
235   Объявляет — FNiagaraShaderType* ShaderType = ShaderTypeIt->GetNiagaraShaderType();
237   Если ( ShaderType && ShaderType->ShouldCache(Platform, this) && ShouldCache(Platform, ShaderType) )
239     Вызывает OutShaderTypes.Add(ShaderType)
```

<a id="sym-403084"></a>

## FNiagaraShaderScript::GetShaderMapId

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 246 · function

```
void FNiagaraShaderScript::GetShaderMapId(EShaderPlatform Platform,const ITargetPlatform * TargetPlatform,FNiagaraShaderMapId & OutId) const
```

AST · строки 246–295

```
248 Если (bLoadedCookedShaderMapId)
250   Записывает в OutId значение CookedShaderMapId
252 Иначе
254   Объявляет — INiagaraShaderModule* Module = INiagaraShaderModule::Get();
256   Записывает в OutId.FeatureLevel значение GetFeatureLevel()
257   Записывает в OutId.bUsesRapidIterationParams значение bUsesRapidIterationParams
258   Вызывает BaseCompileHash.ToSHAHash(OutId.BaseCompileHash)
259   Записывает в OutId.CompilerVersionID значение FNiagaraCustomVersion::GetLatestScriptCompileVersion()
261   Вызывает OutId.ReferencedCompileHashes.Reserve(ReferencedCompileHashes.Num())
262   Перебор — for (const FNiagaraCompileHash& Hash : ReferencedCompileHashes)
264     Вызывает Hash.ToSHAHash(OutId.ReferencedCompileHashes.AddDefaulted_GetRef())
267   Вызывает OutId.AdditionalDefines.Empty(AdditionalDefines.Num())
268   Перебор — for(const FString& Define : AdditionalDefines)
270     Вызывает OutId.AdditionalDefines.Emplace(Define)
273   Вызывает OutId.AdditionalVariables.Empty(AdditionalVariables.Num())
274   Перебор — for(const FString& Variable : AdditionalVariables)
276     Вызывает OutId.AdditionalVariables.Emplace(Variable)
279   Объявляет — TArray<FShaderType*> DependentShaderTypes;
280   Вызывает GetDependentShaderTypes(Platform, DependentShaderTypes)
281   Перебор — for (FShaderType* ShaderType : DependentShaderTypes)
283     Вызывает OutId.ShaderTypeDependencies.Emplace(ShaderType, Platform)
286   Если (TargetPlatform)
288     Вызывает OutId.LayoutParams.InitializeForPlatform(TargetPlatform->IniPlatformName(), TargetPlatform->HasEditorOnlyData())
290   Иначе
292     Вызывает OutId.LayoutParams.InitializeForCurrent()
```

<a id="sym-403085"></a>

## FNiagaraShaderScript::AddReferencedObjects

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 299 · function

```
void FNiagaraShaderScript::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 299–301

```
300 Пустое тело функции.
```

<a id="sym-403086"></a>

## FNiagaraShaderScript::ReleaseShaderMap

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 303 · function

```
void FNiagaraShaderScript::ReleaseShaderMap()
```

AST · строки 303–321

```
305 Если (GameThreadShaderMap)
307   Записывает в GameThreadShaderMap значение nullptr
309   Если (!bQueuedForRelease)
311     Объявляет — FNiagaraShaderScript* Script = this;
312     Вызывает ENQUEUE_RENDER_COMMAND(ReleaseShaderMap)( [Script](FRHICommandListImmediate& RHICmdList) { Script->SetRenderingThreadShaderMap(nullptr); })
319   Вызывает UpdateCachedData_All()
```

<a id="sym-403087"></a>

## FNiagaraShaderScript::ReleaseShaderMap::__anon380920e30102

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 314 · function

```
FNiagaraShaderScript::ReleaseShaderMap::__anon380920e30102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 314–316

```
313 Захват лямбды — [Script]
315 Вызывает Script->SetRenderingThreadShaderMap(nullptr)
```

<a id="sym-403088"></a>

## FNiagaraShaderScript::SerializeShaderMap

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 323 · function

```
void FNiagaraShaderScript::SerializeShaderMap(FArchive & Ar)
```

AST · строки 323–391

```
325 Объявляет — bool bCooked = Ar.IsCooking();
326 Операция — Ar << bCooked
327 Операция — Ar << NumPermutations
328 Операция — Ar << BaseCompileHash
330 Если (Ar.IsLoading())
332   Записывает в bLoadedFromCookedMaterial значение bCooked
335 Если (FPlatformProperties::RequiresCookedData() && !bCooked && Ar.IsLoading())
337   Вызывает UE_LOGF(LogShaders, Fatal, "This platform requires cooked packages, and shaders were not cooked into this Niagara script %ls.", *GetFriendlyName())
340 Если (bCooked)
342   Если (Ar.IsCooking())
344     Ветка препроцессора — #if WITH_EDITOR
345       Вызывает FinishCompilation()
347       Объявляет — bool bValid = GameThreadShaderMap != nullptr && GameThreadShaderMap->CompiledSuccessfully();
348       Операция — Ar << bValid
350       Если (bValid)
353         Если (BaseVMScript)
355           Вызывает GameThreadShaderMap->AssociateWithAsset(BaseVMScript->GetOutermost()->GetFName())
357         Объявляет — FShaderSerializeContext Ctx(Ar);
358         Вызывает GameThreadShaderMap->Serialize(Ctx)
367   Иначе
369     Объявляет — bool bValid = false;
370     Операция — Ar << bValid
372     Если (bValid)
374       Объявляет — FNiagaraShaderMapRef LoadedShaderMap = new FNiagaraShaderMap();
375       Объявляет — FShaderSerializeContext Ctx(Ar);
376       Записывает в Ctx.bLoadingCooked значение true
377       Объявляет — bool bLoaded = LoadedShaderMap->Serialize(Ctx);
381       Если (FApp::CanEverRender() && bLoaded)
383         Записывает в GameThreadShaderMap значение RenderingThreadShaderMap = LoadedShaderMap
384         Вызывает GameThreadShaderMap->GetResource()->SetOwnerName(GetOwnerFName())
386         Вызывает UpdateCachedData_PostCompile(true)
```

<a id="sym-403089"></a>

## FNiagaraShaderScript::GetOwnerFName

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 393 · function

```
FName FNiagaraShaderScript::GetOwnerFName() const
```

AST · строки 393–397

```
395 Объявляет — const UNiagaraScriptBase* Owner = GetBaseVMScript();
396 Возвращает Owner ? Owner->GetOutermost()->GetFName() : NAME_None
```

<a id="sym-403090"></a>

## FNiagaraShaderScript::SaveShaderStableKeys

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 400 · function

```
void FNiagaraShaderScript::SaveShaderStableKeys(EShaderPlatform TargetShaderPlatform,FStableShaderKeyAndValue & SaveKeyVal)
```

AST · строки 400–413

```
402 Если (GameThreadShaderMap && GameThreadShaderMap->IsValid())
404   Объявляет — FString FeatureLevelName;
405   Вызывает GetFeatureLevelName(FeatureLevel, FeatureLevelName)
406   Записывает в SaveKeyVal.FeatureLevel значение FName(*FeatureLevelName)
408   Объявляет — static FName FName_Num(TEXT("Num"));
409   Записывает в SaveKeyVal.QualityLevel значение FName_Num
411   Вызывает GameThreadShaderMap->SaveShaderStableKeys(TargetShaderPlatform, SaveKeyVal)
```

<a id="sym-403091"></a>

## FNiagaraShaderScript::SetScript

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 416 · function

```
void FNiagaraShaderScript::SetScript(UNiagaraScriptBase * InScript,ERHIFeatureLevel::Type InFeatureLevel,EShaderPlatform InShaderPlatform,const FGuid & InCompilerVersionID,const TArray<FString> & InAdditionalDefines,const TArray<FString> & InAdditionalVariables,const FNiagaraCompileHash & InBaseCompileHash,const TArray<FNiagaraCompileHash> & InReferencedCompileHashes,bool bInUsesRapidIterationParams,FString InFriendlyName)
```

AST с фрагментами · строки 416–433

```
420 Вызывает checkf(InBaseCompileHash.IsValid(), TEXT("Invalid base compile hash.  Script caching will fail."))
421 Записывает в BaseVMScript значение InScript
422 Записывает в CompilerVersionId значение InCompilerVersionID
423 Записывает в AdditionalDefines значение InAdditionalDefines
424 Записывает в AdditionalVariables значение InAdditionalVariables
425 Записывает в bUsesRapidIterationParams значение bInUsesRapidIterationParams
426 Записывает в BaseCompileHash значение InBaseCompileHash
427 Записывает в ReferencedCompileHashes значение InReferencedCompileHashes
428 Записывает в FriendlyName значение InFriendlyName
429 Вызывает SetFeatureLevel(InFeatureLevel)
430 Записывает в ShaderPlatform значение InShaderPlatform
432 Вызывает UpdateCachedData_All()
```

<a id="sym-403092"></a>

## FNiagaraShaderScript::MatchesScript

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 436 · function

```
bool FNiagaraShaderScript::MatchesScript(ERHIFeatureLevel::Type InFeatureLevel,EShaderPlatform InShaderPlatform,const FNiagaraVMExecutableDataId & ScriptId) const
```

AST · строки 436–445

```
438 Возвращает CompilerVersionId == ScriptId.CompilerVersionID && AdditionalDefines == ScriptId.AdditionalDefines && bUsesRapidIterationParams == ScriptId.bUsesRapidIterationParams && BaseCompileHash == ScriptId.BaseScriptCompileHash && ReferencedCompileHashes == ScriptId.ReferencedCompileHashes && FeatureLevel == InFeatureLevel && ShaderPlatform == InShaderPlatform
```

<a id="sym-403093"></a>

## FNiagaraShaderScript::SetRenderingThreadShaderMap

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 448 · function

```
void FNiagaraShaderScript::SetRenderingThreadShaderMap(FNiagaraShaderMap * InShaderMap)
```

AST · строки 448–452

```
450 Вызывает check(IsInRenderingThread())
451 Записывает в RenderingThreadShaderMap значение InShaderMap
```

<a id="sym-403094"></a>

## FNiagaraShaderScript::IsCompilationFinished

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 454 · function

```
bool FNiagaraShaderScript::IsCompilationFinished() const
```

AST · строки 454–467

```
456 Ветка препроцессора — #if WITH_EDITOR
457   Вызывает check(IsInGameThread())
458   Если (OutstandingCompileShaderMapIds.Num() == 0)
460     Возвращает true
462   Объявляет — bool bRet = GameThreadShaderMap && GameThreadShaderMap.IsValid() && GameThreadShaderMap->IsCompilationFinalized();
463   Возвращает bRet
464   Ветка препроцессора — #else
465     Возвращает true
```

<a id="sym-403095"></a>

## FNiagaraShaderScript::SetRenderThreadCachedData

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 469 · function

```
void FNiagaraShaderScript::SetRenderThreadCachedData(const FNiagaraShaderMapCachedData & CachedData)
```

Выполняет присваивание CachedData_RenderThread из CachedData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 469–472

```
471 Записывает в CachedData_RenderThread значение CachedData
```

<a id="sym-403096"></a>

## FNiagaraShaderScript::QueueForRelease

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 474 · function

```
bool FNiagaraShaderScript::QueueForRelease(FThreadSafeBool & Fence)
```

AST · строки 474–492

```
476 Вызывает check(!bQueuedForRelease)
478 Если (BaseVMScript)
480   Записывает в bQueuedForRelease значение true
481   Записывает в Fence значение false
482   Объявляет — FThreadSafeBool* Released = &Fence;
484   Вызывает ENQUEUE_RENDER_COMMAND(BeginDestroyCommand)( [Released](FRHICommandListImmediate& RHICmdList) { *Released = true; })
491 Возвращает bQueuedForRelease
```

<a id="sym-403097"></a>

## FNiagaraShaderScript::QueueForRelease::__anon380920e30202

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 486 · function

```
FNiagaraShaderScript::QueueForRelease::__anon380920e30202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 486–488

```
485 Захват лямбды — [Released]
487 Записывает в *Released значение true
```

<a id="sym-403098"></a>

## FNiagaraShaderScript::UpdateCachedData_All

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 494 · function

```
void FNiagaraShaderScript::UpdateCachedData_All()
```

AST · строки 494–498

```
496 Вызывает UpdateCachedData_PreCompile()
497 Вызывает UpdateCachedData_PostCompile()
```

<a id="sym-403099"></a>

## FNiagaraShaderScript::UpdateCachedData_PreCompile

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 500 · function

```
void FNiagaraShaderScript::UpdateCachedData_PreCompile()
```

AST · строки 500–511

```
502 Если (BaseVMScript)
504   Объявляет — TConstArrayView<FSimulationStageMetaData> SimulationStages = BaseVMScript->GetSimulationStageMetaData();
505   Записывает в NumPermutations значение SimulationStages.Num()
507 Иначе
509   Записывает в NumPermutations значение 0
```

<a id="sym-403100"></a>

## FNiagaraShaderScript::UpdateCachedData_PostCompile

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 513 · function

```
void FNiagaraShaderScript::UpdateCachedData_PostCompile(bool bCalledFromSerialize)
```

AST · строки 513–598

```
515 Вызывает check(IsInGameThread() || bCalledFromSerialize)
517 Объявляет — FNiagaraShaderMapCachedData CachedData;
518 Записывает в CachedData.NumPermutations значение GetNumPermutations()
519 Записывает в CachedData.bIsComplete значение 1
520 Записывает в CachedData.bExternalConstantBufferUsed значение 0
521 Записывает в CachedData.bViewUniformBufferUsed значение 0
523 Если (GameThreadShaderMap != nullptr && GameThreadShaderMap->IsValid())
525   Объявляет — FPSOPrecacheDataArray PSOInitializers;
526   Вызывает PSOInitializers.Reserve(CachedData.NumPermutations)
528   Объявляет — static const int32 PSOCollectorIndex = FGlobalPSOCollectorManager::GetIndex(TEXT("NiagaraComputePSOCollector"));
530   Цикл — for (int32 iPermutation = 0; iPermutation < CachedData.NumPermutations; ++iPermutation)
532     Объявляет — TNiagaraShaderRef<FShader> Shader = GameThreadShaderMap->GetShader(&FNiagaraShader::GetStaticType(), iPermutation);
533     Если (!Shader.IsValid())
535       Записывает в CachedData.bIsComplete значение 0
536       Выходит из ближайшего цикла или switch — break;
538     Объявляет — FNiagaraShader* NiagaraShader = static_cast<FNiagaraShader*>(Shader.GetShader());
540     Цикл — for (int i = 0; i < 2; ++i)
542       Объявляет — const uint32 BitToSet = 1 << i;
543       Обновляет CachedData.bExternalConstantBufferUsed операцией |= с NiagaraShader->ExternalConstantBufferParam[i].IsBound() ? BitToSet : 0
545     Обновляет CachedData.bViewUniformBufferUsed операцией |= с NiagaraShader->bNeedsViewUniformBuffer
549     Если (GMaxRHIShaderPlatform == GameThreadShaderMap->GetShaderPlatform())
551       Если (IsPSOShaderPreloadingEnabled())
553         Объявляет — FGraphEventArray PreloadEvent;
554         Вызывает GameThreadShaderMap->GetResource()->PreloadShader(Shader->GetResourceIndex(), PreloadEvent)
556       Иначе
556         Если (IsResourcePSOPrecachingEnabled() || IsComponentPSOPrecachingEnabled())
558           Вызывает check(NiagaraShader->GetFrequency() == SF_Compute)
559           Объявляет — FRHIShader* RHIShader = GameThreadShaderMap->GetResource()->GetShader(Shader->GetResourceIndex());
560           Объявляет — FRHIComputeShader* RHIComputeShader = static_cast<FRHIComputeShader*>(RHIShader);
562           Объявляет — FPSOPrecacheData PSOPrecacheData;
563           Записывает в PSOPrecacheData.Type значение FPSOPrecacheData::EType::Compute
564           Записывает в PSOPrecacheData.ComputeInitializer значение FComputePipelineStateInitializer(RHIComputeShader)
565           Записывает в PSOPrecacheData.InMemoryMode значение EPSOPrecacheInMemoryMode::Uncached
566           Записывает в PSOPrecacheData.Priority значение EPSOPrecachePriority::High
567           Ветка препроцессора — #if PSO_PRECACHING_VALIDATE
568             Записывает в PSOPrecacheData.PSOCollectorIndex значение PSOCollectorIndex
569             Записывает в PSOPrecacheData.VertexFactoryType значение nullptr
571           Вызывает PSOInitializers.Add(MoveTemp(PSOPrecacheData))
576   Если (!PSOInitializers.IsEmpty())
578     Вызывает RequestPrecachePSOs(EPSOPrecacheType::Global, PSOInitializers)
581 Иначе
583   Записывает в CachedData.bIsComplete значение 0
586 Если (bCalledFromSerialize)
588   Записывает в CachedData_RenderThread значение MoveTemp(CachedData)
590 Иначе
590   Если (!bQueuedForRelease)
592     Вызывает ENQUEUE_RENDER_COMMAND(UpdateCachedData)( [Script_RT = this, CachedData_RT = CachedData](FRHICommandListImmediate& RHICmdList) { Script_RT->SetRenderThreadCachedData(CachedData_RT); })
```

<a id="sym-403101"></a>

## FNiagaraShaderScript::UpdateCachedData_PostCompile::__anon380920e30302

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 594 · function

```
FNiagaraShaderScript::UpdateCachedData_PostCompile::__anon380920e30302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 594–596

```
593 Захват лямбды — [Script_RT = this, CachedData_RT = CachedData]
595 Вызывает Script_RT->SetRenderThreadCachedData(CachedData_RT)
```

<a id="sym-403102"></a>

## FNiagaraShaderScript::CacheShaders

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 605 · function

```
bool FNiagaraShaderScript::CacheShaders(bool bApplyCompletedShaderMapForRendering,bool bForceRecompile,bool bSynchronous,const ITargetPlatform * TargetPlatform)
```

AST · строки 605–610

```
607 Объявляет — FNiagaraShaderMapId NoStaticParametersId;
608 Вызывает GetShaderMapId(ShaderPlatform, TargetPlatform, NoStaticParametersId)
609 Возвращает CacheShaders(NoStaticParametersId, bApplyCompletedShaderMapForRendering, bForceRecompile, bSynchronous)
```

<a id="sym-403103"></a>

## FNiagaraShaderScript::CacheShaders

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 615 · function

```
bool FNiagaraShaderScript::CacheShaders(const FNiagaraShaderMapId & ShaderMapId,bool bApplyCompletedShaderMapForRendering,bool bForceRecompile,bool bSynchronous)
```

AST · строки 615–703

```
617 Объявляет — bool bSucceeded = false;
619 Вызывает check(IsInGameThread())
622 Записывает в GameThreadShaderMap значение nullptr
624 Объявляет — extern FCriticalSection GIdToNiagaraShaderMapCS;
625 Объявляет — FScopeLock ScopeLock(&GIdToNiagaraShaderMapCS);
627 Записывает в GameThreadShaderMap значение FNiagaraShaderMap::FindId(ShaderMapId, ShaderPlatform)
631 Если (!bForceRecompile && !GameThreadShaderMap && !FPlatformProperties::RequiresCookedData())
633   Вызывает FNiagaraShaderMap::LoadFromDerivedDataCache(this, ShaderMapId, ShaderPlatform, GameThreadShaderMap)
634   Если (GameThreadShaderMap && GameThreadShaderMap->IsValid())
636     Вызывает UE_LOGF(LogShaders, Verbose, "Loaded shader for Niagara script %ls from DDC", *GetFriendlyName())
638   Иначе
640     Вызывает UE_LOGF(LogShaders, Display, "Loading shader for Niagara script %ls from DDC failed. Shader needs recompile.", *GetFriendlyName())
645 Объявляет — bool bAssumeShaderMapIsComplete = false;
646 Ветка препроцессора — #if UE_BUILD_SHIPPING || UE_BUILD_TEST
647   Записывает в bAssumeShaderMapIsComplete значение FPlatformProperties::RequiresCookedData()
650 Вызывает UpdateCachedData_PreCompile()
652 Если (GameThreadShaderMap && GameThreadShaderMap->TryToAddToExistingCompilationTask(this))
655   Вызывает OutstandingCompileShaderMapIds.AddUnique(GameThreadShaderMap->GetCompilingId())
656   Вызывает UE_LOGF(LogShaders, Log, "CacheShaders AddUniqueExisting %p %d", this, GameThreadShaderMap->GetCompilingId())
659   Записывает в GameThreadShaderMap значение nullptr
660   Записывает в bSucceeded значение true
662 Иначе
662   Если (bForceRecompile || !GameThreadShaderMap || !(bAssumeShaderMapIsComplete || GameThreadShaderMap->IsComplete(this, false)))
664     Если (FPlatformProperties::RequiresCookedData())
666       Вызывает UE_LOGF(LogShaders, Log, "Can't compile %ls with cooked content!", *GetFriendlyName())
668       Записывает в GameThreadShaderMap значение nullptr
670     Иначе
672       Вызывает UE_LOGF(LogShaders, Log, "%ls cached shader map for script %ls, compiling.", GameThreadShaderMap? TEXT("Incomplete") : TEXT("Missing"), *GetFriendlyName())
676       Записывает в bSucceeded значение BeginCompileShaderMap(ShaderMapId, GameThreadShaderMap, bApplyCompletedShaderMapForRendering, bSynchronous)
678       Если (!bSucceeded)
680         Записывает в GameThreadShaderMap значение nullptr
684   Иначе
686     Записывает в bSucceeded значение true
689 Вызывает UpdateCachedData_PostCompile()
691 Если (!bQueuedForRelease)
693   Объявляет — FNiagaraShaderScript* Script = this;
694   Объявляет — FNiagaraShaderMap* LoadedShaderMap = GameThreadShaderMap;
695   Вызывает ENQUEUE_RENDER_COMMAND(FSetShaderMapOnScriptResources)( [Script, LoadedShaderMap](FRHICommandListImmediate& RHICmdList) { Script->SetRenderingThreadShaderMap(LoadedShaderMap); })
702 Возвращает bSucceeded
```

<a id="sym-403104"></a>

## FNiagaraShaderScript::CacheShaders::__anon380920e30402

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 697 · function

```
FNiagaraShaderScript::CacheShaders::__anon380920e30402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 697–699

```
696 Захват лямбды — [Script, LoadedShaderMap]
698 Вызывает Script->SetRenderingThreadShaderMap(LoadedShaderMap)
```

<a id="sym-403105"></a>

## FNiagaraShaderScript::FinishCompilation

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 705 · function

```
void FNiagaraShaderScript::FinishCompilation()
```

AST · строки 705–728

```
707 Объявляет — TArray<int32> ShaderMapIdsToFinish;
708 Вызывает GetShaderMapIDsWithUnfinishedCompilation(ShaderMapIdsToFinish)
710 Если (ShaderMapIdsToFinish.Num() > 0)
712   Цикл — for (int32 i = 0; i < ShaderMapIdsToFinish.Num(); i++)
714     Вызывает UE_LOGF(LogShaders, Log, "FinishCompilation()[%d] %ls id %d!", i, *GetFriendlyName(), ShaderMapIdsToFinish[i])
718   Вызывает GNiagaraShaderCompilationManager.FinishCompilation(ShaderMapIdsToFinish)
721   Объявляет — TArray<int32> ShaderMapIdsToFinish2;
722   Вызывает GetShaderMapIDsWithUnfinishedCompilation(ShaderMapIdsToFinish2)
723   Если (ShaderMapIdsToFinish2.Num() != 0)
725     Вызывает UE_LOGF(LogShaders, Warning, "Skipped multiple Niagara shader maps for compilation! May be indicative of no support for a given platform. Count: %d", ShaderMapIdsToFinish2.Num())
```

<a id="sym-403106"></a>

## FNiagaraShaderScript::BuildScriptParametersMetadata

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 732 · function

```
void FNiagaraShaderScript::BuildScriptParametersMetadata(const FNiagaraShaderScriptParametersMetadata & InScriptParametersMetadata)
```

AST · строки 732–764

```
734 Записывает в ScriptParametersMetadata значение MakeShared<FNiagaraShaderScriptParametersMetadata>()
735 Записывает в ScriptParametersMetadata->DataInterfaceParamInfo значение InScriptParametersMetadata.DataInterfaceParamInfo
737 Объявляет — FShaderParametersMetadataBuilder ShaderMetadataBuilder(TShaderParameterStructTypeInfo<FNiagaraShader::FParameters>::GetStructMetadata());
740 Объявляет — INiagaraShaderModule* ShaderModule = INiagaraShaderModule::Get();
741 Перебор — for (FNiagaraDataInterfaceGPUParamInfo& DataInterfaceParamInfo : ScriptParametersMetadata->DataInterfaceParamInfo)
743   Объявляет — UNiagaraDataInterfaceBase* CDODataInterface = ShaderModule->RequestDefaultDataInterface(*DataInterfaceParamInfo.DIClassName);
744   Если (CDODataInterface == nullptr)
746     Вызывает Invalidate()
747     Переходит к следующей итерации — continue;
750   Объявляет — const uint32 NextMemberOffset = ShaderMetadataBuilder.GetNextMemberOffset();
751   Объявляет — FNiagaraShaderParametersBuilder ShaderParametersBuilder(DataInterfaceParamInfo, ScriptParametersMetadata->LooseMetadataNames, ScriptParametersMetadata->StructIncludeInfos, ShaderMetadataBuilder);
752   Вызывает CDODataInterface->BuildShaderParameters(ShaderParametersBuilder)
753   Записывает в DataInterfaceParamInfo.ShaderParametersOffset значение NextMemberOffset
756 Записывает в ScriptParametersMetadata->ShaderParametersMetadata значение MakeShareable<FShaderParametersMetadata>(ShaderMetadataBuilder.Build(FShaderParametersMetadata::EUseCase::ShaderParameterStruct, TEXT("FNiagaraShaderScript")))
758 Вызывает ENQUEUE_RENDER_COMMAND(SetScriptParametersMetadata)( [this, NewMetaData=ScriptParametersMetadata](FRHICommandListImmediate& RHICmdList) { ScriptParametersMetadata_RT=NewMetaData; } )
```

<a id="sym-403107"></a>

## FNiagaraShaderScript::BuildScriptParametersMetadata::__anon380920e30502

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 760 · function

```
FNiagaraShaderScript::BuildScriptParametersMetadata::__anon380920e30502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 760–762

```
759 Захват лямбды — [this, NewMetaData=ScriptParametersMetadata]
761 Записывает в ScriptParametersMetadata_RT значение NewMetaData
```

<a id="sym-403108"></a>

## FNiagaraShaderScript::GetShader

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 766 · function

```
FNiagaraShaderRef FNiagaraShaderScript::GetShader(int32 PermutationId) const
```

AST · строки 766–774

```
768 Вызывает check(!GIsThreadedRendering || !IsInGameThread())
769 Если (!GIsEditor || RenderingThreadShaderMap /*&& RenderingThreadShaderMap->IsComplete(this, true)*/)
771   Возвращает RenderingThreadShaderMap->GetShader<FNiagaraShader>(PermutationId)
773 Возвращает FNiagaraShaderRef()
```

<a id="sym-403109"></a>

## FNiagaraShaderScript::GetShaderGameThread

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 776 · function

```
FNiagaraShaderRef FNiagaraShaderScript::GetShaderGameThread(int32 PermutationId) const
```

AST · строки 776–784

```
778 Если (GameThreadShaderMap && GameThreadShaderMap->IsValid())
780   Возвращает GameThreadShaderMap->GetShader<FNiagaraShader>(PermutationId)
783 Возвращает FNiagaraShaderRef()
```

<a id="sym-403110"></a>

## FNiagaraShaderScript::GetShaderMapIDsWithUnfinishedCompilation

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 787 · function

```
void FNiagaraShaderScript::GetShaderMapIDsWithUnfinishedCompilation(TArray<int32> & ShaderMapIds)
```

AST · строки 787–798

```
790 Если (GameThreadShaderMap && GameThreadShaderMap.IsValid() && !GameThreadShaderMap->IsCompilationFinalized())
792   Вызывает ShaderMapIds.Add(GameThreadShaderMap->GetCompilingId())
794 Иначе
794   Если (OutstandingCompileShaderMapIds.Num() != 0)
796     Вызывает ShaderMapIds.Append(OutstandingCompileShaderMapIds)
```

<a id="sym-403111"></a>

## FNiagaraShaderScript::BeginCompileShaderMap

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 808 · function

```
bool FNiagaraShaderScript::BeginCompileShaderMap(const FNiagaraShaderMapId & ShaderMapId,FNiagaraShaderMapRef & OutShaderMap,bool bApplyCompletedShaderMapForRendering,bool bSynchronous)
```

AST с фрагментами · строки 808–843

```
814 Вызывает check(IsInGameThread())
815 Объявляет — bool bSuccess = false;
817 Фрагмент с неоднозначным синтаксисом — STAT(double NiagaraCompileTime = 0)
817 Операция — ;
820 Вызывает SCOPE_SECONDS_COUNTER(NiagaraCompileTime)
823 Объявляет — FNiagaraShaderMapRef NewShaderMap = new FNiagaraShaderMap();
824 Вызывает OutstandingCompileShaderMapIds.AddUnique(NewShaderMap->GetCompilingId())
825 Вызывает UE_LOGF(LogShaders, Log, "BeginCompileShaderMap AddUnique %p %d", this, NewShaderMap->GetCompilingId())
827 Вызывает FNiagaraCompilationQueue::Get()->Queue(this, NewShaderMap, ShaderMapId, ShaderPlatform, bApplyCompletedShaderMapForRendering)
828 Если (bSynchronous)
830   Объявляет — INiagaraShaderModule NiagaraShaderModule = FModuleManager::GetModuleChecked<INiagaraShaderModule>(TEXT("NiagaraShader"));
831   Вызывает NiagaraShaderModule.ProcessShaderCompilationQueue()
832   Записывает в OutShaderMap значение NewShaderMap
834 Иначе
837   Записывает в OutShaderMap значение nullptr
840 Вызывает INC_FLOAT_STAT_BY(STAT_ShaderCompiling_NiagaraShaders, (float)NiagaraCompileTime)
842 Возвращает true
```

<a id="sym-403112"></a>

## FNiagaraCVarUtilities::GetCompileEventSeverityForFailIfNotSet

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 845 · function

```
FNiagaraCompileEventSeverity FNiagaraCVarUtilities::GetCompileEventSeverityForFailIfNotSet()
```

AST · строки 845–857

```
847 Выбор ветви — switch (GNiagaraTranslatorFailIfNotSetSeverity)
848   Ветка 3
849     Возвращает FNiagaraCompileEventSeverity::Error
850   Ветка 2
851     Возвращает FNiagaraCompileEventSeverity::Warning
852   Ветка 1
853     Возвращает FNiagaraCompileEventSeverity::Log
854   Ветка default
855     Возвращает FNiagaraCompileEventSeverity::Log
856 Операция — ;
```

<a id="sym-403113"></a>

## FNiagaraCVarUtilities::GetShouldEmitMessagesForFailIfNotSet

Plugins/FX/Niagara/Source/NiagaraShader/Private/NiagaraShared.cpp, строка 859 · function

```
bool FNiagaraCVarUtilities::GetShouldEmitMessagesForFailIfNotSet()
```

Результат определяет оператор != для левого операнда GNiagaraTranslatorFailIfNotSetSeverity и правого операнда 0.

AST · строки 859–862

```
861 Возвращает GNiagaraTranslatorFailIfNotSetSeverity != 0
```

<a id="sym-403114"></a>

## FNiagaraAsyncGpuTraceProvider::FNiagaraAsyncGpuTraceProvider

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraAsyncGpuTraceProvider.h, строка 40 · function

```
FNiagaraAsyncGpuTraceProvider::FNiagaraAsyncGpuTraceProvider(EShaderPlatform InShaderPlatform,FNiagaraGpuComputeDispatchInterface * InDispatcher)
```

AST · строки 40–44

```
41 Инициализирует — : ShaderPlatform(InShaderPlatform) , Dispatcher(InDispatcher)
43 Пустое тело функции.
```

<a id="sym-403115"></a>

## FNiagaraAsyncGpuTraceProvider::FNiagaraAsyncGpuTraceProvider

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraAsyncGpuTraceProvider.h, строка 46 · prototype

```
FNiagaraAsyncGpuTraceProvider::FNiagaraAsyncGpuTraceProvider()
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-403116"></a>

## FNiagaraAsyncGpuTraceProvider::~FNiagaraAsyncGpuTraceProvider

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraAsyncGpuTraceProvider.h, строка 47 · prototype

```
FNiagaraAsyncGpuTraceProvider::~FNiagaraAsyncGpuTraceProvider()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-403117"></a>

## FNiagaraAsyncGpuTraceProvider::ResolveSupportedType

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraAsyncGpuTraceProvider.h, строка 61 · prototype

```
EProviderType FNiagaraAsyncGpuTraceProvider::ResolveSupportedType(EProviderType InType,const FProviderPriorityArray & Priorities)
```

[Разбор связанной реализации](symbols-0403.md#sym-402808)

<a id="sym-403118"></a>

## FNiagaraAsyncGpuTraceProvider::RequiresGlobalDistanceField

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraAsyncGpuTraceProvider.h, строка 62 · prototype

```
bool FNiagaraAsyncGpuTraceProvider::RequiresGlobalDistanceField(EProviderType InType,const FProviderPriorityArray & Priorities)
```

[Разбор связанной реализации](symbols-0403.md#sym-402810)

<a id="sym-403119"></a>

## FNiagaraAsyncGpuTraceProvider::RequiresRayTracingScene

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraAsyncGpuTraceProvider.h, строка 63 · prototype

```
bool FNiagaraAsyncGpuTraceProvider::RequiresRayTracingScene(EProviderType InType,const FProviderPriorityArray & Priorities)
```

[Разбор связанной реализации](symbols-0403.md#sym-402811)

<a id="sym-403120"></a>

## FNiagaraAsyncGpuTraceProvider::BuildCollisionGroupHashMap

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraAsyncGpuTraceProvider.h, строка 75 · prototype

```
void FNiagaraAsyncGpuTraceProvider::BuildCollisionGroupHashMap(FRHICommandList & RHICmdList,ERHIFeatureLevel::Type FeatureLevel,FSceneInterface * Scene,const TMap<FPrimitiveComponentId,uint32> & CollisionGroupMap,FCollisionGroupHashMap & Result)
```

[Разбор связанной реализации](symbols-0403.md#sym-402814)

<a id="sym-403121"></a>

## FNiagaraAsyncGpuTraceProvider::CreateSupportedProviders

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraAsyncGpuTraceProvider.h, строка 77 · prototype

```
TArray<TUniquePtr<FNiagaraAsyncGpuTraceProvider>> FNiagaraAsyncGpuTraceProvider::CreateSupportedProviders(EShaderPlatform ShaderPlatform,FNiagaraGpuComputeDispatchInterface * Dispatcher,const FProviderPriorityArray & Priorities)
```

[Разбор связанной реализации](symbols-0403.md#sym-402812)

<a id="sym-403122"></a>

## FNiagaraAsyncGpuTraceProvider::ClearResults

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraAsyncGpuTraceProvider.h, строка 78 · prototype

```
void FNiagaraAsyncGpuTraceProvider::ClearResults(FRHICommandList & RHICmdList,EShaderPlatform ShaderPlatform,const FDispatchRequest & Request)
```

[Разбор связанной реализации](symbols-0403.md#sym-402813)

<a id="sym-403123"></a>

## FNiagaraAsyncGpuTraceProvider::IsAvailable

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraAsyncGpuTraceProvider.h, строка 80 · prototype

```
bool FNiagaraAsyncGpuTraceProvider::IsAvailable() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-403124"></a>

## FNiagaraAsyncGpuTraceProvider::GetType

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraAsyncGpuTraceProvider.h, строка 81 · prototype

```
EProviderType FNiagaraAsyncGpuTraceProvider::GetType() const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-403125"></a>

## FNiagaraAsyncGpuTraceProvider::PostRenderOpaque

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraAsyncGpuTraceProvider.h, строка 83 · prototype

```
void FNiagaraAsyncGpuTraceProvider::PostRenderOpaque(FRHICommandList & RHICmdList,TConstStridedView<FSceneView> Views,TUniformBufferRef<FSceneUniformParameters> SceneUniformBufferRHI,FCollisionGroupHashMap * CollisionGroupHash)
```

[Разбор связанной реализации](symbols-0403.md#sym-402815)

<a id="sym-403126"></a>

## FNiagaraAsyncGpuTraceProvider::IssueTraces

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraAsyncGpuTraceProvider.h, строка 85 · function

```
void FNiagaraAsyncGpuTraceProvider::IssueTraces(FRHICommandList & RHICmdList,const FDispatchRequest & Request,TUniformBufferRef<FSceneUniformParameters> SceneUniformBufferRHI,FCollisionGroupHashMap * CollisionGroupHash)
```

AST · строки 85–87

```
86 Пустое тело функции.
```

<a id="sym-403127"></a>

## FNiagaraAsyncGpuTraceProvider::Reset

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraAsyncGpuTraceProvider.h, строка 89 · function

```
void FNiagaraAsyncGpuTraceProvider::Reset()
```

AST · строки 89–91

```
90 Пустое тело функции.
```

<a id="sym-403128"></a>

## FNiagaraAsyncGpuTraceProvider::UE_NONCOPYABLE

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraAsyncGpuTraceProvider.h, строка 97 · prototype

```
FNiagaraAsyncGpuTraceProvider::UE_NONCOPYABLE(FNiagaraAsyncGpuTraceProvider)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-403129"></a>

## FBatchedElementNiagara2DArrayAttribute::FBatchedElementNiagara2DArrayAttribute

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraBatchedElements.h, строка 17 · function

```
FBatchedElementNiagara2DArrayAttribute::FBatchedElementNiagara2DArrayAttribute(const FIntVector4 & InAttributeSlices,FGetTextureAndSamplerDelegate InGetTextureAndSampler=nullptr)
```

AST · строки 17–21

```
18 Инициализирует — : AttributeSlices(InAttributeSlices) , GetTextureAndSampler(InGetTextureAndSampler)
20 Пустое тело функции.
```

<a id="sym-403130"></a>

## FBatchedElementNiagara2DArrayAttribute::BindShaders

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraBatchedElements.h, строка 24 · prototype

```
void FBatchedElementNiagara2DArrayAttribute::BindShaders(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ERHIFeatureLevel::Type InFeatureLevel,const FMatrix & InTransform,const float InGamma,const FMatrix & ColorWeights,const FTexture * Texture)
```

[Разбор связанной реализации](symbols-0403.md#sym-402893)

Комментарий исходника

```
Binds vertex and pixel shaders for this element
```

<a id="sym-403131"></a>

## FBatchedElementNiagaraVolumeAttribute::FBatchedElementNiagaraVolumeAttribute

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraBatchedElements.h, строка 39 · function

```
FBatchedElementNiagaraVolumeAttribute::FBatchedElementNiagaraVolumeAttribute(const FVector2f & InTileUVs,TConstArrayView<FVector3f> InAttributeUVs,TConstArrayView<int32> InAttributeChannels,FGetTextureAndSamplerDelegate InGetTextureAndSampler=nullptr)
```

AST · строки 39–45

```
40 Инициализирует — : TileUVs(InTileUVs) , AttributeUVs(InAttributeUVs) , AttributeChannels(InAttributeChannels) , GetTextureAndSampler(InGetTextureAndSampler)
44 Пустое тело функции.
```

<a id="sym-403132"></a>

## FBatchedElementNiagaraVolumeAttribute::BindShaders

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraBatchedElements.h, строка 48 · prototype

```
void FBatchedElementNiagaraVolumeAttribute::BindShaders(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ERHIFeatureLevel::Type InFeatureLevel,const FMatrix & InTransform,const float InGamma,const FMatrix & ColorWeights,const FTexture * Texture)
```

[Разбор связанной реализации](symbols-0403.md#sym-402898)

Комментарий исходника

```
Binds vertex and pixel shaders for this element
```

<a id="sym-403133"></a>

## FBatchedElementNiagaraInvertColorChannel::FBatchedElementNiagaraInvertColorChannel

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraBatchedElements.h, строка 64 · function

```
FBatchedElementNiagaraInvertColorChannel::FBatchedElementNiagaraInvertColorChannel(uint32 InChannelMask)
```

AST · строки 64–67

```
65 Инициализирует — : ChannelMask(InChannelMask)
66 Пустое тело функции.
```

<a id="sym-403134"></a>

## FBatchedElementNiagaraInvertColorChannel::BindShaders

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraBatchedElements.h, строка 70 · prototype

```
void FBatchedElementNiagaraInvertColorChannel::BindShaders(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ERHIFeatureLevel::Type InFeatureLevel,const FMatrix & InTransform,const float InGamma,const FMatrix & ColorWeights,const FTexture * Texture)
```

[Разбор связанной реализации](symbols-0403.md#sym-402903)

Комментарий исходника

```
Binds vertex and pixel shaders for this element
```

<a id="sym-403135"></a>

## FBatchedElementNiagaraSimple::FBatchedElementNiagaraSimple

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraBatchedElements.h, строка 82 · function

```
FBatchedElementNiagaraSimple::FBatchedElementNiagaraSimple(FMatrix InColorTransform=FMatrix::Identity,bool InAlphaBlend=false)
```

AST · строки 82–86

```
83 Инициализирует — : ColorTransform(InColorTransform) , bAlphaBlend(InAlphaBlend)
85 Пустое тело функции.
```

<a id="sym-403136"></a>

## FBatchedElementNiagaraSimple::BindShaders

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraBatchedElements.h, строка 89 · prototype

```
void FBatchedElementNiagaraSimple::BindShaders(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ERHIFeatureLevel::Type InFeatureLevel,const FMatrix & InTransform,const float InGamma,const FMatrix & ColorWeights,const FTexture * Texture)
```

[Разбор связанной реализации](symbols-0403.md#sym-402904)

Комментарий исходника

```
Binds vertex and pixel shaders for this element
```

<a id="sym-403137"></a>

## NiagaraClearCounts::ClearCountsInt

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraClearCounts.h, строка 14 · prototype

```
void NiagaraClearCounts::ClearCountsInt(FRDGBuilder & GraphBuilder,FRDGBufferUAVRef UAV,TConstArrayView<TPair<uint32,int32>> IndexAndValueArray)
```

[Разбор связанной реализации](symbols-0403.md#sym-402911)

<a id="sym-403138"></a>

## NiagaraClearCounts::ClearCountsUInt

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraClearCounts.h, строка 15 · prototype

```
void NiagaraClearCounts::ClearCountsUInt(FRDGBuilder & GraphBuilder,FRDGBufferUAVRef UAV,TConstArrayView<TPair<uint32,uint32>> IndexAndValueArray)
```

[Разбор связанной реализации](symbols-0403.md#sym-402912)

<a id="sym-403139"></a>

## NiagaraClearCounts::ClearCountsInt

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraClearCounts.h, строка 18 · prototype

```
void NiagaraClearCounts::ClearCountsInt(FRHICommandList & RHICmdList,FRHIUnorderedAccessView * UAV,TConstArrayView<TPair<uint32,int32>> IndexAndValueArray)
```

[Разбор связанной реализации](symbols-0403.md#sym-402919)

Комментарий исходника

```
-TODO:RDG: Deprecated
```

<a id="sym-403140"></a>

## NiagaraClearCounts::ClearCountsUInt

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraClearCounts.h, строка 19 · prototype

```
void NiagaraClearCounts::ClearCountsUInt(FRHICommandList & RHICmdList,FRHIUnorderedAccessView * UAV,TConstArrayView<TPair<uint32,uint32>> IndexAndValueArray)
```

[Разбор связанной реализации](symbols-0403.md#sym-402920)

<a id="sym-403141"></a>

## NiagaraDebugShaders::ClearUAV

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraDebugShaders.h, строка 15 · prototype

```
void NiagaraDebugShaders::ClearUAV(FRDGBuilder & GraphBuilder,FRDGBufferUAVRef UAV,FUintVector4 ClearValues,uint32 UIntsToSet)
```

[Разбор связанной реализации](symbols-0403.md#sym-402937)

<a id="sym-403142"></a>

## NiagaraDebugShaders::DrawDebugLines

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraDebugShaders.h, строка 17 · prototype

```
void NiagaraDebugShaders::DrawDebugLines(class FRDGBuilder & GraphBuilder,const class FSceneView & View,FRDGTextureRef SceneColor,FRDGTextureRef SceneDepth,const uint32 LineInstanceCount,FRDGBufferRef LineBuffer)
```

[Разбор связанной реализации](symbols-0403.md#sym-402938)

<a id="sym-403143"></a>

## NiagaraDebugShaders::DrawDebugLines

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraDebugShaders.h, строка 22 · prototype

```
void NiagaraDebugShaders::DrawDebugLines(class FRDGBuilder & GraphBuilder,const class FSceneView & View,FRDGTextureRef SceneColor,FRDGTextureRef SceneDepth,FRDGBufferRef ArgsBuffer,FRDGBufferRef LineBuffer)
```

[Разбор связанной реализации](symbols-0403.md#sym-402940)

<a id="sym-403144"></a>

## NiagaraDebugShaders::VisualizeTexture

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraDebugShaders.h, строка 27 · prototype

```
void NiagaraDebugShaders::VisualizeTexture(class FRDGBuilder & GraphBuilder,const FSceneView & View,const FScreenPassRenderTarget & Output,const FIntPoint & Location,const int32 & DisplayHeight,const FIntVector4 & AttributesToVisualize,FRDGTextureRef Texture,const FIntVector4 & NumTextureAttributes,uint32 TickCounter,const FVector2D & PreviewDisplayRange=FVector2D::ZeroVector)
```

[Разбор связанной реализации](symbols-0403.md#sym-402942)

<a id="sym-403145"></a>

## FNiagaraDistanceFieldHelper::SetGlobalDistanceFieldParameters

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraDistanceFieldHelper.h, строка 14 · prototype

```
void FNiagaraDistanceFieldHelper::SetGlobalDistanceFieldParameters(const FGlobalDistanceFieldParameterData * OptionalParameterData,FGlobalDistanceFieldParameters2 & ShaderParameters)
```

[Разбор связанной реализации](symbols-0403.md#sym-402944)

<a id="sym-403146"></a>

## FNiagaraGPUSceneUtils::SHADER_PARAMETER_STRUCT_REF

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraGPUSceneUtils.h, строка 17 · prototype

```
FUpdateMeshParticleInstancesParams, FNiagaraGPUSceneUtils::SHADER_PARAMETER_STRUCT_REF(FViewUniformShaderParameters,View)
```

[Одноимённые определения макроса](macros.md#macro-1790)

<a id="sym-403147"></a>

## NiagaraGenerateMips::GenerateMips

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraGenerateMips.h, строка 29 · prototype

```
void NiagaraGenerateMips::GenerateMips(FRDGBuilder & GraphBuilder,FRDGTextureRef RDGTexture,ENiagaraMipMapGenerationType GenType)
```

[Разбор связанной реализации](symbols-0403.md#sym-402951)

<a id="sym-403148"></a>

## NiagaraNeighborQuerySort::Histogram

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraNeighborQuerySort.h, строка 26 · prototype

```
void NiagaraNeighborQuerySort::Histogram(FRDGBuilder & GraphBuilder,FRDGBufferSRVRef CellIdSRV,FRDGBufferUAVRef CellCountUAV,uint32 NumSlots)
```

[Разбор связанной реализации](symbols-0403.md#sym-402967)

Комментарий исходника

```
Pass 2: Build histogram — count particles per cell
```

<a id="sym-403149"></a>

## NiagaraNeighborQuerySort::PrefixSum

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraNeighborQuerySort.h, строка 29 · prototype

```
void NiagaraNeighborQuerySort::PrefixSum(FRDGBuilder & GraphBuilder,FRDGBufferUAVRef CellCountUAV,FRDGBufferUAVRef CellOffsetUAV,uint32 NumCells)
```

[Разбор связанной реализации](symbols-0403.md#sym-402969)

Комментарий исходника

```
Pass 3: Exclusive prefix sum over cell counts
```

<a id="sym-403150"></a>

## NiagaraNeighborQuerySort::Scatter

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraNeighborQuerySort.h, строка 34 · prototype

```
void NiagaraNeighborQuerySort::Scatter(FRDGBuilder & GraphBuilder,FRDGBufferSRVRef CellIdSRV,FRDGBufferSRVRef ParticleIdIndexSRV,FRDGBufferUAVRef CellOffsetUAV,FRDGBufferUAVRef ParticleListUAV,FRDGBufferSRVRef AcquireTagSRV,FRDGBufferUAVRef AcquireTagListUAV,uint32 NumSlots,uint32 MaxCellsPerParticle,bool bHasPersistentIDBuffers)
```

[Разбор связанной реализации](symbols-0403.md#sym-402970)

Комментарий исходника

```
Pass 4: Scatter sorted particle indices (and AcquireTag satellite data)
When bHasPersistentIDBuffers is false, particle index is derived from slot / MaxCellsPerParticle
and AcquireTag is not carried.
```

<a id="sym-403151"></a>

## FNiagaraRibbonComputeCommon::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraRibbonCompute.h, строка 68 · prototype

```
void FNiagaraRibbonComputeCommon::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment,int32 ThreadGroupSize)
```

[Разбор связанной реализации](symbols-0403.md#sym-402971)

<a id="sym-403152"></a>

## FNiagaraRibbonSortPhase1CS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraRibbonCompute.h, строка 94 · prototype

```
FNiagaraRibbonSortPhase1CS::SHADER_USE_PARAMETER_STRUCT(FNiagaraRibbonSortPhase1CS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-403153"></a>

## FNiagaraRibbonSortPhase1CS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraRibbonCompute.h, строка 101 · prototype

```
void FNiagaraRibbonSortPhase1CS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0403.md#sym-402972)

<a id="sym-403154"></a>

## FNiagaraRibbonSortPhase2CS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraRibbonCompute.h, строка 110 · prototype

```
FNiagaraRibbonSortPhase2CS::SHADER_USE_PARAMETER_STRUCT(FNiagaraRibbonSortPhase2CS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-403155"></a>

## FNiagaraRibbonSortPhase2CS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraRibbonCompute.h, строка 117 · prototype

```
void FNiagaraRibbonSortPhase2CS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0403.md#sym-402973)

<a id="sym-403156"></a>

## FNiagaraRibbonVertexReductionInitializationCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraRibbonCompute.h, строка 139 · prototype

```
FNiagaraRibbonVertexReductionInitializationCS::SHADER_USE_PARAMETER_STRUCT(FNiagaraRibbonVertexReductionInitializationCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-403157"></a>

## FNiagaraRibbonVertexReductionInitializationCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraRibbonCompute.h, строка 144 · prototype

```
void FNiagaraRibbonVertexReductionInitializationCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0403.md#sym-402974)

<a id="sym-403158"></a>

## FNiagaraRibbonVertexReductionFinalizeCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraRibbonCompute.h, строка 164 · prototype

```
FNiagaraRibbonVertexReductionFinalizeCS::SHADER_USE_PARAMETER_STRUCT(FNiagaraRibbonVertexReductionFinalizeCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-403159"></a>

## FNiagaraRibbonVertexReductionFinalizeCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraRibbonCompute.h, строка 169 · prototype

```
void FNiagaraRibbonVertexReductionFinalizeCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0403.md#sym-402975)

<a id="sym-403160"></a>

## FNiagaraRibbonUVParamCalculationCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraRibbonCompute.h, строка 198 · prototype

```
FNiagaraRibbonUVParamCalculationCS::SHADER_USE_PARAMETER_STRUCT(FNiagaraRibbonUVParamCalculationCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-403161"></a>

## FNiagaraRibbonUVParamCalculationCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraRibbonCompute.h, строка 203 · prototype

```
void FNiagaraRibbonUVParamCalculationCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0403.md#sym-402976)

<a id="sym-403162"></a>

## FNiagaraRibbonCreateIndexBufferParamsCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraRibbonCompute.h, строка 238 · prototype

```
FNiagaraRibbonCreateIndexBufferParamsCS::SHADER_USE_PARAMETER_STRUCT(FNiagaraRibbonCreateIndexBufferParamsCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-403163"></a>

## FNiagaraRibbonCreateIndexBufferParamsCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraRibbonCompute.h, строка 242 · prototype

```
void FNiagaraRibbonCreateIndexBufferParamsCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0403.md#sym-402977)

<a id="sym-403164"></a>

## FNiagaraRibbonCreateIndexBufferCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraRibbonCompute.h, строка 277 · prototype

```
FNiagaraRibbonCreateIndexBufferCS::SHADER_USE_PARAMETER_STRUCT(FNiagaraRibbonCreateIndexBufferCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-403165"></a>

## FNiagaraRibbonCreateIndexBufferCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraRibbonCompute.h, строка 282 · prototype

```
void FNiagaraRibbonCreateIndexBufferCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0403.md#sym-402978)

<a id="sym-403166"></a>

## FNiagaraRibbonAggregationStepCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraRibbonCompute.h, строка 296 · prototype

```
FNiagaraRibbonAggregationStepCS::SHADER_USE_PARAMETER_STRUCT(FNiagaraRibbonAggregationStepCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-403167"></a>

## FNiagaraRibbonAggregationStepCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraRibbonCompute.h, строка 301 · prototype

```
void FNiagaraRibbonAggregationStepCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0403.md#sym-402979)

<a id="sym-403168"></a>

## FNiagaraRibbonAggregationApplyCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraRibbonCompute.h, строка 317 · prototype

```
FNiagaraRibbonAggregationApplyCS::SHADER_USE_PARAMETER_STRUCT(FNiagaraRibbonAggregationApplyCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-403169"></a>

## FNiagaraRibbonAggregationApplyCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraRibbonCompute.h, строка 322 · prototype

```
void FNiagaraRibbonAggregationApplyCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0403.md#sym-402980)

<a id="sym-403170"></a>

## FNiagaraCopySVTToDenseBufferCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraSVTShaders.h, строка 11 · prototype

```
FNiagaraCopySVTToDenseBufferCS::SHADER_USE_PARAMETER_STRUCT(FNiagaraCopySVTToDenseBufferCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-403171"></a>

## FNiagaraCopySVTToDenseBufferCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraSVTShaders.h, строка 13 · prototype

```
void FNiagaraCopySVTToDenseBufferCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0403.md#sym-402981)

<a id="sym-403172"></a>

## FNiagaraBlendSVTsToDenseBufferCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraSVTShaders.h, строка 30 · prototype

```
FNiagaraBlendSVTsToDenseBufferCS::SHADER_USE_PARAMETER_STRUCT(FNiagaraBlendSVTsToDenseBufferCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-403173"></a>

## FNiagaraBlendSVTsToDenseBufferCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraSVTShaders.h, строка 32 · prototype

```
void FNiagaraBlendSVTsToDenseBufferCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0403.md#sym-402982)

<a id="sym-403174"></a>

## FNiagaraBlendSVTsToDenseBufferCS::ShouldCompilePermutation

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraSVTShaders.h, строка 33 · prototype

```
bool FNiagaraBlendSVTsToDenseBufferCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-0403.md#sym-402983)

<a id="sym-403175"></a>

## FSimulationStageMetaData::FSimulationStageMetaData

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraScriptBase.h, строка 63 · prototype

```
GENERATED_USTRUCT_BODY () FSimulationStageMetaData::FSimulationStageMetaData()
```

Реализация для этой записи пока не установлена.

<a id="sym-403176"></a>

## FSimulationStageMetaData::ShouldRunStage

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraScriptBase.h, строка 145 · function

```
bool FSimulationStageMetaData::ShouldRunStage(bool bResetData) const
```

AST · строки 145–150

```
147 Объявляет — const bool bAlways = ExecuteBehavior == ENiagaraSimStageExecuteBehavior::Always;
148 Объявляет — const bool bResetOnly = ExecuteBehavior == ENiagaraSimStageExecuteBehavior::OnSimulationReset;
149 Возвращает bAlways || (bResetOnly == bResetData)
```

<a id="sym-403177"></a>

## UNiagaraScriptBase::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraScriptBase.h, строка 169 · prototype

```
void UNiagaraScriptBase::ModifyCompilationEnvironment(EShaderPlatform Platform,struct FShaderCompilerEnvironment & OutEnvironment) const
```

Явное объявление · строки 169–169

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-403178"></a>

## UNiagaraScriptBase::ShouldCompile

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraScriptBase.h, строка 170 · prototype

```
bool UNiagaraScriptBase::ShouldCompile(EShaderPlatform Platform) const
```

Явное объявление · строки 170–170

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-403179"></a>

## FNiagaraShader::DECLARE_SHADER_TYPE

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShader.h, строка 26 · prototype

```
FNiagaraShader::DECLARE_SHADER_TYPE(FNiagaraShader,Niagara)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-403180"></a>

## FNiagaraShader::GetDefaultThreadGroupSize

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShader.h, строка 204 · function

```
FIntVector FNiagaraShader::GetDefaultThreadGroupSize(ENiagaraGpuDispatchType DispatchType)
```

AST · строки 204–214

```
207 Выбор ветви — switch (DispatchType)
209   Ветка ENiagaraGpuDispatchType::OneD
209     Возвращает FIntVector(64, 1, 1)
210   Ветка ENiagaraGpuDispatchType::TwoD
210     Возвращает FIntVector(8, 8, 1)
211   Ветка ENiagaraGpuDispatchType::ThreeD
211     Возвращает FIntVector(4, 4, 4)
212   Ветка default
212     Возвращает FIntVector(64, 1, 1)
```

<a id="sym-403181"></a>

## FNiagaraShader::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShader.h, строка 216 · function

```
void FNiagaraShader::ModifyCompilationEnvironment(const FNiagaraShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 216–221

```
218 Вызывает FShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
219 Объявляет — const bool bUseWaveIntrinsics = false;
220 Вызывает OutEnvironment.SetDefine(TEXT("USE_WAVE_INTRINSICS"), bUseWaveIntrinsics ? 1 : 0)
```

<a id="sym-403182"></a>

## FNiagaraShader::FNiagaraShader

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShader.h, строка 223 · function

```
FNiagaraShader::FNiagaraShader()
```

AST · строки 223–223

```
223 Пустое тело функции.
```

<a id="sym-403183"></a>

## FNiagaraShader::FNiagaraShader

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShader.h, строка 224 · prototype

```
FNiagaraShader::FNiagaraShader(const FNiagaraShaderType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-0404.md#sym-403027)

<a id="sym-403184"></a>

## FNiagaraShader::GetDIParameters

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShader.h, строка 226 · function

```
TConstArrayView<FNiagaraDataInterfaceParamRef> FNiagaraShader::GetDIParameters()
```

Возвращает результат MakeArrayView с аргументами DataInterfaceParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает MakeArrayView(DataInterfaceParameters)
```

<a id="sym-403185"></a>

## FNiagaraShader::BuildClassSchema

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShader.h, строка 235 · prototype

```
void FNiagaraShader::BuildClassSchema(FAppendToClassSchemaContext & Context)
```

[Разбор связанной реализации](symbols-0404.md#sym-403028)

Комментарий исходника

```
Called from UNiagaraSystem::AppendToClassSchema() to collect the Script specific details for iterative cooking
```

<a id="sym-403186"></a>

## FNiagaraShader::LAYOUT_FIELD

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShader.h, строка 238 · prototype

```
FNiagaraShader::LAYOUT_FIELD(bool,bNeedsViewUniformBuffer)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-403187"></a>

## FNiagaraShader::LAYOUT_FIELD

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShader.h, строка 239 · prototype

```
FNiagaraShader::LAYOUT_FIELD(uint16,MiscUsageBitMask)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-403188"></a>

## FNiagaraShader::LAYOUT_FIELD

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShader.h, строка 244 · prototype

```
FNiagaraShader::LAYOUT_FIELD(TMemoryImageArray<FNiagaraDataInterfaceParamRef>,DataInterfaceParameters)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Data about parameters used for each Data Interface.
```

<a id="sym-403189"></a>

## FNiagaraShaderMapCompileResults::FNiagaraShaderMapCompileResults

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderCompilationManager.h, строка 12 · function

```
FNiagaraShaderMapCompileResults::FNiagaraShaderMapCompileResults()
```

AST · строки 12–15

```
12 Инициализирует — : NumJobsQueued(0), bAllJobsSucceeded(true)
15 Пустое тело функции.
```

<a id="sym-403190"></a>

## FNiagaraShaderMapFinalizeResults::FNiagaraShaderMapFinalizeResults

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderCompilationManager.h, строка 29 · function

```
FNiagaraShaderMapFinalizeResults::FNiagaraShaderMapFinalizeResults(const FNiagaraShaderMapCompileResults & InCompileResults)
```

AST · строки 29–32

```
29 Инициализирует — : FNiagaraShaderMapCompileResults(InCompileResults), FinalizeJobIndex(0)
32 Пустое тело функции.
```

<a id="sym-403191"></a>

## FNiagaraShaderCompilationManager::FNiagaraShaderCompilationManager

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderCompilationManager.h, строка 41 · prototype

```
FNiagaraShaderCompilationManager::FNiagaraShaderCompilationManager()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-403192"></a>

## FNiagaraShaderCompilationManager::AddJobs

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderCompilationManager.h, строка 43 · prototype

```
void FNiagaraShaderCompilationManager::AddJobs(TArray<FShaderCommonCompileJobPtr> InNewJobs)
```

[Разбор связанной реализации](symbols-0404.md#sym-403037)

<a id="sym-403193"></a>

## FNiagaraShaderCompilationManager::ProcessAsyncResults

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderCompilationManager.h, строка 44 · prototype

```
void FNiagaraShaderCompilationManager::ProcessAsyncResults()
```

[Разбор связанной реализации](symbols-0404.md#sym-403038)

<a id="sym-403194"></a>

## FNiagaraShaderCompilationManager::FinishCompilation

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderCompilationManager.h, строка 46 · prototype

```
void FNiagaraShaderCompilationManager::FinishCompilation(const TArray<int32> & ShaderMapIdsToFinishCompiling)
```

[Разбор связанной реализации](symbols-0404.md#sym-403041)

<a id="sym-403195"></a>

## FNiagaraShaderCompilationManager::ProcessCompiledNiagaraShaderMaps

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderCompilationManager.h, строка 48 · prototype

```
void FNiagaraShaderCompilationManager::ProcessCompiledNiagaraShaderMaps(TMap<int32,FNiagaraShaderMapFinalizeResults> & CompiledShaderMaps,float TimeBudget)
```

[Разбор связанной реализации](symbols-0404.md#sym-403039)

<a id="sym-403196"></a>

## INiagaraShaderModule::DECLARE_DELEGATE_RetVal

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderModule.h, строка 17 · prototype

```
INiagaraShaderModule::DECLARE_DELEGATE_RetVal(void,FOnProcessQueue)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (void,FOnProcessQueue). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-403197"></a>

## INiagaraShaderModule::DECLARE_DELEGATE_RetVal_OneParam

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderModule.h, строка 18 · prototype

```
INiagaraShaderModule::DECLARE_DELEGATE_RetVal_OneParam(UNiagaraDataInterfaceBase *,FOnRequestDefaultDataInterface,const FString &)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (UNiagaraDataInterfaceBase *,FOnRequestDefaultDataInterface,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-403198"></a>

## INiagaraShaderModule::SetOnProcessShaderCompilationQueue

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderModule.h, строка 20 · prototype

```
FDelegateHandle INiagaraShaderModule::SetOnProcessShaderCompilationQueue(FOnProcessQueue InOnProcessQueue)
```

[Разбор связанной реализации](symbols-0404.md#sym-403049)

<a id="sym-403199"></a>

## INiagaraShaderModule::ResetOnProcessShaderCompilationQueue

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderModule.h, строка 21 · prototype

```
void INiagaraShaderModule::ResetOnProcessShaderCompilationQueue(FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-0404.md#sym-403050)

<a id="sym-403200"></a>

## INiagaraShaderModule::ProcessShaderCompilationQueue

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderModule.h, строка 22 · prototype

```
void INiagaraShaderModule::ProcessShaderCompilationQueue()
```

[Разбор связанной реализации](symbols-0404.md#sym-403051)

<a id="sym-403201"></a>

## INiagaraShaderModule::SetOnRequestDefaultDataInterfaceHandler

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderModule.h, строка 25 · prototype

```
FDelegateHandle INiagaraShaderModule::SetOnRequestDefaultDataInterfaceHandler(FOnRequestDefaultDataInterface InHandler)
```

[Разбор связанной реализации](symbols-0404.md#sym-403052)

Комментарий исходника

```
Handles converting string name to data interface CDO pointer
```

<a id="sym-403202"></a>

## INiagaraShaderModule::ResetOnRequestDefaultDataInterfaceHandler

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderModule.h, строка 26 · prototype

```
void INiagaraShaderModule::ResetOnRequestDefaultDataInterfaceHandler()
```

[Разбор связанной реализации](symbols-0404.md#sym-403053)

<a id="sym-403203"></a>

## INiagaraShaderModule::RequestDefaultDataInterface

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderModule.h, строка 27 · prototype

```
UNiagaraDataInterfaceBase * INiagaraShaderModule::RequestDefaultDataInterface(const FString & DIClassName)
```

[Разбор связанной реализации](symbols-0404.md#sym-403054)

<a id="sym-403204"></a>

## INiagaraShaderModule::StartupModule

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderModule.h, строка 29 · prototype

```
void INiagaraShaderModule::StartupModule()
```

[Разбор связанной реализации](symbols-0404.md#sym-403048)

<a id="sym-403205"></a>

## INiagaraShaderModule::ShutdownModule

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderModule.h, строка 31 · function

```
void INiagaraShaderModule::ShutdownModule()
```

Выполняет присваивание Singleton из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–34

```
33 Записывает в Singleton значение nullptr
```

<a id="sym-403206"></a>

## INiagaraShaderModule::Get

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderModule.h, строка 37 · function

```
INiagaraShaderModule * INiagaraShaderModule::Get()
```

AST · строки 37–40

```
39 Возвращает Singleton
```

<a id="sym-403207"></a>

## FNiagaraShaderParametersBuilder::FNiagaraShaderParametersBuilder

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderParametersBuilder.h, строка 11 · function

```
FNiagaraShaderParametersBuilder::FNiagaraShaderParametersBuilder(const FNiagaraDataInterfaceGPUParamInfo & InGPUParamInfo,TArray<FString> & InLooseNames,TArray<FNiagaraDataInterfaceStructIncludeInfo> & InStructIncludeInfos,FShaderParametersMetadataBuilder & InMetadataBuilder)
```

AST · строки 11–17

```
12 Инициализирует — : GPUParamInfo(InGPUParamInfo) , StructIncludeInfos(InStructIncludeInfos) , LooseNames(InLooseNames) , MetadataBuilder(InMetadataBuilder)
16 Пустое тело функции.
```

<a id="sym-403208"></a>

## FNiagaraShaderParametersBuilder::AddLooseParam

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderParametersBuilder.h, строка 21 · function

```
void FNiagaraShaderParametersBuilder::AddLooseParam(const TCHAR * Name)
```

AST · строки 21–25

```
23 Вызывает LooseNames.Emplace(FString::Printf(TEXT("%s_%s"), *GPUParamInfo.DataInterfaceHLSLSymbol, Name))
24 Вызывает MetadataBuilder.AddParam<T>(*LooseNames.Last())
```

<a id="sym-403209"></a>

## FNiagaraShaderParametersBuilder::AddLooseParamArray

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderParametersBuilder.h, строка 29 · function

```
void FNiagaraShaderParametersBuilder::AddLooseParamArray(const TCHAR * Name,int32 NumElements)
```

AST · строки 29–33

```
31 Вызывает LooseNames.Emplace(FString::Printf(TEXT("%s_%s"), *GPUParamInfo.DataInterfaceHLSLSymbol, Name))
32 Вызывает MetadataBuilder.AddParamArray<T>(*LooseNames.Last(), NumElements)
```

<a id="sym-403210"></a>

## FNiagaraShaderParametersBuilder::AddNestedStruct

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderParametersBuilder.h, строка 37 · function

```
void FNiagaraShaderParametersBuilder::AddNestedStruct()
```

AST · строки 37–40

```
39 Вызывает MetadataBuilder.AddNestedStruct<T>(*GPUParamInfo.DataInterfaceHLSLSymbol)
```

<a id="sym-403211"></a>

## FNiagaraShaderParametersBuilder::AddIncludedStruct

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderParametersBuilder.h, строка 44 · function

```
void FNiagaraShaderParametersBuilder::AddIncludedStruct(const FShaderParametersMetadata * StructMetadata)
```

AST · строки 44–59

```
46 Перебор — for (const FNiagaraDataInterfaceStructIncludeInfo& Existing : StructIncludeInfos)
48   Если (Existing.StructMetadata == StructMetadata)
50     Завершает вызов без значения
54 Объявляет — FNiagaraDataInterfaceStructIncludeInfo& NewInfo = StructIncludeInfos.AddDefaulted_GetRef();
55 Записывает в NewInfo.StructMetadata значение StructMetadata
56 Записывает в NewInfo.ParamterOffset значение Align(MetadataBuilder.GetNextMemberOffset(), SHADER_PARAMETER_STRUCT_ALIGNMENT)
58 Вызывает MetadataBuilder.AddIncludedStruct(StructMetadata)
```

<a id="sym-403212"></a>

## FNiagaraShaderParametersBuilder::AddIncludedStruct

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderParametersBuilder.h, строка 63 · function

```
void FNiagaraShaderParametersBuilder::AddIncludedStruct()
```

AST · строки 63–66

```
65 Вызывает AddIncludedStruct(TShaderParameterStructTypeInfo<T>::GetStructMetadata())
```

<a id="sym-403213"></a>

## FNiagaraShaderParametersBuilder::GetGeneratedFunctions

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderParametersBuilder.h, строка 68 · function

```
TConstArrayView<FNiagaraDataInterfaceGeneratedFunction> FNiagaraShaderParametersBuilder::GetGeneratedFunctions() const
```

AST · строки 68–68

```
68 Возвращает GPUParamInfo.GeneratedFunctions
```

<a id="sym-403214"></a>

## NiagaraInitGPUFreeIDList

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderParticleID.h, строка 12 · prototype

```
void NiagaraInitGPUFreeIDList(FRHICommandList & RHICmdList,ERHIFeatureLevel::Type FeatureLevel,FRHIUnorderedAccessView * NewBufferUAV,uint32 NewBufferNumElements,FRHIShaderResourceView * ExistingBufferSRV,uint32 ExistingBufferNumElements)
```

[Разбор связанной реализации](symbols-0404.md#sym-403058)

<a id="sym-403215"></a>

## NiagaraComputeGPUFreeIDs

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderParticleID.h, строка 13 · prototype

```
void NiagaraComputeGPUFreeIDs(FRHICommandList & RHICmdList,ERHIFeatureLevel::Type FeatureLevel,FRHIShaderResourceView * IDToIndexTableSRV,uint32 NumIDs,FRHIUnorderedAccessView * FreeIDUAV,FRHIUnorderedAccessView * FreeIDListSizesUAV,uint32 FreeIDListIndex)
```

[Разбор связанной реализации](symbols-0404.md#sym-403063)

<a id="sym-403216"></a>

## NiagaraFillGPUIntBuffer

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderParticleID.h, строка 14 · prototype

```
void NiagaraFillGPUIntBuffer(FRHICommandList & RHICmdList,ERHIFeatureLevel::Type FeatureLevel,FRHIUnorderedAccessView * BufferUAV,uint32 NumElements,int32 FillValue)
```

[Разбор связанной реализации](symbols-0404.md#sym-403067)

<a id="sym-403217"></a>

## UpdateNiagaraShaderCompilingStats

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderType.h, строка 33 · prototype

```
void UpdateNiagaraShaderCompilingStats(const FNiagaraShaderScript * Script)
```

Комментарий исходника

```
Called for every Niagara shader to update the appropriate stats.
```

<a id="sym-403218"></a>

## DumpComputeShaderStats

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderType.h, строка 40 · prototype

```
void DumpComputeShaderStats(EShaderPlatform Platform)
```

Комментарий исходника

```
Dump shader stats for a given platform.

@param	Platform	Platform to dump stats for.
```

<a id="sym-403219"></a>

## FNiagaraShaderPermutationParameters::FNiagaraShaderPermutationParameters

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderType.h, строка 46 · function

```
FNiagaraShaderPermutationParameters::FNiagaraShaderPermutationParameters(EShaderPlatform InPlatform,const FNiagaraShaderScript * InScript)
```

AST · строки 46–49

```
47 Инициализирует — : FShaderPermutationParameters(InPlatform) , Script(InScript)
49 Пустое тело функции.
```

<a id="sym-403220"></a>

## FNiagaraShaderType::FParameters::FParameters

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderType.h, строка 62 · function

```
FNiagaraShaderType::FParameters::FParameters(const TSharedRef<FNiagaraShaderScriptParametersMetadata> & InScriptParametersMetadata)
```

AST · строки 62–65

```
63 Инициализирует — : ScriptParametersMetadata(InScriptParametersMetadata)
64 Пустое тело функции.
```

<a id="sym-403221"></a>

## FNiagaraShaderType::CompiledShaderInitializerType::CompiledShaderInitializerType

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderType.h, строка 70 · function

```
FNiagaraShaderType::CompiledShaderInitializerType::CompiledShaderInitializerType(const FShaderType * InType,const FParameters * InParameters,int32 InPermutationId,const FShaderCompilerOutput & CompilerOutput,uint64 InNiagaraShaderMapHash)
```

AST · строки 70–79

```
77 Инициализирует — : FShaderCompiledShaderInitializerType(InType, InParameters, InPermutationId, CompilerOutput, InNiagaraShaderMapHash, nullptr, nullptr)
78 Пустое тело функции.
```

<a id="sym-403222"></a>

## FNiagaraShaderType::FNiagaraShaderType

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderType.h, строка 82 · function

```
FNiagaraShaderType::FNiagaraShaderType(FTypeLayoutDesc & InTypeLayout,const TCHAR * InName,const TCHAR * InSourceFilename,const TCHAR * InFunctionName,uint32 InFrequency,int32 InTotalPermutationCount,int32 InTotalSpecializationCount,ConstructSerializedType InConstructSerializedRef,ConstructCompiledType InConstructCompiledRef,ShouldCompilePermutationType InShouldCompilePermutationRef,ShouldPrecachePermutationType InShouldPrecachePermutationRef,GetUnspecializedIdType InGetUnspecializedIdRef,GetSpecializationValuesType InGetSpecializationValuesRef,GetRayTracingPayloadTypeType InGetRayTracingPayloadTypeRef,GetShaderBindingLayoutType InGetShaderBindingLayoutTypeRef,ModifyCompilationEnvironmentType InModifyCompilationEnvironmentRef,ValidateCompiledResultType InValidateCompiledResultRef,GetOverrideJobPriorityType InGetOverrideJobPriorityRef,uint32 InTypeSize,const FShaderParametersMetadata * InRootParametersMetadata=nullptr,GetPermutationIdStringType InGetPermutationIdStringRef=nullptr)
```

AST · строки 82–131

```
109 Инициализирует — : FShaderType(EShaderTypeForDynamicCast::Niagara, InTypeLayout, InName, InSourceFilename, InFunctionName, SF_Compute, InTotalPermutationCount, InTotalSpecializationCount, InConstructSerializedRef, InConstructCompiledRef, InShouldCompilePermutationRef, InShouldPrecachePermutationRef, InGetUnspecializedIdRef, InGetSpecializationValuesRef, InGetRayTracingPayloadTypeRef, InGetShaderBindingLayoutTypeRef, #if WITH_EDITOR InModifyCompilationEnvironmentRef, InValidateCompiledResultRef, InGetOverrideJobPriorityRef, #endif // WITH_EDITOR InTypeSize, InRootParametersMetadata #if WITH_EDITOR , InGetPermutationIdStringRef #endif // WITH_EDITOR )
130 Вызывает check(InTotalPermutationCount == 1)
```

<a id="sym-403223"></a>

## FNiagaraShaderType::BeginCompileShader

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderType.h, строка 138 · prototype

```
void FNiagaraShaderType::BeginCompileShader(uint32 ShaderMapId,int32 PermutationId,const FNiagaraShaderScript * Script,FSharedShaderCompilerEnvironment * CompilationEnvironment,EShaderPlatform Platform,TArray<TRefCountPtr<FShaderCommonCompileJob>> & NewJobs,FShaderTarget Target)
```

Комментарий исходника

```
Enqueues a compilation for a new shader of this type.
@param Script - The script to link the shader with.
```

<a id="sym-403224"></a>

## FNiagaraShaderType::BeginCompileShaderFromSource

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderType.h, строка 148 · prototype

```
void FNiagaraShaderType::BeginCompileShaderFromSource(FStringView FriendlyName,uint32 ShaderMapId,int32 PermutationId,TSharedRef<FNiagaraShaderScriptParametersMetadata> ShaderParameters,FSharedShaderCompilerEnvironment * CompilationEnvironment,FStringView ScriptSource,EShaderPlatform Platform,const FSimulationStageMetaData & SimStageMetaData,FShaderTarget Target,TArray<TRefCountPtr<FShaderCommonCompileJob>> & NewJobs) const
```

[Разбор связанной реализации](symbols-0403.md#sym-402997)

<a id="sym-403225"></a>

## FNiagaraShaderType::FinishCompileShader

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderType.h, строка 166 · prototype

```
FShader * FNiagaraShaderType::FinishCompileShader(uint64 NiagaraShaderMapHash,const FShaderCompileJob & CurrentJob) const
```

[Разбор связанной реализации](symbols-0403.md#sym-402999)

Комментарий исходника

```
Either creates a new instance of this type or returns an equivalent existing shader.
@param NiagaraShaderMapHash - The hash computed for the owning shadermap
@param CurrentJob - Compile job that was enqueued by BeginCompileShader.
```

<a id="sym-403226"></a>

## FNiagaraShaderType::ShouldCache

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderType.h, строка 178 · function

```
bool FNiagaraShaderType::ShouldCache(EShaderPlatform Platform,const FNiagaraShaderScript * Script) const
```

AST · строки 178–181

```
180 Возвращает ShouldCompilePermutation(FNiagaraShaderPermutationParameters(Platform, Script))
```

<a id="sym-403227"></a>

## FNiagaraShaderType::AddUniformBufferIncludesToEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderType.h, строка 185 · prototype

```
void FNiagaraShaderType::AddUniformBufferIncludesToEnvironment(FShaderCompilerEnvironment & OutEnvironment,EShaderPlatform Platform) const
```

[Разбор связанной реализации](symbols-0403.md#sym-402998)

Комментарий исходника

```
Adds include statements for uniform buffers that this shader type references, and builds a prefix for the shader file with the include statements.
```

<a id="sym-403228"></a>

## FNiagaraShaderType::SetupCompileEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShaderType.h, строка 193 · function

```
void FNiagaraShaderType::SetupCompileEnvironment(EShaderPlatform Platform,const FNiagaraShaderScript * Script,FShaderCompilerEnvironment & Environment) const
```

AST · строки 193–196

```
195 Вызывает ModifyCompilationEnvironment(FNiagaraShaderPermutationParameters(Platform, Script), Environment)
```

<a id="sym-403229"></a>

## FNiagaraCompileEvent::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 60 · function

```
FNiagaraCompileEvent::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 60–71

```
64 Записывает в Severity значение FNiagaraCompileEventSeverity::Display
65 Записывает в Message значение FString()
66 Записывает в ShortDescription значение FString()
67 Записывает в NodeGuid значение FGuid()
68 Записывает в PinGuid значение FGuid()
69 Вызывает StackGuids.Empty()
70 Записывает в Source значение FNiagaraCompileEventSource::Unset
```

<a id="sym-403230"></a>

## FNiagaraCompileEvent::FNiagaraCompileEvent

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 73 · function

```
FNiagaraCompileEvent::FNiagaraCompileEvent(FNiagaraCompileEventSeverity InSeverity,const FString & InMessage,FString InShortDescription=FString (),FGuid InNodeGuid=FGuid (),FGuid InPinGuid=FGuid (),const TArray<FGuid> & InCallstackGuids=TArray<FGuid> (),FNiagaraCompileEventSource InSource=FNiagaraCompileEventSource::Unset)
```

AST · строки 73–89

```
82 Инициализирует — : Severity(InSeverity) , Message(InMessage) , ShortDescription(InShortDescription) , NodeGuid(InNodeGuid) , PinGuid(InPinGuid) , StackGuids(InCallstackGuids) , Source(InSource)
89 Пустое тело функции.
```

<a id="sym-403231"></a>

## FNiagaraCompileEvent::operator ==

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 113 · function

```
bool FNiagaraCompileEvent::operator ==(const FNiagaraCompileEvent & Other) const
```

AST · строки 113–116

```
115 Возвращает Other.Severity == Severity && Other.Message == Message && Other.ShortDescription == ShortDescription && Other.NodeGuid == NodeGuid && Other.PinGuid == PinGuid && Other.Source == Source
```

<a id="sym-403232"></a>

## FNiagaraShaderMapPointerTable::AddIndexedPointer

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 125 · prototype

```
int32 FNiagaraShaderMapPointerTable::AddIndexedPointer(const FTypeLayoutDesc & TypeDesc,void * Ptr)
```

[Разбор связанной реализации](symbols-0403.md#sym-402989)

<a id="sym-403233"></a>

## FNiagaraShaderMapPointerTable::GetIndexedPointer

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 126 · prototype

```
void * FNiagaraShaderMapPointerTable::GetIndexedPointer(const FTypeLayoutDesc & TypeDesc,uint32 i) const
```

[Разбор связанной реализации](symbols-0403.md#sym-402990)

<a id="sym-403234"></a>

## FNiagaraShaderMapPointerTable::SaveToArchive

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 128 · prototype

```
void FNiagaraShaderMapPointerTable::SaveToArchive(FArchive & Ar,const FPlatformTypeLayoutParameters & LayoutParams,const void * FrozenObject) const
```

[Разбор связанной реализации](symbols-0403.md#sym-402991)

<a id="sym-403235"></a>

## FNiagaraShaderMapPointerTable::LoadFromArchive

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 129 · prototype

```
bool FNiagaraShaderMapPointerTable::LoadFromArchive(FArchive & Ar,const FPlatformTypeLayoutParameters & LayoutParams,void * FrozenObject)
```

[Разбор связанной реализации](symbols-0403.md#sym-402992)

<a id="sym-403236"></a>

## FNiagaraDataInterfaceGeneratedFunction::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 144 · prototype

```
FNiagaraDataInterfaceGeneratedFunction::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-403237"></a>

## FNiagaraDataInterfaceGeneratedFunction::FindSpecifierValue

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 163 · function

```
const FName * FNiagaraDataInterfaceGeneratedFunction::FindSpecifierValue(const FName & Name) const
```

AST · строки 163–173

```
165 Перебор — for (const TTuple<FName, FName>& Specifier : Specifiers)
167   Если (Specifier.template Get<0>() == Name)
169     Возвращает &Specifier.template Get<1>()
172 Возвращает nullptr
```

<a id="sym-403238"></a>

## FNiagaraDataInterfaceGeneratedFunction::Serialize

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 175 · prototype

```
bool FNiagaraDataInterfaceGeneratedFunction::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0404.md#sym-403030)

<a id="sym-403239"></a>

## FNiagaraDataInterfaceGeneratedFunction::operator ==

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 178 · function

```
bool FNiagaraDataInterfaceGeneratedFunction::operator ==(const FNiagaraDataInterfaceGeneratedFunction & Other) const
```

AST · строки 178–196

```
180 Если (DefinitionName != Other.DefinitionName || InstanceName != Other.InstanceName || MiscUsageBitMask != Other.MiscUsageBitMask)
181   Возвращает false
182 Если (Specifiers.Num() != Other.Specifiers.Num())
183   Возвращает false
184 Цикл — for (int32 i = 0; i < Specifiers.Num(); i++)
186   Если (Specifiers[i] != Other.Specifiers[i])
187     Возвращает false
190 Если (VariadicInputs != Other.VariadicInputs)
191   Возвращает false
192 Если (VariadicOutputs != Other.VariadicOutputs)
193   Возвращает false
195 Возвращает true
```

<a id="sym-403240"></a>

## FNiagaraDataInterfaceGeneratedFunction::operator !=

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 198 · function

```
bool FNiagaraDataInterfaceGeneratedFunction::operator !=(const FNiagaraDataInterfaceGeneratedFunction & Other) const
```

AST · строки 198–201

```
200 Возвращает !(*this == Other)
```

<a id="sym-403241"></a>

## FNiagaraDataInterfaceGPUParamInfo::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 218 · prototype

```
FNiagaraDataInterfaceGPUParamInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-403242"></a>

## FNiagaraDataInterfaceGPUParamInfo::IsExternalParameter

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 240 · prototype

```
bool FNiagaraDataInterfaceGPUParamInfo::IsExternalParameter() const
```

[Разбор связанной реализации](symbols-0404.md#sym-403033)

Комментарий исходника

```
Check to see if this is an external parameter or not.
An external parameter is defined as one that is not contained within the Niagara system, i.e. a user or parameter collection parameter.
```

<a id="sym-403243"></a>

## FNiagaraDataInterfaceGPUParamInfo::IsUserParameter

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 243 · prototype

```
bool FNiagaraDataInterfaceGPUParamInfo::IsUserParameter() const
```

[Разбор связанной реализации](symbols-0404.md#sym-403034)

<a id="sym-403244"></a>

## FNiagaraDataInterfaceGPUParamInfo::Serialize

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 245 · prototype

```
bool FNiagaraDataInterfaceGPUParamInfo::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0404.md#sym-403035)

<a id="sym-403245"></a>

## FNiagaraShaderScriptExternalConstant::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 259 · prototype

```
FNiagaraShaderScriptExternalConstant::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-403246"></a>

## FNiagaraShaderScriptParametersMetadata::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 280 · prototype

```
FNiagaraShaderScriptParametersMetadata::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-403247"></a>

## FNiagaraDataInterfaceParamRef::DECLARE_TYPE_LAYOUT

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 299 · prototype

```
FNiagaraDataInterfaceParamRef::DECLARE_TYPE_LAYOUT(FNiagaraDataInterfaceParamRef,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-403248"></a>

## FNiagaraDataInterfaceParamRef::FNiagaraDataInterfaceParamRef

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 301 · function

```
FNiagaraDataInterfaceParamRef::FNiagaraDataInterfaceParamRef()
```

AST · строки 301–301

```
301 Пустое тело функции.
```

<a id="sym-403249"></a>

## FNiagaraDataInterfaceParamRef::~FNiagaraDataInterfaceParamRef

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 302 · function

```
FNiagaraDataInterfaceParamRef::~FNiagaraDataInterfaceParamRef()
```

Передаёт управление Parameters.SafeDelete без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 302–302

```
302 Вызывает Parameters.SafeDelete()
```

<a id="sym-403250"></a>

## FNiagaraDataInterfaceParamRef::LAYOUT_FIELD

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 304 · prototype

```
FNiagaraDataInterfaceParamRef::LAYOUT_FIELD(uint32,ShaderParametersOffset)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-403251"></a>

## FNiagaraDataInterfaceParamRef::LAYOUT_FIELD

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 307 · prototype

```
FNiagaraDataInterfaceParamRef::LAYOUT_FIELD(TIndexedPtr<UNiagaraDataInterfaceBase>,DIType)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Type of Parameters
```

<a id="sym-403252"></a>

## FNiagaraDataInterfaceParamRef::WriteFrozenParameters

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 310 · prototype

```
void FNiagaraDataInterfaceParamRef::WriteFrozenParameters(FMemoryImageWriter & Writer,const TMemoryImagePtr<FNiagaraDataInterfaceParametersCS> & InParameters) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403032)

Комментарий исходника

```
Pointer to parameters struct for this data interface.
```

<a id="sym-403253"></a>

## FNiagaraDataInterfaceParamRef::LAYOUT_FIELD_WITH_WRITER

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 311 · prototype

```
FNiagaraDataInterfaceParamRef::LAYOUT_FIELD_WITH_WRITER(TMemoryImagePtr<FNiagaraDataInterfaceParametersCS>,Parameters,WriteFrozenParameters)
```

[Одноимённые определения макроса](macros.md#macro-1511)

<a id="sym-403254"></a>

## FNiagaraShaderMapId::DECLARE_TYPE_LAYOUT

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 317 · prototype

```
FNiagaraShaderMapId::DECLARE_TYPE_LAYOUT(FNiagaraShaderMapId,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-403255"></a>

## FNiagaraShaderMapId::LAYOUT_FIELD

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 320 · prototype

```
FNiagaraShaderMapId::LAYOUT_FIELD(FGuid,CompilerVersionID)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The version of the compiler that this needs to be built against.
```

<a id="sym-403256"></a>

## FNiagaraShaderMapId::LAYOUT_FIELD

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 323 · prototype

```
FNiagaraShaderMapId::LAYOUT_FIELD(ERHIFeatureLevel::Type,FeatureLevel)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Feature level that the shader map is going to be compiled for.
```

<a id="sym-403257"></a>

## FNiagaraShaderMapId::LAYOUT_FIELD

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 326 · prototype

```
FNiagaraShaderMapId::LAYOUT_FIELD(TMemoryImageArray<FMemoryImageString>,AdditionalDefines)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Configuration options
```

<a id="sym-403258"></a>

## FNiagaraShaderMapId::LAYOUT_FIELD

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 329 · prototype

```
FNiagaraShaderMapId::LAYOUT_FIELD(TMemoryImageArray<FMemoryImageString>,AdditionalVariables)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Configuration options
```

<a id="sym-403259"></a>

## FNiagaraShaderMapId::LAYOUT_FIELD

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 334 · prototype

```
FNiagaraShaderMapId::LAYOUT_FIELD(FSHAHash,BaseCompileHash)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The hash of the subgraph this shader primarily represents.
```

<a id="sym-403260"></a>

## FNiagaraShaderMapId::LAYOUT_FIELD

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 337 · prototype

```
FNiagaraShaderMapId::LAYOUT_FIELD(TMemoryImageArray<FSHAHash>,ReferencedCompileHashes)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The compile hashes of the top level scripts the script is dependent on.
```

<a id="sym-403261"></a>

## FNiagaraShaderMapId::LAYOUT_FIELD

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 342 · prototype

```
FNiagaraShaderMapId::LAYOUT_FIELD(FPlatformTypeLayoutParameters,LayoutParams)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Type layout parameters of the memory image
```

<a id="sym-403262"></a>

## FNiagaraShaderMapId::LAYOUT_FIELD

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 347 · prototype

```
FNiagaraShaderMapId::LAYOUT_FIELD(TMemoryImageArray<FShaderTypeDependency>,ShaderTypeDependencies)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Shader type dependencies
```

<a id="sym-403263"></a>

## FNiagaraShaderMapId::LAYOUT_FIELD_INITIALIZED

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 350 · prototype

```
FNiagaraShaderMapId::LAYOUT_FIELD_INITIALIZED(bool,bUsesRapidIterationParams,true)
```

[Одноимённые определения макроса](macros.md#macro-1510)

Комментарий исходника

```
Whether or not we need to bake Rapid Iteration params. True to keep params, false to bake.
```

<a id="sym-403264"></a>

## FNiagaraShaderMapId::FNiagaraShaderMapId

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 352 · function

```
FNiagaraShaderMapId::FNiagaraShaderMapId()
```

AST · строки 352–355

```
353 Инициализирует — : CompilerVersionID() , FeatureLevel(GMaxRHIFeatureLevel)
355 Пустое тело функции.
```

<a id="sym-403265"></a>

## FNiagaraShaderMapId::~FNiagaraShaderMapId

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 357 · prototype

```
FNiagaraShaderMapId::~FNiagaraShaderMapId()
```

Явное объявление · строки 357–357

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-403266"></a>

## GetTypeHash

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 363 · function

```
uint32 GetTypeHash(const FNiagaraShaderMapId & Ref)
```

Возвращает результат GetTypeHash с аргументами Ref.BaseCompileHash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–366

```
365 Возвращает GetTypeHash(Ref.BaseCompileHash)
```

<a id="sym-403267"></a>

## FNiagaraShaderMapId::GetSizeBytes

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 368 · function

```
SIZE_T FNiagaraShaderMapId::GetSizeBytes() const
```

Возвращает результат sizeof с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–371

```
370 Возвращает sizeof(*this)
```

<a id="sym-403268"></a>

## FNiagaraShaderMapId::GetScriptHash

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 374 · prototype

```
uint64 FNiagaraShaderMapId::GetScriptHash() const
```

[Разбор связанной реализации](symbols-0403.md#sym-402993)

Комментарий исходника

```
Hashes the script-specific part of this shader map Id.
```

<a id="sym-403269"></a>

## FNiagaraShaderMapId::operator ==

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 382 · prototype

```
bool FNiagaraShaderMapId::operator ==(const FNiagaraShaderMapId & ReferenceSet) const
```

[Разбор связанной реализации](symbols-0403.md#sym-402994)

Комментарий исходника

```
Tests this set against another for equality, disregarding override settings.

@param ReferenceSet	The set to compare against
@return				true if the sets are equal
```

<a id="sym-403270"></a>

## FNiagaraShaderMapId::operator !=

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 384 · function

```
bool FNiagaraShaderMapId::operator !=(const FNiagaraShaderMapId & ReferenceSet) const
```

AST · строки 384–387

```
386 Возвращает !(*this == ReferenceSet)
```

<a id="sym-403271"></a>

## FNiagaraShaderMapId::AppendKeyString

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 391 · prototype

```
void FNiagaraShaderMapId::AppendKeyString(FString & KeyString) const
```

[Разбор связанной реализации](symbols-0403.md#sym-402995)

Комментарий исходника

```
Appends string representations of this Id to a key string.
```

<a id="sym-403272"></a>

## FNiagaraCompilationQueue::Get

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 419 · function

```
FNiagaraCompilationQueue * FNiagaraCompilationQueue::Get()
```

AST · строки 419–426

```
421 Если (Singleton == nullptr)
423   Записывает в Singleton значение new FNiagaraCompilationQueue()
425 Возвращает Singleton
```

<a id="sym-403273"></a>

## FNiagaraCompilationQueue::GetQueue

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 428 · function

```
TArray<NiagaraCompilationQueueItem> & FNiagaraCompilationQueue::GetQueue()
```

Границы Ctags · строки 428–431

```
430 Возвращает CompilationQueue
```

<a id="sym-403274"></a>

## FNiagaraCompilationQueue::Queue

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 433 · function

```
void FNiagaraCompilationQueue::Queue(FNiagaraShaderScript * InScript,FNiagaraShaderMapRef InShaderMap,const FNiagaraShaderMapId & MapId,EShaderPlatform InPlatform,bool InApply)
```

AST · строки 433–443

```
435 Вызывает check(IsInGameThread())
436 Объявляет — NiagaraCompilationQueueItem NewQueueItem;
437 Записывает в NewQueueItem.Script значение InScript
438 Записывает в NewQueueItem.ShaderMap значение InShaderMap
439 Записывает в NewQueueItem.ShaderMapId значение MapId
440 Записывает в NewQueueItem.Platform значение InPlatform
441 Записывает в NewQueueItem.bApply значение InApply
442 Вызывает CompilationQueue.Add(NewQueueItem)
```

<a id="sym-403275"></a>

## FNiagaraCompilationQueue::RemovePending

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 445 · function

```
void FNiagaraCompilationQueue::RemovePending(FNiagaraShaderScript * InScript)
```

AST · строки 445–455

```
447 Вызывает check(IsInGameThread())
448 Перебор — for (NiagaraCompilationQueueItem& Item : CompilationQueue)
450   Если (Item.Script == InScript)
452     Записывает в Item.Script значение nullptr
```

<a id="sym-403276"></a>

## FNiagaraShaderMapContent::DECLARE_TYPE_LAYOUT

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 468 · prototype

```
FNiagaraShaderMapContent::DECLARE_TYPE_LAYOUT(FNiagaraShaderMapContent,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-403277"></a>

## FNiagaraShaderMapContent::FNiagaraShaderMapContent

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 470 · function

```
FNiagaraShaderMapContent::FNiagaraShaderMapContent(const EShaderPlatform InPlatform)
```

AST · строки 470–470

```
470 Инициализирует — : Super(InPlatform)
470 Пустое тело функции.
```

<a id="sym-403278"></a>

## FNiagaraShaderMapContent::LAYOUT_FIELD

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 473 · prototype

```
FNiagaraShaderMapContent::LAYOUT_FIELD(FNiagaraShaderMapId,ShaderMapId)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The static parameter set that this shader map was compiled with
```

<a id="sym-403279"></a>

## FNiagaraShaderMap::FindId

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 491 · prototype

```
FNiagaraShaderMap * FNiagaraShaderMap::FindId(const FNiagaraShaderMapId & ShaderMapId,EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-0403.md#sym-403000)

Комментарий исходника

```
Finds the shader map for a script.
@param Platform - The platform to lookup for
@return NULL if no cached shader map was found.
```

<a id="sym-403280"></a>

## FNiagaraShaderMap::GetShader

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 494 · function

```
TNiagaraShaderRef<ShaderType> FNiagaraShaderMap::GetShader(int32 PermutationId) const
```

AST · строки 494–494

```
494 Возвращает TNiagaraShaderRef<ShaderType>(GetContent()->GetShader<ShaderType>(PermutationId), *this)
```

<a id="sym-403281"></a>

## FNiagaraShaderMap::GetShader

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 495 · function

```
TNiagaraShaderRef<FShader> FNiagaraShaderMap::GetShader(FShaderType * ShaderType,int32 PermutationId) const
```

AST · строки 495–495

```
495 Возвращает TNiagaraShaderRef<FShader>(GetContent()->GetShader(ShaderType, PermutationId), *this)
```

<a id="sym-403282"></a>

## FNiagaraShaderMap::LoadFromDerivedDataCache

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 504 · prototype

```
void FNiagaraShaderMap::LoadFromDerivedDataCache(const FNiagaraShaderScript * Script,const FNiagaraShaderMapId & ShaderMapId,EShaderPlatform Platform,FNiagaraShaderMapRef & InOutShaderMap)
```

[Разбор связанной реализации](symbols-0404.md#sym-403003)

Комментарий исходника

```
Attempts to load the shader map for the given script from the Derived Data Cache.
If InOutShaderMap is valid, attempts to load the individual missing shaders instead.
```

<a id="sym-403283"></a>

## FNiagaraShaderMap::FNiagaraShaderMap

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 507 · prototype

```
FNiagaraShaderMap::FNiagaraShaderMap()
```

[Разбор связанной реализации](symbols-0404.md#sym-403019)

<a id="sym-403284"></a>

## FNiagaraShaderMap::FNiagaraShaderMap

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 509 · prototype

```
FNiagaraShaderMap::FNiagaraShaderMap(EWorkerThread)
```

[Разбор связанной реализации](symbols-0404.md#sym-403020)

<a id="sym-403285"></a>

## FNiagaraShaderMap::~FNiagaraShaderMap

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 513 · prototype

```
FNiagaraShaderMap::~FNiagaraShaderMap()
```

[Разбор связанной реализации](symbols-0404.md#sym-403021)

Комментарий исходника

```
Destructor.
```

<a id="sym-403286"></a>

## FNiagaraShaderMap::Compile

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 522 · prototype

```
void FNiagaraShaderMap::Compile(FNiagaraShaderScript * Script,const FNiagaraShaderMapId & ShaderMapId,TRefCountPtr<FSharedShaderCompilerEnvironment> CompilationEnvironment,EShaderPlatform Platform,bool bSynchronousCompile,bool bApplyCompletedShaderMapForRendering)
```

[Разбор связанной реализации](symbols-0404.md#sym-403005)

Комментарий исходника

```
Compiles the shaders for a script and caches them in this shader map.
@param script - The script to compile shaders for.
@param ShaderMapId - the set of static parameters to compile for
@param Platform - The platform to compile to
```

<a id="sym-403287"></a>

## FNiagaraShaderMap::CreateCompileJobs

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 537 · prototype

```
void FNiagaraShaderMap::CreateCompileJobs(const FNiagaraShaderType * ShaderType,FStringView FriendlyName,const FNiagaraShaderMapId & ShaderMapId,FStringView SourceSource,TRefCountPtr<FSharedShaderCompilerEnvironment> CompilationEnvironment,TConstArrayView<FSimulationStageMetaData> StageMetaData,int32 PermutationCount,EShaderPlatform Platform,TSharedPtr<FNiagaraShaderScriptParametersMetadata> ShaderParameters,TArray<TRefCountPtr<FShaderCommonCompileJob>> & CompileJobs)
```

[Разбор связанной реализации](symbols-0404.md#sym-403006)

Комментарий исходника

```
Compiles the shaders for a script and caches them in this shader map.
@param script - The script to compile shaders for.
@param ShaderMapId - the set of static parameters to compile for
@param Platform - The platform to compile to
```

<a id="sym-403288"></a>

## FNiagaraShaderMap::ProcessAndFinalizeShaderCompileJob

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 549 · prototype

```
void FNiagaraShaderMap::ProcessAndFinalizeShaderCompileJob(const TRefCountPtr<FShaderCommonCompileJob> & SingleJob)
```

[Разбор связанной реализации](symbols-0404.md#sym-403008)

<a id="sym-403289"></a>

## FNiagaraShaderMap::ProcessCompilationResults

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 552 · prototype

```
bool FNiagaraShaderMap::ProcessCompilationResults(const TArray<FNiagaraShaderScript * > & InScripts,const TArray<TRefCountPtr<class FShaderCommonCompileJob>> & InCompilationResults,int32 & ResultIndex,float & TimeBudget)
```

Комментарий исходника

```
Sorts the incoming compiled jobs into the appropriate mesh shader maps, and finalizes this shader map so that it can be used for rendering.
```

<a id="sym-403290"></a>

## FNiagaraShaderMap::IsComplete

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 559 · prototype

```
bool FNiagaraShaderMap::IsComplete(const FNiagaraShaderScript * Script,bool bSilent)
```

[Разбор связанной реализации](symbols-0404.md#sym-403012)

Комментарий исходника

```
Checks whether the shader map is missing any shader types necessary for the given script.
@param Script - The Niagara Script which is checked.
@return True if the shader map has all of the shader types necessary.
```

<a id="sym-403291"></a>

## FNiagaraShaderMap::TryToAddToExistingCompilationTask

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 567 · prototype

```
bool FNiagaraShaderMap::TryToAddToExistingCompilationTask(FNiagaraShaderScript * Script)
```

[Разбор связанной реализации](symbols-0404.md#sym-403010)

Комментарий исходника

```
Checks to see if the shader map is already being compiled for another script, and if so
adds the specified script to the list to be applied to once the compile finishes.
@param Script - The Niagara Script we also wish to apply the compiled shader map to.
@return True if the shader map was being compiled and we added Script to the list to be applied.
```

<a id="sym-403292"></a>

## FNiagaraShaderMap::GetShaderList

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 571 · prototype

```
void FNiagaraShaderMap::GetShaderList(TMap<FShaderId,TShaderRef<FShader>> & OutShaders) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403013)

Комментарий исходника

```
Builds a list of the shaders in a shader map.
```

<a id="sym-403293"></a>

## FNiagaraShaderMap::GetShaderList

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 572 · prototype

```
void FNiagaraShaderMap::GetShaderList(TMap<FHashedName,TShaderRef<FShader>> & OutShaders) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403014)

<a id="sym-403294"></a>

## FNiagaraShaderMap::GetShaderPipelineList

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 573 · prototype

```
void FNiagaraShaderMap::GetShaderPipelineList(TArray<FShaderPipelineRef> & OutShaderPipelines) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403015)

<a id="sym-403295"></a>

## FNiagaraShaderMap::Register

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 576 · prototype

```
void FNiagaraShaderMap::Register(EShaderPlatform InShaderPlatform)
```

[Разбор связанной реализации](symbols-0404.md#sym-403016)

Комментарий исходника

```
Registers a niagara shader map in the global map so it can be used by Niagara scripts.
```

<a id="sym-403296"></a>

## FNiagaraShaderMap::AddRef

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 579 · prototype

```
void FNiagaraShaderMap::AddRef()
```

[Разбор связанной реализации](symbols-0404.md#sym-403017)

Комментарий исходника

```
Reference counting.
```

<a id="sym-403297"></a>

## FNiagaraShaderMap::Release

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 580 · prototype

```
void FNiagaraShaderMap::Release()
```

[Разбор связанной реализации](symbols-0404.md#sym-403018)

<a id="sym-403298"></a>

## FNiagaraShaderMap::RemovePendingScript

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 586 · prototype

```
bool FNiagaraShaderMap::RemovePendingScript(FNiagaraShaderScript * Script)
```

[Разбор связанной реализации](symbols-0404.md#sym-403024)

Комментарий исходника

```
Removes a Script from NiagaraShaderMapsBeingCompiled. 
@return true if something was actually removed.
```

<a id="sym-403299"></a>

## FNiagaraShaderMap::RemovePendingMap

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 587 · prototype

```
void FNiagaraShaderMap::RemovePendingMap(FNiagaraShaderMap * Map)
```

[Разбор связанной реализации](symbols-0404.md#sym-403025)

<a id="sym-403300"></a>

## FNiagaraShaderMap::GetShaderMapBeingCompiled

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 590 · prototype

```
const FNiagaraShaderMap * FNiagaraShaderMap::GetShaderMapBeingCompiled(const FNiagaraShaderScript * Script)
```

[Разбор связанной реализации](symbols-0404.md#sym-403026)

Комментарий исходника

```
Finds a shader map currently being compiled that was enqueued for the given script.
```

<a id="sym-403301"></a>

## FNiagaraShaderMap::Serialize

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 595 · prototype

```
bool FNiagaraShaderMap::Serialize(FArchive & Ar,bool bInlineShaderResources=true,bool bLoadingCooked=false)
```

[Разбор связанной реализации](symbols-0404.md#sym-403022)

Комментарий исходника

```
Serializes the shader map.
```

<a id="sym-403302"></a>

## FNiagaraShaderMap::Serialize

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 597 · prototype

```
bool FNiagaraShaderMap::Serialize(FShaderSerializeContext & Ctx)
```

[Разбор связанной реализации](symbols-0404.md#sym-403023)

<a id="sym-403303"></a>

## FNiagaraShaderMap::SaveToDerivedDataCache

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 601 · prototype

```
void FNiagaraShaderMap::SaveToDerivedDataCache(const FNiagaraShaderScript * Script)
```

[Разбор связанной реализации](symbols-0404.md#sym-403004)

Комментарий исходника

```
Saves this shader map to the derived data cache.
```

<a id="sym-403304"></a>

## FNiagaraShaderMap::GetShaderMapId

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 605 · function

```
const FNiagaraShaderMapId & FNiagaraShaderMap::GetShaderMapId() const
```

Границы Ctags · строки 605–605

```
605 Возвращает GetContent()->ShaderMapId
```

<a id="sym-403305"></a>

## FNiagaraShaderMap::GetShaderPlatform

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 606 · function

```
EShaderPlatform FNiagaraShaderMap::GetShaderPlatform() const
```

AST · строки 606–606

```
606 Возвращает GetContent()->GetShaderPlatform()
```

<a id="sym-403306"></a>

## FNiagaraShaderMap::GetCompilingId

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 607 · function

```
uint32 FNiagaraShaderMap::GetCompilingId() const
```

AST · строки 607–607

```
607 Возвращает CompilingId
```

<a id="sym-403307"></a>

## FNiagaraShaderMap::IsCompilationFinalized

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 608 · function

```
bool FNiagaraShaderMap::IsCompilationFinalized() const
```

AST · строки 608–608

```
608 Возвращает bCompilationFinalized
```

<a id="sym-403308"></a>

## FNiagaraShaderMap::CompiledSuccessfully

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 609 · function

```
bool FNiagaraShaderMap::CompiledSuccessfully() const
```

AST · строки 609–609

```
609 Возвращает bCompiledSuccessfully
```

<a id="sym-403309"></a>

## FNiagaraShaderMap::IsValid

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 611 · function

```
bool FNiagaraShaderMap::IsValid() const
```

AST · строки 611–614

```
613 Возвращает bCompilationFinalized && bCompiledSuccessfully && !bDeletedThroughDeferredCleanup
```

<a id="sym-403310"></a>

## FNiagaraShaderMap::GetNumRefs

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 618 · function

```
int32 FNiagaraShaderMap::GetNumRefs() const
```

AST · строки 618–618

```
618 Возвращает NumRefs
```

<a id="sym-403311"></a>

## FNiagaraShaderMap::GetCompilingId

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 619 · function

```
uint32 FNiagaraShaderMap::GetCompilingId()
```

AST · строки 619–619

```
619 Возвращает CompilingId
```

<a id="sym-403312"></a>

## FNiagaraShaderMap::GetInFlightShaderMaps

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 622 · function

```
TMap<FNiagaraShaderMapRef,TArray<FNiagaraShaderScript * >> & FNiagaraShaderMap::GetInFlightShaderMaps()
```

Границы Ctags · строки 622–627

```
625 Вызывает check(IsInGameThread())
626 Возвращает NiagaraShaderMapsBeingCompiled
```

<a id="sym-403313"></a>

## FNiagaraShaderMap::SetCompiledSuccessfully

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 629 · function

```
void FNiagaraShaderMap::SetCompiledSuccessfully(bool bSuccess)
```

Выполняет присваивание bCompiledSuccessfully из bSuccess. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 629–629

```
629 Записывает в bCompiledSuccessfully значение bSuccess
```

<a id="sym-403314"></a>

## FNiagaraShaderMap::ProcessCompilationResultsForSingleJob

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 669 · prototype

```
FShader * FNiagaraShaderMap::ProcessCompilationResultsForSingleJob(const TRefCountPtr<class FShaderCommonCompileJob> & SingleJob,uint64 ShaderMapHash)
```

[Разбор связанной реализации](symbols-0404.md#sym-403007)

<a id="sym-403315"></a>

## FNiagaraShaderMap::IsNiagaraShaderComplete

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 671 · prototype

```
bool FNiagaraShaderMap::IsNiagaraShaderComplete(const FNiagaraShaderScript * Script,const FNiagaraShaderType * ShaderType,bool bSilent)
```

[Разбор связанной реализации](symbols-0404.md#sym-403011)

<a id="sym-403316"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 677 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnNiagaraScriptCompilationComplete)
```

Явное объявление · строки 677–677

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNiagaraScriptCompilationComplete). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-403317"></a>

## FNiagaraShaderScript::FNiagaraShaderMapCachedData::FNiagaraShaderMapCachedData

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 686 · function

```
FNiagaraShaderScript::FNiagaraShaderMapCachedData::FNiagaraShaderMapCachedData()
```

AST · строки 686–692

```
688 Записывает в NumPermutations значение 0
689 Записывает в bIsComplete значение 0
690 Записывает в bExternalConstantBufferUsed значение 0
691 Записывает в bViewUniformBufferUsed значение 0
```

<a id="sym-403318"></a>

## FNiagaraShaderScript::FNiagaraShaderScript

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 705 · prototype

```
FNiagaraShaderScript::FNiagaraShaderScript()
```

[Разбор связанной реализации](symbols-0404.md#sym-403071)

Комментарий исходника

```
Minimal initialization constructor.
```

<a id="sym-403319"></a>

## FNiagaraShaderScript::~FNiagaraShaderScript

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 710 · prototype

```
FNiagaraShaderScript::~FNiagaraShaderScript()
```

[Разбор связанной реализации](symbols-0404.md#sym-403072)

Комментарий исходника

```
Destructor
```

<a id="sym-403320"></a>

## FNiagaraShaderScript::CacheShaders

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 715 · prototype

```
bool FNiagaraShaderScript::CacheShaders(bool bApplyCompletedShaderMapForRendering,bool bForceRecompile,bool bSynchronous=false,const ITargetPlatform * TargetPlatform=nullptr)
```

[Разбор связанной реализации](symbols-0404.md#sym-403102)

Комментарий исходника

```
Caches the shaders for this script with no static parameters on the given platform.
```

<a id="sym-403321"></a>

## FNiagaraShaderScript::CacheShaders

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 716 · prototype

```
bool FNiagaraShaderScript::CacheShaders(const FNiagaraShaderMapId & ShaderMapId,bool bApplyCompletedShaderMapForRendering,bool bForceRecompile,bool bSynchronous=false)
```

[Разбор связанной реализации](symbols-0404.md#sym-403103)

<a id="sym-403322"></a>

## FNiagaraShaderScript::GetUsesCompressedAttributes

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 718 · prototype

```
bool FNiagaraShaderScript::GetUsesCompressedAttributes() const
```

[Разбор связанной реализации](symbols-0404.md#sym-403076)

<a id="sym-403323"></a>

## FNiagaraShaderScript::ShouldCache

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 730 · prototype

```
bool FNiagaraShaderScript::ShouldCache(EShaderPlatform Platform,const FShaderType * ShaderType) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403074)

Комментарий исходника

```
Should the shader for this script with the given platform, shader type and vertex
factory type combination be compiled

@param Platform		The platform currently being compiled for
@param ShaderType	Which shader is being compiled
@param VertexFactory	Which vertex factory is being compiled (can be NULL)

@return true if the shader should be compiled
```

<a id="sym-403324"></a>

## FNiagaraShaderScript::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 736 · prototype

```
void FNiagaraShaderScript::ModifyCompilationEnvironment(EShaderPlatform Platform,struct FShaderCompilerEnvironment & OutEnvironment) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403075)

Комментарий исходника

```
Allow Niagara script the opportunity to modify the compilation environment for GPU simulations.
Generally used for data interfaces to inject project defines.
```

<a id="sym-403325"></a>

## FNiagaraShaderScript::SerializeShaderMap

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 739 · prototype

```
void FNiagaraShaderScript::SerializeShaderMap(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0404.md#sym-403088)

Комментарий исходника

```
Serializes the script.
```

<a id="sym-403326"></a>

## FNiagaraShaderScript::ReleaseShaderMap

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 742 · prototype

```
void FNiagaraShaderScript::ReleaseShaderMap()
```

[Разбор связанной реализации](symbols-0404.md#sym-403086)

Комментарий исходника

```
Releases this script's shader map.  Must only be called on scripts not exposed to the rendering thread!
```

<a id="sym-403327"></a>

## FNiagaraShaderScript::GetDependentShaderTypes

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 745 · prototype

```
void FNiagaraShaderScript::GetDependentShaderTypes(EShaderPlatform Platform,TArray<FShaderType * > & OutShaderTypes) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403083)

<a id="sym-403328"></a>

## FNiagaraShaderScript::GetShaderMapId

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 747 · prototype

```
void FNiagaraShaderScript::GetShaderMapId(EShaderPlatform Platform,const ITargetPlatform * TargetPlatform,FNiagaraShaderMapId & OutId) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403084)

<a id="sym-403329"></a>

## FNiagaraShaderScript::Invalidate

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 750 · prototype

```
void FNiagaraShaderScript::Invalidate()
```

[Разбор связанной реализации](symbols-0404.md#sym-403080)

<a id="sym-403330"></a>

## FNiagaraShaderScript::IsPersistent

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 755 · function

```
bool FNiagaraShaderScript::IsPersistent() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 755–755

```
755 Возвращает true
```

<a id="sym-403331"></a>

## FNiagaraShaderScript::NotifyCompilationFinished

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 761 · prototype

```
void FNiagaraShaderScript::NotifyCompilationFinished()
```

[Разбор связанной реализации](symbols-0404.md#sym-403077)

Комментарий исходника

```
Called when compilation finishes, after the GameThreadShaderMap is set and the render command to set the RenderThreadShaderMap is queued
```

<a id="sym-403332"></a>

## FNiagaraShaderScript::CancelCompilation

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 766 · prototype

```
void FNiagaraShaderScript::CancelCompilation()
```

[Разбор связанной реализации](symbols-0404.md#sym-403078)

Комментарий исходника

```
Cancels all outstanding compilation jobs
```

<a id="sym-403333"></a>

## FNiagaraShaderScript::FinishCompilation

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 771 · prototype

```
void FNiagaraShaderScript::FinishCompilation()
```

[Разбор связанной реализации](symbols-0404.md#sym-403105)

Комментарий исходника

```
Blocks until compilation has completed. Returns immediately if a compilation is not outstanding.
```

<a id="sym-403334"></a>

## FNiagaraShaderScript::IsCompilationFinished

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 779 · prototype

```
bool FNiagaraShaderScript::IsCompilationFinished() const
```

[Разбор связанной реализации](symbols-0404.md#sym-403094)

Комментарий исходника

```
Checks if the compilation for this shader is finished

@return returns true if compilation is complete false otherwise
```

<a id="sym-403335"></a>

## FNiagaraShaderScript::GetCompileErrors

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 783 · function

```
const TArray<FString> & FNiagaraShaderScript::GetCompileErrors() const
```

Границы Ctags · строки 783–783

```
783 Возвращает CompileErrors
```

<a id="sym-403336"></a>

## FNiagaraShaderScript::SetCompileErrors

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 784 · function

```
void FNiagaraShaderScript::SetCompileErrors(const TArray<FString> & InCompileErrors)
```

Выполняет присваивание CompileErrors из InCompileErrors. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 784–784

```
784 Записывает в CompileErrors значение InCompileErrors
```

<a id="sym-403337"></a>

## FNiagaraShaderScript::GetFeatureLevel

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 787 · function

```
ERHIFeatureLevel::Type FNiagaraShaderScript::GetFeatureLevel() const
```

AST · строки 787–787

```
787 Возвращает FeatureLevel
```

<a id="sym-403338"></a>

## FNiagaraShaderScript::GetShaderPlatform

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 788 · function

```
EShaderPlatform FNiagaraShaderScript::GetShaderPlatform() const
```

AST · строки 788–788

```
788 Возвращает ShaderPlatform
```

<a id="sym-403339"></a>

## FNiagaraShaderScript::GetGameThreadShaderMap

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 790 · function

```
class:FNiagaraShaderMap * FNiagaraShaderScript::GetGameThreadShaderMap() const
```

AST · строки 790–794

```
792 Вызывает checkSlow(IsInGameThread() || IsInAsyncLoadingThread() || IsInParallelLoadingThread())
793 Возвращает GameThreadShaderMap
```

<a id="sym-403340"></a>

## FNiagaraShaderScript::SetGameThreadShaderMap

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 797 · function

```
void FNiagaraShaderScript::SetGameThreadShaderMap(FNiagaraShaderMap * InShaderMap)
```

AST · строки 797–805

```
799 Вызывает checkSlow(IsInGameThread() || IsInAsyncLoadingThread() || IsInParallelLoadingThread())
800 Записывает в GameThreadShaderMap значение InShaderMap
801 Если (LIKELY(GameThreadShaderMap))
803   Вызывает GameThreadShaderMap->GetResource()->SetOwnerName(GetOwnerFName())
```

<a id="sym-403341"></a>

## FNiagaraShaderScript::SetRenderingThreadShaderMap

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 808 · prototype

```
void FNiagaraShaderScript::SetRenderingThreadShaderMap(FNiagaraShaderMap * InShaderMap)
```

[Разбор связанной реализации](symbols-0404.md#sym-403093)

Комментарий исходника

```
Note: SetGameThreadShaderMap must also be called with the same value, but from the game thread.
```

<a id="sym-403342"></a>

## FNiagaraShaderScript::SetRenderThreadCachedData

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 809 · prototype

```
void FNiagaraShaderScript::SetRenderThreadCachedData(const FNiagaraShaderMapCachedData & CachedData)
```

[Разбор связанной реализации](symbols-0404.md#sym-403095)

<a id="sym-403343"></a>

## FNiagaraShaderScript::QueueForRelease

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 811 · prototype

```
bool FNiagaraShaderScript::QueueForRelease(FThreadSafeBool & Fence)
```

[Разбор связанной реализации](symbols-0404.md#sym-403096)

<a id="sym-403344"></a>

## FNiagaraShaderScript::AddCompileId

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 814 · function

```
void FNiagaraShaderScript::AddCompileId(uint32 Id)
```

AST · строки 814–818

```
816 Вызывает check(IsInGameThread())
817 Вызывает OutstandingCompileShaderMapIds.Add(Id)
```

<a id="sym-403345"></a>

## FNiagaraShaderScript::SetShaderMap

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 821 · function

```
void FNiagaraShaderScript::SetShaderMap(FNiagaraShaderMap * InShaderMap)
```

AST · строки 821–831

```
823 Вызывает checkSlow(IsInGameThread() || IsInAsyncLoadingThread() || IsInParallelLoadingThread())
824 Записывает в GameThreadShaderMap значение InShaderMap
825 Если (LIKELY(GameThreadShaderMap))
827   Вызывает GameThreadShaderMap->GetResource()->SetOwnerName(GetOwnerFName())
829 Записывает в bLoadedCookedShaderMapId значение true
830 Записывает в CookedShaderMapId значение InShaderMap->GetShaderMapId()
```

<a id="sym-403346"></a>

## FNiagaraShaderScript::RemoveOutstandingCompileId

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 834 · prototype

```
void FNiagaraShaderScript::RemoveOutstandingCompileId(const int32 OldOutstandingCompileShaderMapId)
```

[Разбор связанной реализации](symbols-0404.md#sym-403079)

<a id="sym-403347"></a>

## FNiagaraShaderScript::AddReferencedObjects

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 837 · prototype

```
void FNiagaraShaderScript::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0404.md#sym-403085)

<a id="sym-403348"></a>

## FNiagaraShaderScript::GetScriptHLSLSource

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 846 · function

```
bool FNiagaraShaderScript::GetScriptHLSLSource(FString & OutSource) const
```

AST · строки 846–850

```
848 Записывает в OutSource значение HlslOutput
849 Возвращает true
```

<a id="sym-403349"></a>

## FNiagaraShaderScript::SetHlslOutput

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 852 · function

```
void FNiagaraShaderScript::SetHlslOutput(const FString & InHlslOutput)
```

Выполняет присваивание HlslOutput из InHlslOutput. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 852–852

```
852 Записывает в HlslOutput значение InHlslOutput
```

<a id="sym-403350"></a>

## FNiagaraShaderScript::SetSourceName

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 853 · function

```
void FNiagaraShaderScript::SetSourceName(FString InSourceName)
```

Выполняет присваивание SourceName из InSourceName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 853–853

```
853 Записывает в SourceName значение InSourceName
```

<a id="sym-403351"></a>

## FNiagaraShaderScript::SaveShaderStableKeys

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 856 · prototype

```
void FNiagaraShaderScript::SaveShaderStableKeys(EShaderPlatform TargetShaderPlatform,struct FStableShaderKeyAndValue & SaveKeyVal)
```

[Разбор связанной реализации](symbols-0404.md#sym-403090)

Комментарий исходника

```
Save "stable" shader for identifying the shader in the recorded PSO cache.
```

<a id="sym-403352"></a>

## FNiagaraShaderScript::GetFriendlyName

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 859 · function

```
const FString & FNiagaraShaderScript::GetFriendlyName() const
```

Границы Ctags · строки 859–859

```
859 Возвращает FriendlyName
```

<a id="sym-403353"></a>

## FNiagaraShaderScript::SetScript

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 861 · prototype

```
void FNiagaraShaderScript::SetScript(UNiagaraScriptBase * InScript,ERHIFeatureLevel::Type InFeatureLevel,EShaderPlatform InShaderPlatform,const FGuid & InCompilerVersion,const TArray<FString> & InAdditionalDefines,const TArray<FString> & InAdditionalVariables,const FNiagaraCompileHash & InBaseCompileHash,const TArray<FNiagaraCompileHash> & InReferencedCompileHashes,bool bInUsesRapidIterationParams,FString InFriendlyName)
```

[Разбор связанной реализации](symbols-0404.md#sym-403091)

<a id="sym-403354"></a>

## FNiagaraShaderScript::MatchesScript

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 866 · prototype

```
bool FNiagaraShaderScript::MatchesScript(ERHIFeatureLevel::Type InFeatureLevel,EShaderPlatform InShaderPlatform,const FNiagaraVMExecutableDataId & ScriptId) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403092)

<a id="sym-403355"></a>

## FNiagaraShaderScript::GetBaseVMScript

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 869 · function

```
UNiagaraScriptBase * FNiagaraShaderScript::GetBaseVMScript()
```

AST · строки 869–869

```
869 Возвращает BaseVMScript
```

<a id="sym-403356"></a>

## FNiagaraShaderScript::GetBaseVMScript

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 870 · function

```
const UNiagaraScriptBase * FNiagaraShaderScript::GetBaseVMScript() const
```

AST · строки 870–870

```
870 Возвращает BaseVMScript
```

<a id="sym-403357"></a>

## FNiagaraShaderScript::GetOwnerFName

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 872 · prototype

```
FName FNiagaraShaderScript::GetOwnerFName() const
```

[Разбор связанной реализации](symbols-0404.md#sym-403089)

Комментарий исходника

```
Returns owner name for tracking
```

<a id="sym-403358"></a>

## FNiagaraShaderScript::GetShader

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 874 · prototype

```
FNiagaraShaderRef FNiagaraShaderScript::GetShader(int32 PermutationId) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403108)

<a id="sym-403359"></a>

## FNiagaraShaderScript::GetShaderGameThread

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 875 · prototype

```
FNiagaraShaderRef FNiagaraShaderScript::GetShaderGameThread(int32 PermutationId) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403109)

<a id="sym-403360"></a>

## FNiagaraShaderScript::BuildScriptParametersMetadata

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 877 · prototype

```
void FNiagaraShaderScript::BuildScriptParametersMetadata(const FNiagaraShaderScriptParametersMetadata & ScriptParametersMetadata)
```

[Разбор связанной реализации](symbols-0404.md#sym-403106)

<a id="sym-403361"></a>

## FNiagaraShaderScript::GetScriptParametersMetadata

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 878 · function

```
TSharedRef<FNiagaraShaderScriptParametersMetadata> FNiagaraShaderScript::GetScriptParametersMetadata() const
```

AST · строки 878–878

```
878 Вызывает check(ScriptParametersMetadata.IsValid())
878 Возвращает ScriptParametersMetadata.ToSharedRef()
```

<a id="sym-403362"></a>

## FNiagaraShaderScript::GetScriptParametersMetadata_RT

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 879 · function

```
const FNiagaraShaderScriptParametersMetadata & FNiagaraShaderScript::GetScriptParametersMetadata_RT() const
```

Границы Ctags · строки 879–879

```
879 Вызывает check(ScriptParametersMetadata_RT.IsValid())
879 Возвращает *ScriptParametersMetadata_RT.Get()
```

<a id="sym-403363"></a>

## FNiagaraShaderScript::OnCompilationComplete

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 881 · function

```
FOnNiagaraScriptCompilationComplete & FNiagaraShaderScript::OnCompilationComplete()
```

Границы Ctags · строки 881–884

```
883 Возвращает OnCompilationCompleteDelegate
```

<a id="sym-403364"></a>

## FNiagaraShaderScript::IsSame

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 886 · prototype

```
bool FNiagaraShaderScript::IsSame(const FNiagaraShaderMapId & InId) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403081)

<a id="sym-403365"></a>

## FNiagaraShaderScript::GetNumPermutations

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 888 · function

```
int32 FNiagaraShaderScript::GetNumPermutations() const
```

AST · строки 888–888

```
888 Возвращает NumPermutations
```

<a id="sym-403366"></a>

## FNiagaraShaderScript::IsShaderMapComplete

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 890 · prototype

```
bool FNiagaraShaderScript::IsShaderMapComplete() const
```

[Разбор связанной реализации](symbols-0404.md#sym-403082)

<a id="sym-403367"></a>

## FNiagaraShaderScript::IsShaderMapComplete_RenderThread

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 892 · function

```
bool FNiagaraShaderScript::IsShaderMapComplete_RenderThread() const
```

AST · строки 892–892

```
892 Вызывает check(IsInRenderingThread())
892 Возвращает CachedData_RenderThread.bIsComplete != 0
```

<a id="sym-403368"></a>

## FNiagaraShaderScript::GetNumPermutations_RenderThread

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 893 · function

```
int32 FNiagaraShaderScript::GetNumPermutations_RenderThread() const
```

AST · строки 893–893

```
893 Вызывает check(IsInRenderingThread())
893 Возвращает CachedData_RenderThread.NumPermutations
```

<a id="sym-403369"></a>

## FNiagaraShaderScript::IsExternalConstantBufferUsed_RenderThread

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 894 · function

```
bool FNiagaraShaderScript::IsExternalConstantBufferUsed_RenderThread(int32 Index) const
```

AST · строки 894–894

```
894 Возвращает (CachedData_RenderThread.bExternalConstantBufferUsed & (1 << Index)) != 0
```

<a id="sym-403370"></a>

## FNiagaraShaderScript::IsViewUniformBufferUsed_RenderThread

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 895 · function

```
bool FNiagaraShaderScript::IsViewUniformBufferUsed_RenderThread() const
```

Результат определяет оператор != для левого операнда CachedData_RenderThread.bViewUniformBufferUsed и правого операнда 0.

AST · строки 895–895

```
895 Возвращает CachedData_RenderThread.bViewUniformBufferUsed != 0
```

<a id="sym-403371"></a>

## FNiagaraShaderScript::GetBaseCompileHash

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 897 · function

```
FNiagaraCompileHash FNiagaraShaderScript::GetBaseCompileHash() const
```

AST · строки 897–897

```
897 Возвращает BaseCompileHash
```

<a id="sym-403372"></a>

## FNiagaraShaderScript::GetShaderMapIDsWithUnfinishedCompilation

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 904 · prototype

```
void FNiagaraShaderScript::GetShaderMapIDsWithUnfinishedCompilation(TArray<int32> & ShaderMapIds)
```

[Разбор связанной реализации](symbols-0404.md#sym-403110)

Комментарий исходника

```
Fills the passed array with IDs of shader maps unfinished compilation jobs.
```

<a id="sym-403373"></a>

## FNiagaraShaderScript::SetFeatureLevel

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 907 · function

```
void FNiagaraShaderScript::SetFeatureLevel(ERHIFeatureLevel::Type InFeatureLevel)
```

Выполняет присваивание FeatureLevel из InFeatureLevel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 907–910

```
909 Записывает в FeatureLevel значение InFeatureLevel
```

<a id="sym-403374"></a>

## FNiagaraShaderScript::UpdateCachedData_All

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 912 · prototype

```
void FNiagaraShaderScript::UpdateCachedData_All()
```

[Разбор связанной реализации](symbols-0404.md#sym-403098)

<a id="sym-403375"></a>

## FNiagaraShaderScript::UpdateCachedData_PreCompile

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 913 · prototype

```
void FNiagaraShaderScript::UpdateCachedData_PreCompile()
```

[Разбор связанной реализации](symbols-0404.md#sym-403099)

<a id="sym-403376"></a>

## FNiagaraShaderScript::UpdateCachedData_PostCompile

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 914 · prototype

```
void FNiagaraShaderScript::UpdateCachedData_PostCompile(bool bCalledFromSerialize=false)
```

[Разбор связанной реализации](symbols-0404.md#sym-403100)

<a id="sym-403377"></a>

## FNiagaraShaderScript::BeginCompileShaderMap

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 988 · prototype

```
bool FNiagaraShaderScript::BeginCompileShaderMap(const FNiagaraShaderMapId & ShaderMapId,TRefCountPtr<class FNiagaraShaderMap> & OutShaderMap,bool bApplyCompletedShaderMapForRendering,bool bSynchronous=false)
```

Комментарий исходника

```
Compiles this script for Platform, storing the result in OutShaderMap if the compile was synchronous
```

<a id="sym-403378"></a>

## FNiagaraShaderScript::SetupShaderCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 995 · prototype

```
void FNiagaraShaderScript::SetupShaderCompilationEnvironment(EShaderPlatform Platform,FShaderCompilerEnvironment & OutEnvironment) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403073)

Комментарий исходника

```
Populates OutEnvironment with defines needed to compile shaders for this script.
```

<a id="sym-403379"></a>

## FNiagaraCVarUtilities::GetCompileEventSeverityForFailIfNotSet

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 1013 · prototype

```
FNiagaraCompileEventSeverity FNiagaraCVarUtilities::GetCompileEventSeverityForFailIfNotSet()
```

[Разбор связанной реализации](symbols-0404.md#sym-403112)

<a id="sym-403380"></a>

## FNiagaraCVarUtilities::GetShouldEmitMessagesForFailIfNotSet

Plugins/FX/Niagara/Source/NiagaraShader/Public/NiagaraShared.h, строка 1014 · prototype

```
bool FNiagaraCVarUtilities::GetShouldEmitMessagesForFailIfNotSet()
```

[Разбор связанной реализации](symbols-0404.md#sym-403113)

<a id="sym-403381"></a>

## FNiagaraVertexFactoryExportCS::FNiagaraVertexFactoryExportCS

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Internal/NiagaraVertexFactoryExport.h, строка 18 · prototype

```
FNiagaraVertexFactoryExportCS::FNiagaraVertexFactoryExportCS(const FMeshMaterialShaderType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-0404.md#sym-403482)

<a id="sym-403382"></a>

## FNiagaraVertexFactoryExportCS::FNiagaraVertexFactoryExportCS

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Internal/NiagaraVertexFactoryExport.h, строка 19 · prototype

```
FNiagaraVertexFactoryExportCS::FNiagaraVertexFactoryExportCS()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-403383"></a>

## FNiagaraVertexFactoryExportCS::IsEnabled

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Internal/NiagaraVertexFactoryExport.h, строка 21 · prototype

```
bool FNiagaraVertexFactoryExportCS::IsEnabled()
```

Реализация для этой записи пока не установлена.

<a id="sym-403384"></a>

## FNiagaraVertexFactoryExportCS::SupportsVertexFactoryType

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Internal/NiagaraVertexFactoryExport.h, строка 22 · prototype

```
bool FNiagaraVertexFactoryExportCS::SupportsVertexFactoryType(const FVertexFactoryType * VertexFactory)
```

[Разбор связанной реализации](symbols-0404.md#sym-403483)

<a id="sym-403385"></a>

## FNiagaraVertexFactoryExportCS::ShouldCompilePermutation

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Internal/NiagaraVertexFactoryExport.h, строка 24 · prototype

```
bool FNiagaraVertexFactoryExportCS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-0404.md#sym-403484)

<a id="sym-403386"></a>

## FNiagaraVertexFactoryExportCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Internal/NiagaraVertexFactoryExport.h, строка 25 · prototype

```
void FNiagaraVertexFactoryExportCS::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0404.md#sym-403485)

<a id="sym-403387"></a>

## FNiagaraVertexFactoryExportCS::GetShaderBindings

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Internal/NiagaraVertexFactoryExport.h, строка 27 · function

```
void FNiagaraVertexFactoryExportCS::GetShaderBindings(const FScene * Scene,ERHIFeatureLevel::Type FeatureLevel,const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material,const FMeshMaterialShaderElementData & ShaderElementData,FMeshDrawSingleShaderBindings & ShaderBindings) const
```

Передаёт управление FMeshMaterialShader::GetShaderBindings с аргументами Scene, FeatureLevel, PrimitiveSceneProxy, MaterialRenderProxy, Material, ShaderElementData, ShaderBindings. Сам вызов записан как отдельная инструкция.

AST · строки 27–37

```
36 Вызывает FMeshMaterialShader::GetShaderBindings(Scene, FeatureLevel, PrimitiveSceneProxy, MaterialRenderProxy, Material, ShaderElementData, ShaderBindings)
```

<a id="sym-403388"></a>

## FNiagaraVertexFactoryExportCS::GetElementShaderBindings

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Internal/NiagaraVertexFactoryExport.h, строка 39 · function

```
void FNiagaraVertexFactoryExportCS::GetElementShaderBindings(const FShaderMapPointerTable & PointerTable,const FScene * Scene,const FSceneView * ViewIfDynamicMeshCommand,const FVertexFactory * VertexFactory,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FMeshBatch & MeshBatch,const FMeshBatchElement & BatchElement,const FMeshMaterialShaderElementData & ShaderElementData,FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

Передаёт управление FMeshMaterialShader::GetElementShaderBindings с аргументами PointerTable, Scene, ViewIfDynamicMeshCommand, VertexFactory, InputStreamType, FeatureLevel, PrimitiveSceneProxy, MeshBatch, BatchElement, ShaderElementData, ShaderBindings, VertexStreams. Сам вызов записан как отдельная инструкция.

AST · строки 39–54

```
53 Вызывает FMeshMaterialShader::GetElementShaderBindings(PointerTable, Scene, ViewIfDynamicMeshCommand, VertexFactory, InputStreamType, FeatureLevel, PrimitiveSceneProxy, MeshBatch, BatchElement, ShaderElementData, ShaderBindings, VertexStreams)
```

<a id="sym-403389"></a>

## FNiagaraVertexFactoryExportCS::LAYOUT_FIELD

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Internal/NiagaraVertexFactoryExport.h, строка 56 · prototype

```
FNiagaraVertexFactoryExportCS::LAYOUT_FIELD(FShaderParameter,IsIndirectDraw)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-403390"></a>

## FNiagaraVertexFactoryExportCS::LAYOUT_FIELD

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Internal/NiagaraVertexFactoryExport.h, строка 57 · prototype

```
FNiagaraVertexFactoryExportCS::LAYOUT_FIELD(FShaderParameter,NumInstances)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-403391"></a>

## FNiagaraVertexFactoryExportCS::LAYOUT_FIELD

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Internal/NiagaraVertexFactoryExport.h, строка 58 · prototype

```
FNiagaraVertexFactoryExportCS::LAYOUT_FIELD(FShaderParameter,NumVerticesPerInstance)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-403392"></a>

## FNiagaraVertexFactoryExportCS::LAYOUT_FIELD

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Internal/NiagaraVertexFactoryExport.h, строка 59 · prototype

```
FNiagaraVertexFactoryExportCS::LAYOUT_FIELD(FShaderParameter,bApplyWPO)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-403393"></a>

## FNiagaraVertexFactoryExportCS::LAYOUT_FIELD

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Internal/NiagaraVertexFactoryExport.h, строка 60 · prototype

```
FNiagaraVertexFactoryExportCS::LAYOUT_FIELD(FShaderParameter,bWorldSpace)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-403394"></a>

## FNiagaraVertexFactoryExportCS::LAYOUT_FIELD

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Internal/NiagaraVertexFactoryExport.h, строка 61 · prototype

```
FNiagaraVertexFactoryExportCS::LAYOUT_FIELD(FShaderParameter,SectionInfoOutputOffset)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-403395"></a>

## FNiagaraVertexFactoryExportCS::LAYOUT_FIELD

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Internal/NiagaraVertexFactoryExport.h, строка 63 · prototype

```
FNiagaraVertexFactoryExportCS::LAYOUT_FIELD(FShaderParameter,VertexStride)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-403396"></a>

## FNiagaraVertexFactoryExportCS::LAYOUT_FIELD

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Internal/NiagaraVertexFactoryExport.h, строка 64 · prototype

```
FNiagaraVertexFactoryExportCS::LAYOUT_FIELD(FShaderParameter,VertexPositionOffset)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-403397"></a>

## FNiagaraVertexFactoryExportCS::LAYOUT_FIELD

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Internal/NiagaraVertexFactoryExport.h, строка 65 · prototype

```
FNiagaraVertexFactoryExportCS::LAYOUT_FIELD(FShaderParameter,VertexColorOffset)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-403398"></a>

## FNiagaraVertexFactoryExportCS::LAYOUT_FIELD

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Internal/NiagaraVertexFactoryExport.h, строка 66 · prototype

```
FNiagaraVertexFactoryExportCS::LAYOUT_FIELD(FShaderParameter,VertexTangentBasisOffset)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-403399"></a>

## FNiagaraVertexFactoryExportCS::LAYOUT_FIELD

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Internal/NiagaraVertexFactoryExport.h, строка 67 · prototype

```
FNiagaraVertexFactoryExportCS::LAYOUT_FIELD(FShaderParameter,VertexTexCoordOffset)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-403400"></a>

## FNiagaraVertexFactoryExportCS::LAYOUT_FIELD

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Internal/NiagaraVertexFactoryExport.h, строка 68 · prototype

```
FNiagaraVertexFactoryExportCS::LAYOUT_FIELD(FShaderParameter,VertexTexCoordNum)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-403401"></a>

## FNiagaraVertexFactoryExportCS::LAYOUT_FIELD

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Internal/NiagaraVertexFactoryExport.h, строка 69 · prototype

```
FNiagaraVertexFactoryExportCS::LAYOUT_FIELD(FShaderParameter,VertexTexCoordBindings)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-403402"></a>

## FNiagaraVertexFactoryExportCS::LAYOUT_FIELD

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Internal/NiagaraVertexFactoryExport.h, строка 70 · prototype

```
FNiagaraVertexFactoryExportCS::LAYOUT_FIELD(FShaderParameter,VertexOutputOffset)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-403403"></a>

## FNiagaraVertexFactoryExportCS::LAYOUT_FIELD

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Internal/NiagaraVertexFactoryExport.h, строка 71 · prototype

```
FNiagaraVertexFactoryExportCS::LAYOUT_FIELD(FShaderResourceParameter,RWVertexData)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-403404"></a>

## FNiagaraCutoutVertexBuffer::FNiagaraCutoutVertexBuffer

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraCutoutVertexBuffer.cpp, строка 11 · function

```
FNiagaraCutoutVertexBuffer::FNiagaraCutoutVertexBuffer(int32 ZeroInitCount)
```

AST · строки 11–17

```
13 Если (ZeroInitCount > 0)
15   Вызывает Data.AddZeroed(ZeroInitCount)
```

<a id="sym-403405"></a>

## FNiagaraCutoutVertexBuffer::InitRHI

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraCutoutVertexBuffer.cpp, строка 19 · function

```
void FNiagaraCutoutVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 19–42

```
21 Если (Data.Num())
24   Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex<FVector2f>(TEXT("FNiagaraCutoutVertexBuffer"), Data.Num()) .AddUsage(EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource) .SetInitialState(ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVMask) .SetInitActionInitializer();
30   Объявляет — TRHIBufferInitializer<FVector2f> Initializer = RHICmdList.CreateBufferInitializer(CreateDesc);
31   Вызывает Initializer.WriteArray(MakeConstArrayView(Data))
33   Записывает в VertexBufferRHI значение Initializer.Finalize()
34   Записывает в VertexBufferSRV значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_G32R32F))
40   Вызывает Data.Empty()
```

<a id="sym-403406"></a>

## FNiagaraCutoutVertexBuffer::ReleaseRHI

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraCutoutVertexBuffer.cpp, строка 44 · function

```
void FNiagaraCutoutVertexBuffer::ReleaseRHI()
```

AST · строки 44–48

```
46 Вызывает VertexBufferSRV.SafeRelease()
47 Вызывает FVertexBuffer::ReleaseRHI()
```

<a id="sym-403407"></a>

## FNiagaraDispatchIndirectArgsGenCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraDispatchIndirect.cpp, строка 7 · function

```
void FNiagaraDispatchIndirectArgsGenCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 7–11

```
9 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
10 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_COUNT"), ThreadCount)
```

<a id="sym-403408"></a>

## FNiagaraDrawIndirectArgsGenCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraDrawIndirect.cpp, строка 15 · function

```
void FNiagaraDrawIndirectArgsGenCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 15–22

```
17 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
18 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_COUNT"), NIAGARA_DRAW_INDIRECT_ARGS_GEN_THREAD_COUNT)
19 Вызывает OutEnvironment.SetDefine(TEXT("NIAGARA_DRAW_INDIRECT_ARGS_SIZE"), NIAGARA_DRAW_INDIRECT_ARGS_SIZE)
20 Вызывает OutEnvironment.SetDefine(TEXT("NIAGARA_DRAW_INDIRECT_TASK_INFO_SIZE"), NIAGARA_DRAW_INDIRECT_TASK_INFO_SIZE)
21 Вызывает OutEnvironment.SetDefine(TEXT("NIAGARA_INIT_INSTANCE_COUNT_TASK_INFO_SIZE"), NIAGARA_INIT_INSTANCE_COUNT_TASK_INFO_SIZE)
```

<a id="sym-403409"></a>

## FNiagaraDrawIndirectResetCountsCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraDrawIndirect.cpp, строка 24 · function

```
void FNiagaraDrawIndirectResetCountsCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 24–31

```
26 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
27 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_COUNT"), NIAGARA_DRAW_INDIRECT_ARGS_GEN_THREAD_COUNT)
28 Вызывает OutEnvironment.SetDefine(TEXT("NIAGARA_DRAW_INDIRECT_ARGS_SIZE"), NIAGARA_DRAW_INDIRECT_ARGS_SIZE)
29 Вызывает OutEnvironment.SetDefine(TEXT("NIAGARA_DRAW_INDIRECT_TASK_INFO_SIZE"), NIAGARA_DRAW_INDIRECT_TASK_INFO_SIZE)
30 Вызывает OutEnvironment.SetDefine(TEXT("NIAGARA_INIT_INSTANCE_COUNT_TASK_INFO_SIZE"), NIAGARA_INIT_INSTANCE_COUNT_TASK_INFO_SIZE)
```

<a id="sym-403410"></a>

## FNiagaraInstanceCountsInitCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraDrawIndirect.cpp, строка 33 · function

```
void FNiagaraInstanceCountsInitCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 33–40

```
35 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
36 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_COUNT"), NIAGARA_DRAW_INDIRECT_ARGS_GEN_THREAD_COUNT)
37 Вызывает OutEnvironment.SetDefine(TEXT("NIAGARA_DRAW_INDIRECT_ARGS_SIZE"), NIAGARA_DRAW_INDIRECT_ARGS_SIZE)
38 Вызывает OutEnvironment.SetDefine(TEXT("NIAGARA_DRAW_INDIRECT_TASK_INFO_SIZE"), NIAGARA_DRAW_INDIRECT_TASK_INFO_SIZE)
39 Вызывает OutEnvironment.SetDefine(TEXT("NIAGARA_INIT_INSTANCE_COUNT_TASK_INFO_SIZE"), NIAGARA_INIT_INSTANCE_COUNT_TASK_INFO_SIZE)
```

<a id="sym-403411"></a>

## FNiagaraGPURayTracingTransformsCS::ShouldCompilePermutation

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraGPURayTracingTransformsShader.cpp, строка 17 · function

```
bool FNiagaraGPURayTracingTransformsCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 17–20

```
19 Возвращает IsRayTracingEnabledForProject(Parameters.Platform) && RHISupportsRayTracing(Parameters.Platform) && !IsMobilePlatform(Parameters.Platform)
```

<a id="sym-403412"></a>

## FNiagaraGPURayTracingTransformsCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraGPURayTracingTransformsShader.cpp, строка 22 · function

```
void FNiagaraGPURayTracingTransformsCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 22–26

```
24 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
25 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), ThreadGroupSize)
```

<a id="sym-403413"></a>

## FNiagaraMeshVertexFactoryShaderParametersVS::DECLARE_TYPE_LAYOUT

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraMeshVertexFactory.cpp, строка 25 · prototype

```
FNiagaraMeshVertexFactoryShaderParametersVS::DECLARE_TYPE_LAYOUT(FNiagaraMeshVertexFactoryShaderParametersVS,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-403414"></a>

## FNiagaraMeshVertexFactoryShaderParametersVS::Bind

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraMeshVertexFactory.cpp, строка 27 · function

```
void FNiagaraMeshVertexFactoryShaderParametersVS::Bind(const FShaderParameterMap & ParameterMap)
```

Передаёт управление FNiagaraVertexFactoryShaderParametersBase::Bind с аргументами ParameterMap. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает FNiagaraVertexFactoryShaderParametersBase::Bind(ParameterMap)
```

<a id="sym-403415"></a>

## FNiagaraMeshVertexFactoryShaderParametersVS::GetElementShaderBindings

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraMeshVertexFactory.cpp, строка 32 · function

```
void FNiagaraMeshVertexFactoryShaderParametersVS::GetElementShaderBindings(const FSceneInterface * Scene,const FSceneView * View,const FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FVertexFactory * VertexFactory,const FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

AST · строки 32–47

```
43 Вызывает FNiagaraVertexFactoryShaderParametersBase::GetElementShaderBindings(Scene, View, Shader, InputStreamType, FeatureLevel, VertexFactory, BatchElement, ShaderBindings, VertexStreams)
45 Объявляет — const FNiagaraMeshVertexFactory* NiagaraMeshVF = static_cast<const FNiagaraMeshVertexFactory*>(VertexFactory);
46 Вызывает ShaderBindings.Add(Shader->GetUniformBufferParameter<FNiagaraMeshUniformParameters>(), NiagaraMeshVF->GetUniformBuffer())
```

<a id="sym-403416"></a>

## IMPLEMENT_TYPE_LAYOUT

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraMeshVertexFactory.cpp, строка 50 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FNiagaraMeshVertexFactoryShaderParametersVS)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-403417"></a>

## FNiagaraMeshVertexFactoryShaderParametersPS::DECLARE_TYPE_LAYOUT

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraMeshVertexFactory.cpp, строка 54 · prototype

```
FNiagaraMeshVertexFactoryShaderParametersPS::DECLARE_TYPE_LAYOUT(FNiagaraMeshVertexFactoryShaderParametersPS,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-403418"></a>

## FNiagaraMeshVertexFactoryShaderParametersPS::GetElementShaderBindings

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraMeshVertexFactory.cpp, строка 56 · function

```
void FNiagaraMeshVertexFactoryShaderParametersPS::GetElementShaderBindings(const FSceneInterface * Scene,const FSceneView * View,const FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FVertexFactory * VertexFactory,const FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

AST · строки 56–71

```
67 Вызывает FNiagaraVertexFactoryShaderParametersBase::GetElementShaderBindings(Scene, View, Shader, InputStreamType, FeatureLevel, VertexFactory, BatchElement, ShaderBindings, VertexStreams)
69 Объявляет — const FNiagaraMeshVertexFactory* NiagaraMeshVF = static_cast<const FNiagaraMeshVertexFactory*>(VertexFactory);
70 Вызывает ShaderBindings.Add(Shader->GetUniformBufferParameter<FNiagaraMeshUniformParameters>(), NiagaraMeshVF->GetUniformBuffer())
```

<a id="sym-403419"></a>

## FNiagaraMeshVertexFactory::IsGPUSceneEnabled

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraMeshVertexFactory.cpp, строка 75 · function

```
bool FNiagaraMeshVertexFactory::IsGPUSceneEnabled(const FStaticShaderPlatform Platform,const FStaticFeatureLevel FeatureLevel)
```

AST · строки 75–86

```
77 Ветка препроцессора — #if NIAGARA_ENABLE_GPU_SCENE_MESHES
78   Если (FeatureLevel == ERHIFeatureLevel::ES3_1)
80     Возвращает false
82   Возвращает UseGPUScene(Platform)
83   Ветка препроцессора — #else
84     Возвращает false
```

<a id="sym-403420"></a>

## IMPLEMENT_TYPE_LAYOUT

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraMeshVertexFactory.cpp, строка 88 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FNiagaraMeshVertexFactoryShaderParametersPS)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-403421"></a>

## FNiagaraMeshVertexFactory::GetVertexElements

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraMeshVertexFactory.cpp, строка 90 · function

```
void FNiagaraMeshVertexFactory::GetVertexElements(ERHIFeatureLevel::Type FeatureLevel,bool bSupportsManualVertexFetch,FStaticMeshDataType & Data,FVertexDeclarationElementList & Elements,FVertexStreamList & InOutStreams)
```

AST · строки 90–134

```
92 Если (Data.PositionComponent.VertexBuffer != NULL)
94   Вызывает Elements.Add(AccessStreamComponent(Data.PositionComponent, 0, InOutStreams))
97 Если (!bSupportsManualVertexFetch)
100   Объявляет — uint8 TangentBasisAttributes[2] = { 1, 2 };
101   Цикл — for (int32 AxisIndex = 0; AxisIndex < 2; AxisIndex++)
103     Если (Data.TangentBasisComponents[AxisIndex].VertexBuffer != NULL)
105       Вызывает Elements.Add(AccessStreamComponent(Data.TangentBasisComponents[AxisIndex], TangentBasisAttributes[AxisIndex], InOutStreams))
109   Если (Data.ColorComponentsSRV == nullptr)
111     Записывает в Data.ColorComponentsSRV значение GNullColorVertexBuffer.VertexBufferSRV
112     Записывает в Data.ColorIndexMask значение 0
116   Если (Data.ColorComponent.VertexBuffer != NULL)
118     Вызывает Elements.Add(AccessStreamComponent(Data.ColorComponent, 3, InOutStreams))
120   Иначе
124     Объявляет — FVertexStreamComponent NullColorComponent(&GNullColorVertexBuffer, 0, 0, VET_Color, EVertexStreamUsage::ManualFetch);
125     Вызывает Elements.Add(AccessStreamComponent(NullColorComponent, 3, InOutStreams))
128   Если (Data.TextureCoordinates.Num())
130     Объявляет — const int32 BaseTexCoordAttribute = 4;
131     Вызывает AddStaticMeshTextureCoordinateElements(BaseTexCoordAttribute, Data.TextureCoordinates, Elements, InOutStreams)
```

<a id="sym-403422"></a>

## FNiagaraMeshVertexFactory::InitRHI

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraMeshVertexFactory.cpp, строка 136 · function

```
void FNiagaraMeshVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 136–156

```
138 Вызывает check(HasValidFeatureLevel())
139 Объявляет — const bool bSupportsManualVertexFetch = SupportsManualVertexFetch(GetFeatureLevel());
141 Объявляет — FVertexDeclarationElementList Elements;
142 Вызывает GetVertexElements(GetFeatureLevel(), bSupportsManualVertexFetch, Data, Elements, Streams)
144 Ветка препроцессора — #if NIAGARA_ENABLE_GPU_SCENE_MESHES
145   Если (bAddPrimitiveIDElement)
147     Вызывает AddPrimitiveIdStreamElement(EVertexInputStreamType::Default, Elements, 13, 13)
153 Вызывает InitDeclaration(Elements)
154 Вызывает check(IsValidRef(GetDeclaration()))
```

<a id="sym-403423"></a>

## FNiagaraMeshVertexFactory::ShouldCompilePermutation

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraMeshVertexFactory.cpp, строка 158 · function

```
bool FNiagaraMeshVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

AST · строки 158–163

```
160 Возвращает FNiagaraUtilities::SupportsNiagaraRendering(Parameters.Platform) && (Parameters.MaterialParameters.bIsUsedWithNiagaraMeshParticles || Parameters.MaterialParameters.bIsSpecialEngineMaterial) && (Parameters.MaterialParameters.MaterialDomain != MD_Volume)
```

<a id="sym-403424"></a>

## FNiagaraMeshVertexFactory::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraMeshVertexFactory.cpp, строка 165 · function

```
void FNiagaraMeshVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 165–195

```
167 Вызывает FNiagaraVertexFactoryBase::ModifyCompilationEnvironment(Parameters, OutEnvironment)
169 Объявляет — const ERHIFeatureLevel::Type MaxSupportedFeatureLevel = GetMaxSupportedFeatureLevel(Parameters.Platform);
170 Объявляет — const bool bUseGPUScene = IsGPUSceneEnabled(Parameters.Platform, MaxSupportedFeatureLevel);
173 Вызывает OutEnvironment.SetDefine(TEXT("NIAGARA_MESH_FACTORY"), TEXT("1"))
174 Вызывает OutEnvironment.SetDefine(TEXT("NIAGARA_MESH_INSTANCED"), TEXT("1"))
175 Вызывает OutEnvironment.SetDefine(TEXT("NiagaraVFLooseParameters"), TEXT("NiagaraMeshVF"))
176 Вызывает OutEnvironment.SetDefine(TEXT("NIAGARA_MESH_WITH_GPU_SCENE"), bUseGPUScene)
178 Ветка препроцессора — #if NIAGARA_ENABLE_GPU_SCENE_MESHES
179   Объявляет — const bool bSupportsPrimitiveIdStream = Parameters.VertexFactoryType->SupportsPrimitiveIdStream();
181   Вызывает OutEnvironment.SetDefine(TEXT("VF_SUPPORTS_PRIMITIVE_SCENE_DATA"), bSupportsPrimitiveIdStream && bUseGPUScene)
182   Вызывает OutEnvironment.SetDefine(TEXT("VF_REQUIRES_PER_INSTANCE_CUSTOM_DATA"), bSupportsPrimitiveIdStream && bUseGPUScene)
185   Если (bUseGPUScene && MaxSupportedFeatureLevel == ERHIFeatureLevel::ES3_1)
187     Вызывает OutEnvironment.SetDefine(TEXT("USE_INSTANCE_CULLING"), 1)
191 Если (RHISupportsManualVertexFetch(Parameters.Platform))
193   Вызывает OutEnvironment.SetDefineIfUnset(TEXT("MANUAL_VERTEX_FETCH"), TEXT("1"))
```

<a id="sym-403425"></a>

## FNiagaraMeshVertexFactory::GetPSOPrecacheVertexFetchElements

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraMeshVertexFactory.cpp, строка 197 · function

```
void FNiagaraMeshVertexFactory::GetPSOPrecacheVertexFetchElements(EVertexInputStreamType VertexInputStreamType,FVertexDeclarationElementList & Elements)
```

AST · строки 197–227

```
199 Объявляет — uint8 StreamIndex = 0;
200 Вызывает Elements.Add(FVertexElement(StreamIndex++, 0, VET_Float3, 0, 0, false))
202 Если (!RHISupportsManualVertexFetch(GMaxRHIShaderPlatform))
205   Вызывает Elements.Add(FVertexElement(StreamIndex, 0, VET_PackedNormal, 1, 0, false))
206   Вызывает Elements.Add(FVertexElement(StreamIndex++, 4, VET_PackedNormal, 2, 0, false))
209   Вызывает Elements.Add(FVertexElement(StreamIndex++, 0, VET_Color, 3, 0, false))
212   Объявляет — int8 UVStreamIndex = StreamIndex;
213   Вызывает Elements.Add(FVertexElement(StreamIndex, 0, VET_Half4, 4, 0, false))
214   Вызывает Elements.Add(FVertexElement(StreamIndex, 8, VET_Half4, 5, 0, false))
215   Вызывает Elements.Add(FVertexElement(StreamIndex, 16, VET_Half4, 6, 0, false))
216   Вызывает Elements.Add(FVertexElement(StreamIndex++, 24, VET_Half4, 7, 0, false))
219 Ветка препроцессора — #if NIAGARA_ENABLE_GPU_SCENE_MESHES
221   Если (UseGPUScene(GMaxRHIShaderPlatform) && !PlatformGPUSceneUsesUniformBufferView(GMaxRHIShaderPlatform))
224     Вызывает Elements.Add(FVertexElement(StreamIndex, 0, VET_UInt, 13, 0, true))
```

<a id="sym-403426"></a>

## FNiagaraMeshVertexFactory::GetVertexElements

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraMeshVertexFactory.cpp, строка 229 · function

```
void FNiagaraMeshVertexFactory::GetVertexElements(ERHIFeatureLevel::Type FeatureLevel,bool bSupportsManualVertexFetch,FStaticMeshDataType & Data,FVertexDeclarationElementList & Elements)
```

AST · строки 229–238

```
231 Объявляет — FVertexStreamList InOutStreams;
232 Вызывает GetVertexElements(FeatureLevel, bSupportsManualVertexFetch, Data, Elements, InOutStreams)
234 Если (IsGPUSceneEnabled(GMaxRHIShaderPlatform, GMaxRHIFeatureLevel) && !PlatformGPUSceneUsesUniformBufferView(GMaxRHIShaderPlatform))
236   Вызывает Elements.Add(FVertexElement(InOutStreams.Num(), 0, VET_UInt, 13, sizeof(uint32), true))
```

<a id="sym-403427"></a>

## FNiagaraMeshVertexFactory::SetData

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraMeshVertexFactory.cpp, строка 240 · function

```
void FNiagaraMeshVertexFactory::SetData(FRHICommandListBase & RHICmdList,const FStaticMeshDataType & InData)
```

AST · строки 240–244

```
242 Записывает в Data значение InData
243 Вызывает UpdateRHI(RHICmdList)
```

<a id="sym-403428"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraMeshVertexFactory.cpp, строка 262 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FNiagaraMeshVertexFactory,SF_Vertex,FNiagaraMeshVertexFactoryShaderParametersVS)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-403429"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraMeshVertexFactory.cpp, строка 264 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FNiagaraMeshVertexFactory,SF_Compute,FNiagaraMeshVertexFactoryShaderParametersVS)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-403430"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraMeshVertexFactory.cpp, строка 265 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FNiagaraMeshVertexFactory,SF_RayHitGroup,FNiagaraMeshVertexFactoryShaderParametersVS)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-403431"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraMeshVertexFactory.cpp, строка 267 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FNiagaraMeshVertexFactory,SF_Pixel,FNiagaraMeshVertexFactoryShaderParametersPS)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-403432"></a>

## FNiagaraRibbonVertexFactoryShaderParametersVS::DECLARE_TYPE_LAYOUT

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraRibbonVertexFactory.cpp, строка 23 · prototype

```
FNiagaraRibbonVertexFactoryShaderParametersVS::DECLARE_TYPE_LAYOUT(FNiagaraRibbonVertexFactoryShaderParametersVS,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-403433"></a>

## FNiagaraRibbonVertexFactoryShaderParametersVS::Bind

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraRibbonVertexFactory.cpp, строка 25 · function

```
void FNiagaraRibbonVertexFactoryShaderParametersVS::Bind(const FShaderParameterMap & ParameterMap)
```

Передаёт управление FNiagaraVertexFactoryShaderParametersBase::Bind с аргументами ParameterMap. Сам вызов записан как отдельная инструкция.

AST · строки 25–29

```
27 Вызывает FNiagaraVertexFactoryShaderParametersBase::Bind(ParameterMap)
```

<a id="sym-403434"></a>

## FNiagaraRibbonVertexFactoryShaderParametersVS::GetElementShaderBindings

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraRibbonVertexFactory.cpp, строка 31 · function

```
void FNiagaraRibbonVertexFactoryShaderParametersVS::GetElementShaderBindings(const FSceneInterface * Scene,const FSceneView * View,const FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FVertexFactory * VertexFactory,const FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

AST · строки 31–47

```
42 Вызывает FNiagaraVertexFactoryShaderParametersBase::GetElementShaderBindings(Scene, View, Shader, InputStreamType, FeatureLevel, VertexFactory, BatchElement, ShaderBindings, VertexStreams)
44 Объявляет — const FNiagaraRibbonVertexFactory* RibbonVF = static_cast<const FNiagaraRibbonVertexFactory*>(VertexFactory);
45 Вызывает ShaderBindings.Add(Shader->GetUniformBufferParameter<FNiagaraRibbonUniformParameters>(), RibbonVF->GetRibbonUniformBuffer())
46 Вызывает ShaderBindings.Add(Shader->GetUniformBufferParameter<FNiagaraRibbonVFLooseParameters>(), RibbonVF->LooseParameterUniformBuffer)
```

<a id="sym-403435"></a>

## IMPLEMENT_TYPE_LAYOUT

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraRibbonVertexFactory.cpp, строка 52 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FNiagaraRibbonVertexFactoryShaderParametersVS)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-403436"></a>

## FNiagaraRibbonVertexFactoryShaderParametersPS::DECLARE_TYPE_LAYOUT

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraRibbonVertexFactory.cpp, строка 60 · prototype

```
FNiagaraRibbonVertexFactoryShaderParametersPS::DECLARE_TYPE_LAYOUT(FNiagaraRibbonVertexFactoryShaderParametersPS,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-403437"></a>

## FNiagaraRibbonVertexFactoryShaderParametersPS::GetElementShaderBindings

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraRibbonVertexFactory.cpp, строка 62 · function

```
void FNiagaraRibbonVertexFactoryShaderParametersPS::GetElementShaderBindings(const FSceneInterface * Scene,const FSceneView * View,const FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FVertexFactory * VertexFactory,const FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

AST · строки 62–77

```
73 Вызывает FNiagaraVertexFactoryShaderParametersBase::GetElementShaderBindings(Scene, View, Shader, InputStreamType, FeatureLevel, VertexFactory, BatchElement, ShaderBindings, VertexStreams)
75 Объявляет — const FNiagaraRibbonVertexFactory* RibbonVF = static_cast<const FNiagaraRibbonVertexFactory*>(VertexFactory);
76 Вызывает ShaderBindings.Add(Shader->GetUniformBufferParameter<FNiagaraRibbonUniformParameters>(), RibbonVF->GetRibbonUniformBuffer())
```

<a id="sym-403438"></a>

## IMPLEMENT_TYPE_LAYOUT

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraRibbonVertexFactory.cpp, строка 80 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FNiagaraRibbonVertexFactoryShaderParametersPS)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-403439"></a>

## FNiagaraRibbonVertexDeclaration::~FNiagaraRibbonVertexDeclaration

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraRibbonVertexFactory.cpp, строка 93 · function

```
FNiagaraRibbonVertexDeclaration::~FNiagaraRibbonVertexDeclaration()
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-403440"></a>

## FNiagaraRibbonVertexDeclaration::FillDeclElements

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraRibbonVertexFactory.cpp, строка 95 · function

```
void FNiagaraRibbonVertexDeclaration::FillDeclElements(FVertexDeclarationElementList & Elements,int32 & Offset)
```

AST · строки 95–97

```
96 Пустое тело функции.
```

<a id="sym-403441"></a>

## FNiagaraRibbonVertexDeclaration::InitRHI

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraRibbonVertexFactory.cpp, строка 99 · function

```
void FNiagaraRibbonVertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 99–107

```
101 Объявляет — FVertexDeclarationElementList Elements;
102 Объявляет — int32 Offset = 0;
103 Вызывает FillDeclElements(Elements, Offset)
106 Записывает в VertexDeclarationRHI значение PipelineStateCache::GetOrCreateVertexDeclaration(Elements)
```

<a id="sym-403442"></a>

## FNiagaraRibbonVertexDeclaration::ReleaseRHI

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraRibbonVertexFactory.cpp, строка 109 · function

```
void FNiagaraRibbonVertexDeclaration::ReleaseRHI()
```

Передаёт управление VertexDeclarationRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает VertexDeclarationRHI.SafeRelease()
```

<a id="sym-403443"></a>

## FNiagaraRibbonVertexFactory::ShouldCompilePermutation

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraRibbonVertexFactory.cpp, строка 120 · function

```
bool FNiagaraRibbonVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

AST · строки 120–123

```
122 Возвращает (FNiagaraUtilities::SupportsNiagaraRendering(Parameters.Platform)) && (Parameters.MaterialParameters.bIsUsedWithNiagaraRibbons || Parameters.MaterialParameters.bIsSpecialEngineMaterial)
```

<a id="sym-403444"></a>

## FNiagaraRibbonVertexFactory::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraRibbonVertexFactory.cpp, строка 128 · function

```
void FNiagaraRibbonVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 128–138

```
130 Вызывает FNiagaraVertexFactoryBase::ModifyCompilationEnvironment(Parameters, OutEnvironment)
132 Вызывает OutEnvironment.SetDefine(TEXT("NiagaraVFLooseParameters"), TEXT("NiagaraRibbonVFLooseParameters"))
134 Вызывает OutEnvironment.SetDefine(TEXT("NIAGARA_RIBBON_FACTORY"), TEXT("1"))
137 Вызывает OutEnvironment.SetDefine(TEXT("RAY_TRACING_DYNAMIC_MESH_IN_WORLD_SPACE"), TEXT("1"))
```

<a id="sym-403445"></a>

## FNiagaraRibbonVertexFactory::GetPSOPrecacheVertexFetchElements

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraRibbonVertexFactory.cpp, строка 143 · function

```
void FNiagaraRibbonVertexFactory::GetPSOPrecacheVertexFetchElements(EVertexInputStreamType VertexInputStreamType,FVertexDeclarationElementList & Elements)
```

Передаёт управление GNiagaraRibbonVertexDeclaration.VertexDeclarationRHI->GetInitializer с аргументами Elements. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает GNiagaraRibbonVertexDeclaration.VertexDeclarationRHI->GetInitializer(Elements)
```

<a id="sym-403446"></a>

## FNiagaraRibbonVertexFactory::InitRHI

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraRibbonVertexFactory.cpp, строка 151 · function

```
void FNiagaraRibbonVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 151–160

```
153 Вызывает SetDeclaration(GNiagaraRibbonVertexDeclaration.VertexDeclarationRHI)
155 Объявляет — FVertexStream* VertexStream = new(Streams) FVertexStream;
156 Объявляет — FVertexStream* DynamicParameterStream = new(Streams) FVertexStream;
157 Объявляет — FVertexStream* DynamicParameter1Stream = new(Streams) FVertexStream;
158 Объявляет — FVertexStream* DynamicParameter2Stream = new(Streams) FVertexStream;
159 Объявляет — FVertexStream* DynamicParameter3Stream = new(Streams) FVertexStream;
```

<a id="sym-403447"></a>

## FNiagaraRibbonVertexFactory::SetVertexBuffer

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraRibbonVertexFactory.cpp, строка 162 · function

```
void FNiagaraRibbonVertexFactory::SetVertexBuffer(const FVertexBuffer * InBuffer,uint32 StreamOffset,uint32 Stride)
```

AST · строки 162–169

```
164 Вызывает check(Streams.Num() == 5)
165 Объявляет — FVertexStream& VertexStream = Streams[0];
166 Записывает в VertexStream.VertexBuffer значение InBuffer
167 Записывает в VertexStream.Stride значение Stride
168 Записывает в VertexStream.Offset значение StreamOffset
```

<a id="sym-403448"></a>

## FNiagaraRibbonVertexFactory::SetDynamicParameterBuffer

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraRibbonVertexFactory.cpp, строка 171 · function

```
void FNiagaraRibbonVertexFactory::SetDynamicParameterBuffer(const FVertexBuffer * InDynamicParameterBuffer,int32 ParameterIndex,uint32 StreamOffset,uint32 Stride)
```

AST · строки 171–187

```
173 Вызывает check(Streams.Num() == 5)
174 Объявляет — FVertexStream& DynamicParameterStream = Streams[1 + ParameterIndex];
175 Если (InDynamicParameterBuffer)
177   Записывает в DynamicParameterStream.VertexBuffer значение InDynamicParameterBuffer
178   Записывает в DynamicParameterStream.Stride значение Stride
179   Записывает в DynamicParameterStream.Offset значение StreamOffset
181 Иначе
183   Записывает в DynamicParameterStream.VertexBuffer значение &GNullDynamicParameterVertexBuffer
184   Записывает в DynamicParameterStream.Stride значение 0
185   Записывает в DynamicParameterStream.Offset значение 0
```

<a id="sym-403449"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraRibbonVertexFactory.cpp, строка 191 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FNiagaraRibbonVertexFactory,SF_Vertex,FNiagaraRibbonVertexFactoryShaderParametersVS)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-403450"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraRibbonVertexFactory.cpp, строка 193 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FNiagaraRibbonVertexFactory,SF_Compute,FNiagaraRibbonVertexFactoryShaderParametersVS)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-403451"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraRibbonVertexFactory.cpp, строка 194 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FNiagaraRibbonVertexFactory,SF_RayHitGroup,FNiagaraRibbonVertexFactoryShaderParametersVS)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-403452"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraRibbonVertexFactory.cpp, строка 196 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FNiagaraRibbonVertexFactory,SF_Pixel,FNiagaraRibbonVertexFactoryShaderParametersPS)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-403453"></a>

## FNiagaraSortKeyGenCS::ShouldCompilePermutation

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraSortingGPU.cpp, строка 31 · function

```
bool FNiagaraSortKeyGenCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 31–52

```
33 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
35 Объявляет — ERHIFeatureSupport WaveOpsSupport = FDataDrivenShaderPlatformInfo::GetSupportsWaveOperations(Parameters.Platform);
36 Если (PermutationVector.Get<FUseWaveOps>())
38   Если ( WaveOpsSupport == ERHIFeatureSupport::Unsupported )
40     Возвращает false
43 Иначе
45   Если (WaveOpsSupport == ERHIFeatureSupport::RuntimeGuaranteed)
47     Возвращает false
51 Возвращает true
```

<a id="sym-403454"></a>

## FNiagaraSortKeyGenCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraSortingGPU.cpp, строка 54 · function

```
void FNiagaraSortKeyGenCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 54–72

```
56 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
57 Объявляет — const bool bUseWaveIntrinsics = PermutationVector.Get<FUseWaveOps>();
59 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
60 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_COUNT"), NIAGARA_KEY_GEN_THREAD_COUNT)
61 Вызывает OutEnvironment.SetDefine(TEXT("SORT_NONE"), (uint8)ENiagaraSortMode::None)
62 Вызывает OutEnvironment.SetDefine(TEXT("SORT_VIEW_DEPTH"), (uint8)ENiagaraSortMode::ViewDepth)
63 Вызывает OutEnvironment.SetDefine(TEXT("SORT_VIEW_DISTANCE"), (uint8)ENiagaraSortMode::ViewDistance)
64 Вызывает OutEnvironment.SetDefine(TEXT("SORT_CUSTOM_ASCENDING"), (uint8)ENiagaraSortMode::CustomAscending)
65 Вызывает OutEnvironment.SetDefine(TEXT("SORT_CUSTOM_DESCENDING"), (uint8)ENiagaraSortMode::CustomDecending)
66 Вызывает OutEnvironment.SetDefine(TEXT("NIAGARA_KEY_GEN_MAX_CULL_PLANES"), NIAGARA_KEY_GEN_MAX_CULL_PLANES)
67 Вызывает OutEnvironment.SetDefine(TEXT("USE_WAVE_INTRINSICS"), bUseWaveIntrinsics)
68 Если (bUseWaveIntrinsics)
70   Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_WaveOperations)
```

<a id="sym-403455"></a>

## FNiagaraSortKeyGenCS::UseWaveOps

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraSortingGPU.cpp, строка 74 · function

```
bool FNiagaraSortKeyGenCS::UseWaveOps(EShaderPlatform ShaderPlatform)
```

AST · строки 74–78

```
76 Объявляет — const ERHIFeatureSupport UseWaveOpsSupport = FDataDrivenShaderPlatformInfo::GetSupportsWaveOperations(ShaderPlatform);
77 Возвращает (GRHISupportsWaveOperations && UseWaveOpsSupport == ERHIFeatureSupport::RuntimeDependent) || (UseWaveOpsSupport == ERHIFeatureSupport::RuntimeGuaranteed)
```

<a id="sym-403456"></a>

## FNiagaraSpriteVertexFactoryShaderParametersVS::DECLARE_TYPE_LAYOUT

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraSpriteVertexFactory.cpp, строка 21 · prototype

```
FNiagaraSpriteVertexFactoryShaderParametersVS::DECLARE_TYPE_LAYOUT(FNiagaraSpriteVertexFactoryShaderParametersVS,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-403457"></a>

## FNiagaraSpriteVertexFactoryShaderParametersVS::Bind

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraSpriteVertexFactory.cpp, строка 24 · function

```
void FNiagaraSpriteVertexFactoryShaderParametersVS::Bind(const FShaderParameterMap & ParameterMap)
```

Передаёт управление FNiagaraVertexFactoryShaderParametersBase::Bind с аргументами ParameterMap. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает FNiagaraVertexFactoryShaderParametersBase::Bind(ParameterMap)
```

<a id="sym-403458"></a>

## FNiagaraSpriteVertexFactoryShaderParametersVS::GetElementShaderBindings

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraSpriteVertexFactory.cpp, строка 29 · function

```
void FNiagaraSpriteVertexFactoryShaderParametersVS::GetElementShaderBindings(const FSceneInterface * Scene,const FSceneView * View,const FMeshMaterialShader * Shader,const EVertexInputStreamType VertexStreamType,ERHIFeatureLevel::Type FeatureLevel,const FVertexFactory * VertexFactory,const FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

AST · строки 29–45

```
40 Вызывает FNiagaraVertexFactoryShaderParametersBase::GetElementShaderBindings(Scene, View, Shader, VertexStreamType, FeatureLevel, VertexFactory, BatchElement, ShaderBindings, VertexStreams)
42 Объявляет — const FNiagaraSpriteVertexFactory* SpriteVF = static_cast<const FNiagaraSpriteVertexFactory*>(VertexFactory);
43 Вызывает ShaderBindings.Add(Shader->GetUniformBufferParameter<FNiagaraSpriteUniformParameters>(), SpriteVF->GetSpriteUniformBuffer())
44 Вызывает ShaderBindings.Add(Shader->GetUniformBufferParameter<FNiagaraSpriteVFLooseParameters>(), SpriteVF->GetLooseParameterUniformBuffer())
```

<a id="sym-403459"></a>

## IMPLEMENT_TYPE_LAYOUT

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraSpriteVertexFactory.cpp, строка 48 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FNiagaraSpriteVertexFactoryShaderParametersVS)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-403460"></a>

## FNiagaraSpriteVertexFactoryShaderParametersPS::DECLARE_TYPE_LAYOUT

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraSpriteVertexFactory.cpp, строка 52 · prototype

```
FNiagaraSpriteVertexFactoryShaderParametersPS::DECLARE_TYPE_LAYOUT(FNiagaraSpriteVertexFactoryShaderParametersPS,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-403461"></a>

## FNiagaraSpriteVertexFactoryShaderParametersPS::GetElementShaderBindings

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraSpriteVertexFactory.cpp, строка 54 · function

```
void FNiagaraSpriteVertexFactoryShaderParametersPS::GetElementShaderBindings(const FSceneInterface * Scene,const FSceneView * View,const FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FVertexFactory * VertexFactory,const FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

AST · строки 54–69

```
65 Вызывает FNiagaraVertexFactoryShaderParametersBase::GetElementShaderBindings(Scene, View, Shader, InputStreamType, FeatureLevel, VertexFactory, BatchElement, ShaderBindings, VertexStreams)
67 Объявляет — const FNiagaraSpriteVertexFactory* SpriteVF = static_cast<const FNiagaraSpriteVertexFactory*>(VertexFactory);
68 Вызывает ShaderBindings.Add(Shader->GetUniformBufferParameter<FNiagaraSpriteUniformParameters>(), SpriteVF->GetSpriteUniformBuffer() )
```

<a id="sym-403462"></a>

## IMPLEMENT_TYPE_LAYOUT

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraSpriteVertexFactory.cpp, строка 72 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FNiagaraSpriteVertexFactoryShaderParametersPS)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-403463"></a>

## FNiagaraSpriteVertexDeclaration::FNiagaraSpriteVertexDeclaration

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraSpriteVertexFactory.cpp, строка 84 · function

```
FNiagaraSpriteVertexDeclaration::FNiagaraSpriteVertexDeclaration()
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-403464"></a>

## FNiagaraSpriteVertexDeclaration::~FNiagaraSpriteVertexDeclaration

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraSpriteVertexFactory.cpp, строка 87 · function

```
FNiagaraSpriteVertexDeclaration::~FNiagaraSpriteVertexDeclaration()
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-403465"></a>

## FNiagaraSpriteVertexDeclaration::FillDeclElements

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraSpriteVertexFactory.cpp, строка 89 · function

```
void FNiagaraSpriteVertexDeclaration::FillDeclElements(FVertexDeclarationElementList & Elements,int32 & Offset)
```

AST · строки 89–95

```
91 Объявляет — uint32 InitialStride = sizeof(float) * 2;
93 Вызывает check( Offset == 0 )
94 Вызывает Elements.Add(FVertexElement(0, Offset, VET_Float2, 0, InitialStride, false))
```

<a id="sym-403466"></a>

## FNiagaraSpriteVertexDeclaration::InitRHI

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraSpriteVertexFactory.cpp, строка 97 · function

```
void FNiagaraSpriteVertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 97–106

```
99 Объявляет — FVertexDeclarationElementList Elements;
100 Объявляет — int32 Offset = 0;
102 Вызывает FillDeclElements(Elements, Offset)
105 Записывает в VertexDeclarationRHI значение PipelineStateCache::GetOrCreateVertexDeclaration(Elements)
```

<a id="sym-403467"></a>

## FNiagaraSpriteVertexDeclaration::ReleaseRHI

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraSpriteVertexFactory.cpp, строка 108 · function

```
void FNiagaraSpriteVertexDeclaration::ReleaseRHI()
```

Передаёт управление VertexDeclarationRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает VertexDeclarationRHI.SafeRelease()
```

<a id="sym-403468"></a>

## FNiagaraSpriteVertexFactory::ShouldCompilePermutation

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraSpriteVertexFactory.cpp, строка 117 · function

```
bool FNiagaraSpriteVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

AST · строки 117–120

```
119 Возвращает (FNiagaraUtilities::SupportsNiagaraRendering(Parameters.Platform)) && (Parameters.MaterialParameters.bIsUsedWithNiagaraSprites || Parameters.MaterialParameters.bIsSpecialEngineMaterial)
```

<a id="sym-403469"></a>

## FNiagaraSpriteVertexFactory::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraSpriteVertexFactory.cpp, строка 125 · function

```
void FNiagaraSpriteVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 125–136

```
127 Вызывает FNiagaraVertexFactoryBase::ModifyCompilationEnvironment(Parameters, OutEnvironment)
129 Вызывает OutEnvironment.SetDefine(TEXT("NiagaraVFLooseParameters"),TEXT("NiagaraSpriteVFLooseParameters"))
132 Вызывает OutEnvironment.SetDefine(TEXT("PARTICLE_SPRITE_FACTORY"),TEXT("1"))
135 Вызывает OutEnvironment.SetDefine(TEXT("RAY_TRACING_DYNAMIC_MESH_IN_WORLD_SPACE"), TEXT("1"))
```

<a id="sym-403470"></a>

## FNiagaraSpriteVertexFactory::GetPSOPrecacheVertexFetchElements

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraSpriteVertexFactory.cpp, строка 141 · function

```
void FNiagaraSpriteVertexFactory::GetPSOPrecacheVertexFetchElements(EVertexInputStreamType VertexInputStreamType,FVertexDeclarationElementList & Elements)
```

Передаёт управление GParticleSpriteVertexDeclaration.VertexDeclarationRHI->GetInitializer с аргументами Elements. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает GParticleSpriteVertexDeclaration.VertexDeclarationRHI->GetInitializer(Elements)
```

<a id="sym-403471"></a>

## FNiagaraSpriteVertexFactory::InitRHI

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraSpriteVertexFactory.cpp, строка 149 · function

```
void FNiagaraSpriteVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 149–153

```
151 Вызывает InitStreams()
152 Вызывает SetDeclaration(GParticleSpriteVertexDeclaration.VertexDeclarationRHI)
```

<a id="sym-403472"></a>

## FNiagaraSpriteVertexFactory::InitStreams

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraSpriteVertexFactory.cpp, строка 155 · function

```
void FNiagaraSpriteVertexFactory::InitStreams()
```

AST · строки 155–162

```
157 Вызывает check(Streams.Num() == 0)
158 Объявляет — FVertexStream* TexCoordStream = new(Streams) FVertexStream;
159 Записывает в TexCoordStream->VertexBuffer значение VertexBufferOverride ? VertexBufferOverride : &GParticleTexCoordVertexBuffer
160 Записывает в TexCoordStream->Stride значение sizeof(FVector2f)
161 Записывает в TexCoordStream->Offset значение 0
```

<a id="sym-403473"></a>

## FNiagaraSpriteVertexFactory::SetTexCoordBuffer

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraSpriteVertexFactory.cpp, строка 164 · function

```
void FNiagaraSpriteVertexFactory::SetTexCoordBuffer(const FVertexBuffer * InTexCoordBuffer)
```

AST · строки 164–168

```
166 Объявляет — FVertexStream& TexCoordStream = Streams[0];
167 Записывает в TexCoordStream.VertexBuffer значение InTexCoordBuffer
```

<a id="sym-403474"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraSpriteVertexFactory.cpp, строка 170 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FNiagaraSpriteVertexFactory,SF_Vertex,FNiagaraSpriteVertexFactoryShaderParametersVS)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-403475"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraSpriteVertexFactory.cpp, строка 171 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FNiagaraSpriteVertexFactory,SF_Pixel,FNiagaraSpriteVertexFactoryShaderParametersPS)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-403476"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraSpriteVertexFactory.cpp, строка 173 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FNiagaraSpriteVertexFactory,SF_Compute,FNiagaraSpriteVertexFactoryShaderParametersVS)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-403477"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraSpriteVertexFactory.cpp, строка 174 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FNiagaraSpriteVertexFactory,SF_RayHitGroup,FNiagaraSpriteVertexFactoryShaderParametersVS)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-403478"></a>

## IMPLEMENT_MODULE

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraVertexFactoriesModule.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(INiagaraVertexFactoriesModule,NiagaraVertexFactories)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-403479"></a>

## IMPLEMENT_TYPE_LAYOUT

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraVertexFactory.cpp, строка 7 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FNiagaraVertexFactoryShaderParametersBase)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-403480"></a>

## FNiagaraVertexFactoryShaderParametersBase::Bind

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraVertexFactory.cpp, строка 9 · function

```
void FNiagaraVertexFactoryShaderParametersBase::Bind(const FShaderParameterMap & ParameterMap)
```

AST · строки 9–12

```
10 Пустое тело функции.
```

<a id="sym-403481"></a>

## FNiagaraVertexFactoryShaderParametersBase::GetElementShaderBindings

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraVertexFactory.cpp, строка 14 · function

```
void FNiagaraVertexFactoryShaderParametersBase::GetElementShaderBindings(const FSceneInterface * Scene,const FSceneView * View,const FMeshMaterialShader * Shader,const EVertexInputStreamType VertexStreamType,ERHIFeatureLevel::Type FeatureLevel,const FVertexFactory * VertexFactory,const FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

AST · строки 14–26

```
25 Объявляет — const FNiagaraVertexFactoryBase* NiagaraVF = static_cast<const FNiagaraVertexFactoryBase*>(VertexFactory);
```

<a id="sym-403482"></a>

## FNiagaraVertexFactoryExportCS::FNiagaraVertexFactoryExportCS

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraVertexFactoryExport.cpp, строка 16 · function

```
FNiagaraVertexFactoryExportCS::FNiagaraVertexFactoryExportCS(const FMeshMaterialShaderType::CompiledShaderInitializerType & Initializer)
```

AST · строки 16–37

```
17 Инициализирует — : FMeshMaterialShader(Initializer)
19 Вызывает PassUniformBuffer.Bind(Initializer.ParameterMap, FSceneTextureUniformParameters::FTypeInfo::GetStructMetadata()->GetShaderVariableName())
21 Вызывает IsIndirectDraw.Bind(Initializer.ParameterMap, TEXT("IsIndirectDraw"))
22 Вызывает NumInstances.Bind(Initializer.ParameterMap, TEXT("NumInstances"))
23 Вызывает NumVerticesPerInstance.Bind(Initializer.ParameterMap, TEXT("NumVerticesPerInstance"))
24 Вызывает bApplyWPO.Bind(Initializer.ParameterMap, TEXT("bApplyWPO"))
25 Вызывает bWorldSpace.Bind(Initializer.ParameterMap, TEXT("bWorldSpace"))
26 Вызывает SectionInfoOutputOffset.Bind(Initializer.ParameterMap, TEXT("SectionInfoOutputOffset"))
28 Вызывает VertexStride.Bind(Initializer.ParameterMap, TEXT("VertexStride"))
29 Вызывает VertexPositionOffset.Bind(Initializer.ParameterMap, TEXT("VertexPositionOffset"))
30 Вызывает VertexColorOffset.Bind(Initializer.ParameterMap, TEXT("VertexColorOffset"))
31 Вызывает VertexTangentBasisOffset.Bind(Initializer.ParameterMap, TEXT("VertexTangentBasisOffset"))
32 Вызывает VertexTexCoordOffset.Bind(Initializer.ParameterMap, TEXT("VertexTexCoordOffset"))
33 Вызывает VertexTexCoordNum.Bind(Initializer.ParameterMap, TEXT("VertexTexCoordNum"))
34 Вызывает VertexTexCoordBindings.Bind(Initializer.ParameterMap, TEXT("VertexTexCoordBindings"))
35 Вызывает VertexOutputOffset.Bind(Initializer.ParameterMap, TEXT("VertexOutputOffset"))
36 Вызывает RWVertexData.Bind(Initializer.ParameterMap, TEXT("RWVertexData"))
```

<a id="sym-403483"></a>

## FNiagaraVertexFactoryExportCS::SupportsVertexFactoryType

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraVertexFactoryExport.cpp, строка 39 · function

```
bool FNiagaraVertexFactoryExportCS::SupportsVertexFactoryType(const FVertexFactoryType * VertexFactoryType)
```

AST · строки 39–45

```
41 Возвращает //VertexFactoryType == FindVertexFactoryType(TEXT("FNiagaraMeshVertexFactory")) || VertexFactoryType == FindVertexFactoryType(TEXT("FNiagaraRibbonVertexFactory")) || VertexFactoryType == FindVertexFactoryType(TEXT("FNiagaraSpriteVertexFactory"))
```

<a id="sym-403484"></a>

## FNiagaraVertexFactoryExportCS::ShouldCompilePermutation

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraVertexFactoryExport.cpp, строка 47 · function

```
bool FNiagaraVertexFactoryExportCS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 47–55

```
49 Объявляет — const int32 EnabledMode = CVarNiagarVertexFactoryExportEnabledMode.GetValueOnAnyThread();
50 Объявляет — const bool bEnabled = (EnabledMode == 2) || (EnabledMode == 1 && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData));
54 Возвращает bEnabled && SupportsVertexFactoryType(Parameters.VertexFactoryType)
```

<a id="sym-403485"></a>

## FNiagaraVertexFactoryExportCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Private/NiagaraVertexFactoryExport.cpp, строка 57 · function

```
void FNiagaraVertexFactoryExportCS::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 57–61

```
59 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), ThreadGroupSize)
60 Вызывает OutEnvironment.SetDefine(TEXT("WITH_NIAGARA_VERTEX_FACTORY_EXPORT"), 1)
```

<a id="sym-403486"></a>

## FNiagaraCutoutVertexBuffer::FNiagaraCutoutVertexBuffer

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraCutoutVertexBuffer.h, строка 19 · prototype

```
FNiagaraCutoutVertexBuffer::FNiagaraCutoutVertexBuffer(int32 ZeroInitCount=0)
```

[Разбор связанной реализации](symbols-0404.md#sym-403404)

<a id="sym-403487"></a>

## FNiagaraCutoutVertexBuffer::InitRHI

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraCutoutVertexBuffer.h, строка 24 · prototype

```
void FNiagaraCutoutVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0404.md#sym-403405)

Комментарий исходника

```
Initialize the RHI for this rendering resource
```

<a id="sym-403488"></a>

## FNiagaraCutoutVertexBuffer::ReleaseRHI

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraCutoutVertexBuffer.h, строка 25 · prototype

```
void FNiagaraCutoutVertexBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0404.md#sym-403406)

<a id="sym-403489"></a>

## FNiagaraDispatchIndirectInfoCS::FNiagaraDispatchIndirectInfoCS

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraDispatchIndirect.h, строка 13 · prototype

```
FNiagaraDispatchIndirectInfoCS::FNiagaraDispatchIndirectInfoCS()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-403490"></a>

## FNiagaraDispatchIndirectInfoCS::FNiagaraDispatchIndirectInfoCS

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraDispatchIndirect.h, строка 14 · function

```
FNiagaraDispatchIndirectInfoCS::FNiagaraDispatchIndirectInfoCS(const FUintVector & InCounterOffsets,const FIntVector & InThreadGroupSize,uint32 InIndirectArgsOffset)
```

AST · строки 14–19

```
15 Инициализирует — : CounterOffsets(InCounterOffsets) , ThreadGroupSize(InThreadGroupSize) , IndirectArgsOffset(InIndirectArgsOffset)
18 Пустое тело функции.
```

<a id="sym-403491"></a>

## FNiagaraDispatchIndirectArgsGenCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraDispatchIndirect.h, строка 35 · prototype

```
FNiagaraDispatchIndirectArgsGenCS::SHADER_USE_PARAMETER_STRUCT(FNiagaraDispatchIndirectArgsGenCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-403492"></a>

## FNiagaraDispatchIndirectArgsGenCS::SHADER_PARAMETER_RDG_BUFFER_SRV

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraDispatchIndirect.h, строка 41 · prototype

```
FParameters, FNiagaraDispatchIndirectArgsGenCS::SHADER_PARAMETER_RDG_BUFFER_SRV(Buffer<uint>,DispatchInfos)
```

[Одноимённые определения макроса](macros.md#macro-1780)

<a id="sym-403493"></a>

## ENUM_CLASS_FLAGS

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraDrawIndirect.h, строка 30 · prototype

```
ENUM_CLASS_FLAGS(ENiagaraDrawIndirectArgGenTaskFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-403494"></a>

## FNiagaraDrawIndirectArgGenTaskInfo::FNiagaraDrawIndirectArgGenTaskInfo

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraDrawIndirect.h, строка 39 · function

```
FNiagaraDrawIndirectArgGenTaskInfo::FNiagaraDrawIndirectArgGenTaskInfo(uint32 InInstanceCountBufferOffset,uint32 InNumIndicesPerInstance,uint32 InStartIndexLocation,ENiagaraDrawIndirectArgGenTaskFlags InFlags)
```

AST · строки 39–46

```
40 Инициализирует — : IndirectArgsBufferOffset(INDEX_NONE) , InstanceCountBufferOffset(InInstanceCountBufferOffset) , NumIndicesPerInstance(InNumIndicesPerInstance) , StartIndexLocation(InStartIndexLocation) , Flags((uint32)InFlags)
45 Пустое тело функции.
```

<a id="sym-403495"></a>

## FNiagaraDrawIndirectArgGenTaskInfo::operator ==

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraDrawIndirect.h, строка 54 · function

```
bool FNiagaraDrawIndirectArgGenTaskInfo::operator ==(const FNiagaraDrawIndirectArgGenTaskInfo & Rhs) const
```

AST · строки 54–60

```
56 Возвращает InstanceCountBufferOffset == Rhs.InstanceCountBufferOffset && NumIndicesPerInstance == Rhs.NumIndicesPerInstance && StartIndexLocation == Rhs.StartIndexLocation && Flags == Rhs.Flags
```

<a id="sym-403496"></a>

## FNiagaraDrawIndirectArgsGenCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraDrawIndirect.h, строка 70 · prototype

```
FNiagaraDrawIndirectArgsGenCS::SHADER_USE_PARAMETER_STRUCT(FNiagaraDrawIndirectArgsGenCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-403497"></a>

## FNiagaraDrawIndirectArgsGenCS::SHADER_PARAMETER_SRV

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraDrawIndirect.h, строка 77 · prototype

```
FParameters, FNiagaraDrawIndirectArgsGenCS::SHADER_PARAMETER_SRV(Buffer<uint>,TaskInfos)
```

[Одноимённые определения макроса](macros.md#macro-1787)

<a id="sym-403498"></a>

## FNiagaraDrawIndirectResetCountsCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraDrawIndirect.h, строка 95 · prototype

```
FNiagaraDrawIndirectResetCountsCS::SHADER_USE_PARAMETER_STRUCT(FNiagaraDrawIndirectResetCountsCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-403499"></a>

## FNiagaraDrawIndirectResetCountsCS::SHADER_PARAMETER_SRV

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraDrawIndirect.h, строка 101 · prototype

```
FParameters, FNiagaraDrawIndirectResetCountsCS::SHADER_PARAMETER_SRV(Buffer<uint>,TaskInfos)
```

[Одноимённые определения макроса](macros.md#macro-1787)

<a id="sym-403500"></a>

## FNiagaraInstanceCountsInitCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraDrawIndirect.h, строка 115 · prototype

```
FNiagaraInstanceCountsInitCS::SHADER_USE_PARAMETER_STRUCT(FNiagaraInstanceCountsInitCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-403501"></a>

## FNiagaraInstanceCountsInitCS::SHADER_PARAMETER_SRV

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraDrawIndirect.h, строка 121 · prototype

```
FParameters, FNiagaraInstanceCountsInitCS::SHADER_PARAMETER_SRV(Buffer<uint>,TaskInfos)
```

[Одноимённые определения макроса](macros.md#macro-1787)

<a id="sym-403502"></a>

## FNiagaraGPURayTracingTransformsCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraGPURayTracingTransformsShader.h, строка 20 · prototype

```
FNiagaraGPURayTracingTransformsCS::SHADER_USE_PARAMETER_STRUCT(FNiagaraGPURayTracingTransformsCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-403503"></a>

## FNiagaraGPURayTracingTransformsCS::ShouldCompilePermutation

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraGPURayTracingTransformsShader.h, строка 26 · prototype

```
bool FNiagaraGPURayTracingTransformsCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-0404.md#sym-403411)

<a id="sym-403504"></a>

## FNiagaraGPURayTracingTransformsCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraGPURayTracingTransformsShader.h, строка 27 · prototype

```
void FNiagaraGPURayTracingTransformsCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0404.md#sym-403412)

<a id="sym-403505"></a>

## FNiagaraMeshVertexFactory::FNiagaraMeshVertexFactory

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraMeshVertexFactory.h, строка 126 · function

```
FNiagaraMeshVertexFactory::FNiagaraMeshVertexFactory(ENiagaraVertexFactoryType InType,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 126–129

```
127 Инициализирует — : FNiagaraVertexFactoryBase(InType, InFeatureLevel) , bAddPrimitiveIDElement(true)
129 Пустое тело функции.
```

<a id="sym-403506"></a>

## FNiagaraMeshVertexFactory::FNiagaraMeshVertexFactory

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraMeshVertexFactory.h, строка 131 · function

```
FNiagaraMeshVertexFactory::FNiagaraMeshVertexFactory()
```

AST · строки 131–134

```
132 Инициализирует — : FNiagaraVertexFactoryBase(NVFT_MAX, ERHIFeatureLevel::Num) , bAddPrimitiveIDElement(true)
134 Пустое тело функции.
```

<a id="sym-403507"></a>

## FNiagaraMeshVertexFactory::ShouldCompilePermutation

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraMeshVertexFactory.h, строка 139 · prototype

```
bool FNiagaraMeshVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-0404.md#sym-403423)

Комментарий исходника

```
Should we cache the material's shadertype on this platform with this vertex factory?
```

<a id="sym-403508"></a>

## FNiagaraMeshVertexFactory::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraMeshVertexFactory.h, строка 146 · prototype

```
void FNiagaraMeshVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0404.md#sym-403424)

Комментарий исходника

```
Modify compile environment to enable instancing
@param OutEnvironment - shader compile environment to modify
```

<a id="sym-403509"></a>

## FNiagaraMeshVertexFactory::GetPSOPrecacheVertexFetchElements

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraMeshVertexFactory.h, строка 151 · prototype

```
void FNiagaraMeshVertexFactory::GetPSOPrecacheVertexFetchElements(EVertexInputStreamType VertexInputStreamType,FVertexDeclarationElementList & Elements)
```

[Разбор связанной реализации](symbols-0404.md#sym-403425)

Комментарий исходника

```
Get vertex elements used when during PSO precaching materials using this vertex factory type
```

<a id="sym-403510"></a>

## FNiagaraMeshVertexFactory::GetVertexElements

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraMeshVertexFactory.h, строка 152 · prototype

```
void FNiagaraMeshVertexFactory::GetVertexElements(ERHIFeatureLevel::Type FeatureLevel,bool bSupportsManualVertexFetch,FStaticMeshDataType & Data,FVertexDeclarationElementList & Elements)
```

[Разбор связанной реализации](symbols-0404.md#sym-403426)

<a id="sym-403511"></a>

## FNiagaraMeshVertexFactory::SetData

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraMeshVertexFactory.h, строка 157 · prototype

```
void FNiagaraMeshVertexFactory::SetData(FRHICommandListBase & RHICmdList,const FStaticMeshDataType & InData)
```

[Разбор связанной реализации](symbols-0404.md#sym-403427)

Комментарий исходника

```
An implementation of the interface used by TSynchronizedResource to update the resource with new data from the game thread.
```

<a id="sym-403512"></a>

## FNiagaraMeshVertexFactory::SetUniformBuffer

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraMeshVertexFactory.h, строка 162 · function

```
void FNiagaraMeshVertexFactory::SetUniformBuffer(const FNiagaraMeshUniformBufferRef & InMeshParticleUniformBuffer)
```

Выполняет присваивание MeshParticleUniformBuffer из InMeshParticleUniformBuffer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 162–165

```
164 Записывает в MeshParticleUniformBuffer значение InMeshParticleUniformBuffer
```

<a id="sym-403513"></a>

## FNiagaraMeshVertexFactory::GetUniformBuffer

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraMeshVertexFactory.h, строка 170 · function

```
FRHIUniformBuffer * FNiagaraMeshVertexFactory::GetUniformBuffer() const
```

AST · строки 170–173

```
172 Возвращает MeshParticleUniformBuffer
```

<a id="sym-403514"></a>

## FNiagaraMeshVertexFactory::GetTangentsSRV

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraMeshVertexFactory.h, строка 175 · function

```
FRHIShaderResourceView * FNiagaraMeshVertexFactory::GetTangentsSRV() const
```

AST · строки 175–178

```
177 Возвращает Data.TangentsSRV
```

<a id="sym-403515"></a>

## FNiagaraMeshVertexFactory::GetTextureCoordinatesSRV

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraMeshVertexFactory.h, строка 180 · function

```
FRHIShaderResourceView * FNiagaraMeshVertexFactory::GetTextureCoordinatesSRV() const
```

AST · строки 180–183

```
182 Возвращает Data.TextureCoordinatesSRV
```

<a id="sym-403516"></a>

## FNiagaraMeshVertexFactory::GetColorComponentsSRV

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraMeshVertexFactory.h, строка 185 · function

```
FRHIShaderResourceView * FNiagaraMeshVertexFactory::GetColorComponentsSRV() const
```

AST · строки 185–188

```
187 Возвращает Data.ColorComponentsSRV
```

<a id="sym-403517"></a>

## FNiagaraMeshVertexFactory::GetColorIndexMask

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraMeshVertexFactory.h, строка 190 · function

```
uint32 FNiagaraMeshVertexFactory::GetColorIndexMask() const
```

AST · строки 190–193

```
192 Возвращает Data.ColorIndexMask
```

<a id="sym-403518"></a>

## FNiagaraMeshVertexFactory::GetNumTexcoords

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraMeshVertexFactory.h, строка 195 · function

```
int FNiagaraMeshVertexFactory::GetNumTexcoords() const
```

AST · строки 195–198

```
197 Возвращает Data.NumTexCoords
```

<a id="sym-403519"></a>

## FNiagaraMeshVertexFactory::InitRHI

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraMeshVertexFactory.h, строка 201 · prototype

```
void FNiagaraMeshVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0404.md#sym-403422)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-403520"></a>

## FNiagaraMeshVertexFactory::IsPrimitiveIDElementEnabled

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraMeshVertexFactory.h, строка 203 · function

```
bool FNiagaraMeshVertexFactory::IsPrimitiveIDElementEnabled() const
```

AST · строки 203–203

```
203 Возвращает bAddPrimitiveIDElement
```

<a id="sym-403521"></a>

## FNiagaraMeshVertexFactory::EnablePrimitiveIDElement

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraMeshVertexFactory.h, строка 204 · function

```
void FNiagaraMeshVertexFactory::EnablePrimitiveIDElement(bool bEnable)
```

Выполняет присваивание bAddPrimitiveIDElement из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 204–204

```
204 Записывает в bAddPrimitiveIDElement значение bEnable
```

<a id="sym-403522"></a>

## FNiagaraMeshVertexFactory::SetNiagaraMeshFeatureLevel

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraMeshVertexFactory.h, строка 206 · function

```
void FNiagaraMeshVertexFactory::SetNiagaraMeshFeatureLevel(ERHIFeatureLevel::Type InFeatureLevel)
```

Передаёт управление FNiagaraVertexFactoryBase::SetFeatureLevel с аргументами InFeatureLevel. Сам вызов записан как отдельная инструкция.

AST · строки 206–209

```
208 Вызывает FNiagaraVertexFactoryBase::SetFeatureLevel(InFeatureLevel)
```

<a id="sym-403523"></a>

## FNiagaraMeshVertexFactory::IsGPUSceneEnabled

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraMeshVertexFactory.h, строка 211 · prototype

```
bool FNiagaraMeshVertexFactory::IsGPUSceneEnabled(const FStaticShaderPlatform Platform,const FStaticFeatureLevel FeatureLevel)
```

[Разбор связанной реализации](symbols-0404.md#sym-403419)

<a id="sym-403524"></a>

## FNiagaraMeshVertexFactory::GetVertexElements

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraMeshVertexFactory.h, строка 214 · prototype

```
void FNiagaraMeshVertexFactory::GetVertexElements(ERHIFeatureLevel::Type FeatureLevel,bool bSupportsManualVertexFetch,FStaticMeshDataType & Data,FVertexDeclarationElementList & Elements,FVertexStreamList & InOutStreams)
```

[Разбор связанной реализации](symbols-0404.md#sym-403421)

<a id="sym-403525"></a>

## FNiagaraRibbonVertexFactory::FNiagaraRibbonVertexFactory

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraRibbonVertexFactory.h, строка 102 · function

```
FNiagaraRibbonVertexFactory::FNiagaraRibbonVertexFactory(ENiagaraVertexFactoryType InType,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 102–105

```
103 Инициализирует — : FNiagaraVertexFactoryBase(InType, InFeatureLevel) , DataSet(nullptr)
105 Пустое тело функции.
```

<a id="sym-403526"></a>

## FNiagaraRibbonVertexFactory::FNiagaraRibbonVertexFactory

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraRibbonVertexFactory.h, строка 107 · function

```
FNiagaraRibbonVertexFactory::FNiagaraRibbonVertexFactory()
```

AST · строки 107–110

```
108 Инициализирует — : FNiagaraVertexFactoryBase(NVFT_MAX, ERHIFeatureLevel::Num) , DataSet(nullptr)
110 Пустое тело функции.
```

<a id="sym-403527"></a>

## FNiagaraRibbonVertexFactory::ShouldCompilePermutation

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraRibbonVertexFactory.h, строка 115 · prototype

```
bool FNiagaraRibbonVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-0404.md#sym-403443)

Комментарий исходника

```
Should we cache the material's shadertype on this platform with this vertex factory?
```

<a id="sym-403528"></a>

## FNiagaraRibbonVertexFactory::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraRibbonVertexFactory.h, строка 120 · prototype

```
void FNiagaraRibbonVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0404.md#sym-403444)

Комментарий исходника

```
Can be overridden by FVertexFactory subclasses to modify their compile environment just before compilation occurs.
```

<a id="sym-403529"></a>

## FNiagaraRibbonVertexFactory::GetPSOPrecacheVertexFetchElements

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraRibbonVertexFactory.h, строка 125 · prototype

```
void FNiagaraRibbonVertexFactory::GetPSOPrecacheVertexFetchElements(EVertexInputStreamType VertexInputStreamType,FVertexDeclarationElementList & Elements)
```

[Разбор связанной реализации](symbols-0404.md#sym-403445)

Комментарий исходника

```
Get vertex elements used when during PSO precaching materials using this vertex factory type
```

<a id="sym-403530"></a>

## FNiagaraRibbonVertexFactory::InitRHI

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraRibbonVertexFactory.h, строка 128 · prototype

```
void FNiagaraRibbonVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0404.md#sym-403446)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-403531"></a>

## FNiagaraRibbonVertexFactory::SetRibbonUniformBuffer

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraRibbonVertexFactory.h, строка 133 · function

```
void FNiagaraRibbonVertexFactory::SetRibbonUniformBuffer(FNiagaraRibbonUniformBufferRef InSpriteUniformBuffer)
```

Выполняет присваивание NiagaraRibbonUniformBuffer из InSpriteUniformBuffer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 133–136

```
135 Записывает в NiagaraRibbonUniformBuffer значение InSpriteUniformBuffer
```

<a id="sym-403532"></a>

## FNiagaraRibbonVertexFactory::GetRibbonUniformBuffer

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraRibbonVertexFactory.h, строка 141 · function

```
FNiagaraRibbonUniformBufferRef FNiagaraRibbonVertexFactory::GetRibbonUniformBuffer() const
```

AST · строки 141–144

```
143 Возвращает NiagaraRibbonUniformBuffer
```

<a id="sym-403533"></a>

## FNiagaraRibbonVertexFactory::SetVertexBuffer

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraRibbonVertexFactory.h, строка 149 · prototype

```
void FNiagaraRibbonVertexFactory::SetVertexBuffer(const FVertexBuffer * InBuffer,uint32 StreamOffset,uint32 Stride)
```

[Разбор связанной реализации](symbols-0404.md#sym-403447)

Комментарий исходника

```
Set the source vertex buffer.
```

<a id="sym-403534"></a>

## FNiagaraRibbonVertexFactory::SetDynamicParameterBuffer

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraRibbonVertexFactory.h, строка 154 · prototype

```
void FNiagaraRibbonVertexFactory::SetDynamicParameterBuffer(const FVertexBuffer * InDynamicParameterBuffer,int32 ParameterIndex,uint32 StreamOffset,uint32 Stride)
```

[Разбор связанной реализации](symbols-0404.md#sym-403448)

Комментарий исходника

```
Set the source vertex buffer that contains particle dynamic parameter data.
```

<a id="sym-403535"></a>

## FNiagaraSortKeyGenCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraSortingGPU.h, строка 30 · prototype

```
FNiagaraSortKeyGenCS::SHADER_USE_PARAMETER_STRUCT(FNiagaraSortKeyGenCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-403536"></a>

## FNiagaraSortKeyGenCS::SHADER_PARAMETER_SRV

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraSortingGPU.h, строка 39 · prototype

```
FParameters, FNiagaraSortKeyGenCS::SHADER_PARAMETER_SRV(Buffer,NiagaraParticleDataFloat)
```

[Одноимённые определения макроса](macros.md#macro-1787)

<a id="sym-403537"></a>

## FNiagaraSortKeyGenCS::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraSortingGPU.h, строка 81 · prototype

```
void FNiagaraSortKeyGenCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0404.md#sym-403454)

<a id="sym-403538"></a>

## FNiagaraSortKeyGenCS::UseWaveOps

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraSortingGPU.h, строка 83 · prototype

```
bool FNiagaraSortKeyGenCS::UseWaveOps(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-0404.md#sym-403455)

<a id="sym-403539"></a>

## FNiagaraSpriteVertexFactory::FNiagaraSpriteVertexFactory

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraSpriteVertexFactory.h, строка 120 · function

```
FNiagaraSpriteVertexFactory::FNiagaraSpriteVertexFactory(ENiagaraVertexFactoryType InType,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 120–120

```
120 Инициализирует — : FNiagaraVertexFactoryBase(InType, InFeatureLevel)
120 Пустое тело функции.
```

<a id="sym-403540"></a>

## FNiagaraSpriteVertexFactory::FNiagaraSpriteVertexFactory

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraSpriteVertexFactory.h, строка 121 · function

```
FNiagaraSpriteVertexFactory::FNiagaraSpriteVertexFactory()
```

AST · строки 121–121

```
121 Инициализирует — : FNiagaraVertexFactoryBase(NVFT_MAX, ERHIFeatureLevel::Num)
121 Пустое тело функции.
```

<a id="sym-403541"></a>

## FNiagaraSpriteVertexFactory::InitRHI

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraSpriteVertexFactory.h, строка 124 · prototype

```
void FNiagaraSpriteVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0404.md#sym-403471)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-403542"></a>

## FNiagaraSpriteVertexFactory::RendersPrimitivesAsCameraFacingSprites

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraSpriteVertexFactory.h, строка 126 · function

```
bool FNiagaraSpriteVertexFactory::RendersPrimitivesAsCameraFacingSprites() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 126–126

```
126 Возвращает true
```

<a id="sym-403543"></a>

## FNiagaraSpriteVertexFactory::ShouldCompilePermutation

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraSpriteVertexFactory.h, строка 131 · prototype

```
bool FNiagaraSpriteVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-0404.md#sym-403468)

Комментарий исходника

```
Should we cache the material's shadertype on this platform with this vertex factory?
```

<a id="sym-403544"></a>

## FNiagaraSpriteVertexFactory::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraSpriteVertexFactory.h, строка 136 · prototype

```
void FNiagaraSpriteVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0404.md#sym-403469)

Комментарий исходника

```
Can be overridden by FVertexFactory subclasses to modify their compile environment just before compilation occurs.
```

<a id="sym-403545"></a>

## FNiagaraSpriteVertexFactory::GetPSOPrecacheVertexFetchElements

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraSpriteVertexFactory.h, строка 141 · prototype

```
void FNiagaraSpriteVertexFactory::GetPSOPrecacheVertexFetchElements(EVertexInputStreamType VertexInputStreamType,FVertexDeclarationElementList & Elements)
```

[Разбор связанной реализации](symbols-0404.md#sym-403470)

Комментарий исходника

```
Get vertex elements used when during PSO precaching materials using this vertex factory type
```

<a id="sym-403546"></a>

## FNiagaraSpriteVertexFactory::SetTexCoordBuffer

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraSpriteVertexFactory.h, строка 143 · prototype

```
void FNiagaraSpriteVertexFactory::SetTexCoordBuffer(const FVertexBuffer * InTexCoordBuffer)
```

[Разбор связанной реализации](symbols-0404.md#sym-403473)

<a id="sym-403547"></a>

## FNiagaraSpriteVertexFactory::SetSpriteUniformBuffer

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraSpriteVertexFactory.h, строка 145 · function

```
void FNiagaraSpriteVertexFactory::SetSpriteUniformBuffer(const FNiagaraSpriteUniformBufferRef & InSpriteUniformBuffer)
```

Выполняет присваивание SpriteUniformBuffer из InSpriteUniformBuffer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 145–145

```
145 Записывает в SpriteUniformBuffer значение InSpriteUniformBuffer
```

<a id="sym-403548"></a>

## FNiagaraSpriteVertexFactory::GetSpriteUniformBuffer

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraSpriteVertexFactory.h, строка 146 · function

```
FRHIUniformBuffer * FNiagaraSpriteVertexFactory::GetSpriteUniformBuffer() const
```

AST · строки 146–146

```
146 Возвращает SpriteUniformBuffer
```

<a id="sym-403549"></a>

## FNiagaraSpriteVertexFactory::SetCutoutParameters

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraSpriteVertexFactory.h, строка 148 · function

```
void FNiagaraSpriteVertexFactory::SetCutoutParameters(bool bUseSubImage,int32 InNumCutoutVertexPerSubImage)
```

AST · строки 148–152

```
150 Вызывает check((InNumCutoutVertexPerSubImage & 1) == 0)
151 Записывает в CutoutParameters значение InNumCutoutVertexPerSubImage | (bUseSubImage ? 1 : 0)
```

<a id="sym-403550"></a>

## FNiagaraSpriteVertexFactory::GetCutoutParameters

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraSpriteVertexFactory.h, строка 153 · function

```
uint32 FNiagaraSpriteVertexFactory::GetCutoutParameters() const
```

AST · строки 153–153

```
153 Возвращает CutoutParameters
```

<a id="sym-403551"></a>

## FNiagaraSpriteVertexFactory::SetCutoutGeometry

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraSpriteVertexFactory.h, строка 155 · function

```
void FNiagaraSpriteVertexFactory::SetCutoutGeometry(FRHIShaderResourceView * InCutoutGeometrySRV)
```

Выполняет присваивание CutoutGeometrySRV из InCutoutGeometrySRV. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 155–155

```
155 Записывает в CutoutGeometrySRV значение InCutoutGeometrySRV
```

<a id="sym-403552"></a>

## FNiagaraSpriteVertexFactory::GetCutoutGeometrySRV

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraSpriteVertexFactory.h, строка 156 · function

```
FRHIShaderResourceView * FNiagaraSpriteVertexFactory::GetCutoutGeometrySRV() const
```

AST · строки 156–156

```
156 Возвращает CutoutGeometrySRV
```

<a id="sym-403553"></a>

## FNiagaraSpriteVertexFactory::SetSortedIndices

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraSpriteVertexFactory.h, строка 158 · function

```
void FNiagaraSpriteVertexFactory::SetSortedIndices(const FShaderResourceViewRHIRef & InSortedIndicesSRV,uint32 InSortedIndicesOffset)
```

AST · строки 158–162

```
160 Записывает в SortedIndicesSRV значение InSortedIndicesSRV
161 Записывает в SortedIndicesOffset значение InSortedIndicesOffset
```

<a id="sym-403554"></a>

## FNiagaraSpriteVertexFactory::GetSortedIndicesSRV

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraSpriteVertexFactory.h, строка 164 · function

```
FRHIShaderResourceView * FNiagaraSpriteVertexFactory::GetSortedIndicesSRV() const
```

AST · строки 164–164

```
164 Возвращает SortedIndicesSRV
```

<a id="sym-403555"></a>

## FNiagaraSpriteVertexFactory::GetSortedIndicesOffset

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraSpriteVertexFactory.h, строка 165 · function

```
int32 FNiagaraSpriteVertexFactory::GetSortedIndicesOffset() const
```

AST · строки 165–165

```
165 Возвращает SortedIndicesOffset
```

<a id="sym-403556"></a>

## FNiagaraSpriteVertexFactory::SetFacingMode

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraSpriteVertexFactory.h, строка 167 · function

```
void FNiagaraSpriteVertexFactory::SetFacingMode(uint32 InMode)
```

Выполняет присваивание FacingMode из InMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 167–167

```
167 Записывает в FacingMode значение InMode
```

<a id="sym-403557"></a>

## FNiagaraSpriteVertexFactory::GetFacingMode

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraSpriteVertexFactory.h, строка 168 · function

```
uint32 FNiagaraSpriteVertexFactory::GetFacingMode() const
```

AST · строки 168–168

```
168 Возвращает FacingMode
```

<a id="sym-403558"></a>

## FNiagaraSpriteVertexFactory::SetAlignmentMode

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraSpriteVertexFactory.h, строка 170 · function

```
void FNiagaraSpriteVertexFactory::SetAlignmentMode(uint32 InMode)
```

Выполняет присваивание AlignmentMode из InMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 170–170

```
170 Записывает в AlignmentMode значение InMode
```

<a id="sym-403559"></a>

## FNiagaraSpriteVertexFactory::GetAlignmentMode

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraSpriteVertexFactory.h, строка 171 · function

```
uint32 FNiagaraSpriteVertexFactory::GetAlignmentMode() const
```

AST · строки 171–171

```
171 Возвращает AlignmentMode
```

<a id="sym-403560"></a>

## FNiagaraSpriteVertexFactory::SetVertexBufferOverride

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraSpriteVertexFactory.h, строка 173 · function

```
void FNiagaraSpriteVertexFactory::SetVertexBufferOverride(const FVertexBuffer * InVertexBufferOverride)
```

Выполняет присваивание VertexBufferOverride из InVertexBufferOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 173–173

```
173 Записывает в VertexBufferOverride значение InVertexBufferOverride
```

<a id="sym-403561"></a>

## FNiagaraSpriteVertexFactory::SetLooseParameterUniformBuffer

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraSpriteVertexFactory.h, строка 175 · function

```
void FNiagaraSpriteVertexFactory::SetLooseParameterUniformBuffer(FUniformBufferRHIRef InBuffer)
```

Выполняет присваивание LooseParameterUniformBuffer из InBuffer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 175–175

```
175 Записывает в LooseParameterUniformBuffer значение InBuffer
```

<a id="sym-403562"></a>

## FNiagaraSpriteVertexFactory::GetLooseParameterUniformBuffer

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraSpriteVertexFactory.h, строка 176 · function

```
FRHIUniformBuffer * FNiagaraSpriteVertexFactory::GetLooseParameterUniformBuffer() const
```

AST · строки 176–176

```
176 Возвращает LooseParameterUniformBuffer
```

<a id="sym-403563"></a>

## FNiagaraSpriteVertexFactory::InitStreams

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraSpriteVertexFactory.h, строка 180 · prototype

```
void FNiagaraSpriteVertexFactory::InitStreams()
```

[Разбор связанной реализации](symbols-0404.md#sym-403472)

Комментарий исходника

```
Initialize streams for this vertex factory.
```

<a id="sym-403564"></a>

## INiagaraVertexFactoriesModule::StartupModule

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraVertexFactoriesModule.h, строка 15 · function

```
void INiagaraVertexFactoriesModule::StartupModule()
```

AST · строки 15–16

```
16 Пустое тело функции.
```

<a id="sym-403565"></a>

## INiagaraVertexFactoriesModule::ShutdownModule

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraVertexFactoriesModule.h, строка 17 · function

```
void INiagaraVertexFactoriesModule::ShutdownModule()
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-403566"></a>

## FNiagaraNullSortedIndicesVertexBuffer::InitRHI

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraVertexFactory.h, строка 24 · function

```
void FNiagaraNullSortedIndicesVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 24–38

```
26 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex<uint32>(TEXT("FNiagaraNullSortedIndicesVertexBuffer"), 1) .AddUsage(EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource) .SetInitialState(ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVMask) .SetInitActionZeroData();
32 Записывает в VertexBufferRHI значение RHICmdList.CreateBuffer(CreateDesc)
33 Записывает в VertexBufferSRV значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_UINT))
```

<a id="sym-403567"></a>

## FNiagaraNullSortedIndicesVertexBuffer::ReleaseRHI

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraVertexFactory.h, строка 40 · function

```
void FNiagaraNullSortedIndicesVertexBuffer::ReleaseRHI()
```

AST · строки 40–44

```
42 Вызывает VertexBufferSRV.SafeRelease()
43 Вызывает FVertexBuffer::ReleaseRHI()
```

<a id="sym-403568"></a>

## FNiagaraVertexFactoryBase::FNiagaraVertexFactoryBase

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraVertexFactory.h, строка 69 · function

```
FNiagaraVertexFactoryBase::FNiagaraVertexFactoryBase(ENiagaraVertexFactoryType Type,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 69–73

```
70 Инициализирует — : FVertexFactory(InFeatureLevel)
72 Записывает в bNeedsDeclaration значение false
```

<a id="sym-403569"></a>

## FNiagaraVertexFactoryBase::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraVertexFactory.h, строка 75 · function

```
void FNiagaraVertexFactoryBase::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 75–79

```
77 Вызывает FVertexFactory::ModifyCompilationEnvironment(Parameters, OutEnvironment)
78 Вызывает OutEnvironment.SetDefine(TEXT("NIAGARA_PARTICLE_FACTORY"), TEXT("1"))
```

<a id="sym-403570"></a>

## FNiagaraVertexFactoryBase::GetFeatureLevel

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraVertexFactory.h, строка 81 · function

```
ERHIFeatureLevel::Type FNiagaraVertexFactoryBase::GetFeatureLevel() const
```

AST · строки 81–81

```
81 Вызывает check(HasValidFeatureLevel())
81 Возвращает FRenderResource::GetFeatureLevel()
```

<a id="sym-403571"></a>

## FNiagaraVertexFactoryShaderParametersBase::Bind

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraVertexFactory.h, строка 92 · prototype

```
void FNiagaraVertexFactoryShaderParametersBase::Bind(const FShaderParameterMap & ParameterMap)
```

[Разбор связанной реализации](symbols-0404.md#sym-403480)

<a id="sym-403572"></a>

## FNiagaraVertexFactoryShaderParametersBase::GetElementShaderBindings

Plugins/FX/Niagara/Source/NiagaraVertexFactories/Public/NiagaraVertexFactory.h, строка 93 · prototype

```
void FNiagaraVertexFactoryShaderParametersBase::GetElementShaderBindings(const FSceneInterface * Scene,const FSceneView * View,const FMeshMaterialShader * Shader,const EVertexInputStreamType VertexStreamType,ERHIFeatureLevel::Type FeatureLevel,const FVertexFactory * VertexFactory,const FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403481)

<a id="sym-403573"></a>

## ComplexCon

Plugins/FX/NiagaraFluids/Shaders/NiagaraFFT.ush, строка 12 · function

```
float2 ComplexCon(float2 Z)
```

Возвращает результат float2 с аргументами Z.x, -Z.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает float2(Z.x, -Z.y)
```

<a id="sym-403574"></a>

## ComplexMultEqs

Plugins/FX/NiagaraFluids/Shaders/NiagaraFFT.ush, строка 17 · function

```
float2 ComplexMultEqs(float2 ZA,float2 ZB)
```

AST · строки 17–21

```
19 Объявляет — float2 _Tmp = ZA;
20 Возвращает float2(ZA.x * ZB.x - ZA.y * ZB.y, ZA.x * ZB.y + ZA.y * ZB.x)
```

<a id="sym-403575"></a>

## EigenValue

Plugins/FX/NiagaraFluids/Shaders/NiagaraFFT.ush, строка 31 · function

```
float EigenValue(int kx_,int ky_,int Mx,int My,float Pi,float dx)
```

AST · строки 31–34

```
33 Возвращает ( -4 * (pow( sin( Pi * float(kx_) / float(2 * Mx) )/dx, 2) + pow( sin( Pi * float(ky_) / float(2 * My) )/dx, 2)))
```

<a id="sym-403576"></a>

## FNiagaraFluids::StartupModule

Plugins/FX/NiagaraFluids/Source/NiagaraFluids/Private/NiagaraFluids.cpp, строка 14 · prototype

```
void FNiagaraFluids::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-403577"></a>

## FNiagaraFluids::ShutdownModule

Plugins/FX/NiagaraFluids/Source/NiagaraFluids/Private/NiagaraFluids.cpp, строка 15 · prototype

```
void FNiagaraFluids::ShutdownModule()
```

[Разбор связанной реализации](symbols-0404.md#sym-403579)

<a id="sym-403578"></a>

## IMPLEMENT_MODULE

Plugins/FX/NiagaraFluids/Source/NiagaraFluids/Private/NiagaraFluids.cpp, строка 18 · function

```
IMPLEMENT_MODULE(FNiagaraFluids,NiagaraFluids)
```

Границы Ctags · строки 18–25

```
23 Объявляет — FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("NiagaraFluids"))->GetBaseDir(), TEXT("Shaders"));
24 Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/FX/NiagaraFluids"), PluginShaderDir)
```

<a id="sym-403579"></a>

## FNiagaraFluids::ShutdownModule

Plugins/FX/NiagaraFluids/Source/NiagaraFluids/Private/NiagaraFluids.cpp, строка 28 · function

```
void FNiagaraFluids::ShutdownModule()
```

AST · строки 28–32

```
29 Пустое тело функции.
```

<a id="sym-403580"></a>

## INiagaraFluids::Get

Plugins/FX/NiagaraFluids/Source/NiagaraFluids/Public/INiagaraFluids.h, строка 24 · function

```
INiagaraFluids & INiagaraFluids::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked< INiagaraFluids >( "NiagaraFluids" )
```

<a id="sym-403581"></a>

## INiagaraFluids::IsAvailable

Plugins/FX/NiagaraFluids/Source/NiagaraFluids/Public/INiagaraFluids.h, строка 34 · function

```
bool INiagaraFluids::IsAvailable()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().IsModuleLoaded( "NiagaraFluids" )
```

<a id="sym-403582"></a>

## UE::NiagaraInsights::GetEventString

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraAnalyzer.cpp, строка 13 · function

```
FStringView UE::NiagaraInsights::GetEventString(const Trace::IAnalyzer::FEventData & EventData,const ANSICHAR * FieldName)
```

AST · строки 13–18

```
15 Объявляет — FStringView StringView;
16 Вызывает EventData.GetString(FieldName, StringView)
17 Возвращает StringView
```

<a id="sym-403583"></a>

## UE::NiagaraInsights::FNiagaraAnalyzer::FNiagaraAnalyzer

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraAnalyzer.cpp, строка 20 · function

```
UE::NiagaraInsights::FNiagaraAnalyzer::FNiagaraAnalyzer(TraceServices::IAnalysisSession & InSession,FNiagaraProvider & InProvider)
```

AST · строки 20–24

```
21 Инициализирует — : Session(InSession) , Provider(InProvider)
23 Пустое тело функции.
```

<a id="sym-403584"></a>

## UE::NiagaraInsights::FNiagaraAnalyzer::OnAnalysisBegin

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraAnalyzer.cpp, строка 26 · function

```
void UE::NiagaraInsights::FNiagaraAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 26–39

```
28 Объявляет — UE::Trace::IAnalyzer::FInterfaceBuilder& Builder = Context.InterfaceBuilder;
30 Вызывает Builder.RouteEvent(RouteId_SystemPerformance_GT, "NiagaraTrace", "SystemPerformance_GT")
31 Вызывает Builder.RouteEvent(RouteId_SystemPerformance_RT, "NiagaraTrace", "SystemPerformance_RT")
33 Вызывает Builder.RouteEvent(RouteId_ComponentActivate, "NiagaraTrace", "ComponentActivate")
34 Вызывает Builder.RouteEvent(RouteId_ComponentDeactivate, "NiagaraTrace", "ComponentDeactivate")
35 Вызывает Builder.RouteEvent(RouteId_ComponentComplete, "NiagaraTrace", "ComponentComplete")
37 Вызывает Builder.RouteEvent(RouteId_DataChannelPublish, "NiagaraTrace", "DataChannelPublish")
38 Вызывает Builder.RouteEvent(RouteId_DataChannelWrite, "NiagaraTrace", "DataChannelWrite")
```

<a id="sym-403585"></a>

## UE::NiagaraInsights::FNiagaraAnalyzer::OnEvent

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraAnalyzer.cpp, строка 41 · function

```
bool UE::NiagaraInsights::FNiagaraAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 41–145

```
45 Объявляет — const Trace::IAnalyzer::FEventData& EventData = Context.EventData;
46 Объявляет — const double EventTime = Context.EventTime.AsSeconds(EventData.GetValue<uint64>("EventTime"));
48 Объявляет — TraceServices::FAnalysisSessionEditScope _(Session);
49 Выбор ветви — switch (RouteId)
51   Ветка RouteId_SystemPerformance_GT
53     Вызывает Provider.AddSystemPerformance_GT( EventTime, GetEventString(EventData, "SystemName"), EventData.GetValue<uint64>("NumInstances"), Context.EventTime.AsSecondsAbsolute(EventData.GetValue<uint64>("TickGameThreadCycles")), Context.EventTime.AsSecondsAbsolute(EventData.GetValue<uint64>("TickConcurrentCycles")), Context.EventTime.AsSecondsAbsolute(EventData.GetValue<uint64>("FinalizeCycles")), Context.EventTime.AsSecondsAbsolute(EventData.GetValue<uint64>("EndOfFrameCycles")), Context.EventTime.AsSecondsAbsolute(EventData.GetValue<uint64>("ActivationCycles")), Context.EventTime.AsSecondsAbsolute(EventData.GetValue<uint64>("WaitCycles")), EventData.GetValue<uint64>("MemoryBytes") )
65     Выходит из ближайшего цикла или switch — break;
68   Ветка RouteId_SystemPerformance_RT
70     Вызывает Provider.AddSystemPerformance_RT( EventTime, GetEventString(EventData, "SystemName"), EventData.GetValue<uint64>("NumInstances"), Context.EventTime.AsSecondsAbsolute(EventData.GetValue<uint64>("RenderUpdateCycles")), Context.EventTime.AsSecondsAbsolute(EventData.GetValue<uint64>("GetDynamicMeshElementsCycles")), EventData.GetValue<uint64>("GpuNumInstances"), EventData.GetValue<uint64>("GpuTotalMicroseconds") )
79     Выходит из ближайшего цикла или switch — break;
82   Ветка RouteId_ComponentActivate
84     Вызывает Provider.AddComponentActivate( EventTime, GetEventString(EventData, "ComponentName"), EventData.GetValue<bool>("bReset"), EventData.GetValue<bool>("bIsScalabilityCull"), EventData.GetValue<bool>("bAwaitingActivationDueToNotReady") )
91     Выходит из ближайшего цикла или switch — break;
94   Ветка RouteId_ComponentDeactivate
96     Вызывает Provider.AddComponentDeactivate( EventTime, GetEventString(EventData, "ComponentName"), EventData.GetValue<bool>("bImmediate"), EventData.GetValue<bool>("bIsScalabilityCull") )
102     Выходит из ближайшего цикла или switch — break;
105   Ветка RouteId_ComponentComplete
107     Вызывает Provider.AddComponentComplete( EventTime, GetEventString(EventData, "ComponentName"), EventData.GetValue<bool>("bExternalCompletion") )
112     Выходит из ближайшего цикла или switch — break;
115   Ветка RouteId_DataChannelPublish
117     Вызывает Provider.AddDataChannelPublish( EventTime, GetEventString(EventData, "SourceName"), EventData.GetValue<bool>("bGpuRequest"), EventData.GetValue<bool>("bVisibleToGame"), EventData.GetValue<bool>("bVisibleToCPUSims"), EventData.GetValue<bool>("bVisibleToGPUSims"), EventData.GetValue<uint32>("NumInstances"), EventData.GetValue<uint32>("NumInstanceAllocated") )
127     Выходит из ближайшего цикла или switch — break;
130   Ветка RouteId_DataChannelWrite
132     Вызывает Provider.AddDataChannelWrite( EventTime, GetEventString(EventData, "DataChannelName"), GetEventString(EventData, "SourceName"), EventData.GetValue<int32>("NumInstances"), EventData.GetValue<bool>("bVisibleToGame"), EventData.GetValue<bool>("bVisibleToCPU"), EventData.GetValue<bool>("bVisibleToGPU") )
141     Выходит из ближайшего цикла или switch — break;
144 Возвращает true
```

<a id="sym-403586"></a>

## UE::NiagaraInsights::FNiagaraAnalyzer::FNiagaraAnalyzer

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraAnalyzer.h, строка 17 · prototype

```
UE::NiagaraInsights::FNiagaraAnalyzer::FNiagaraAnalyzer(TraceServices::IAnalysisSession & InSession,FNiagaraProvider & InProvider)
```

[Разбор связанной реализации](symbols-0404.md#sym-403583)

<a id="sym-403587"></a>

## UE::NiagaraInsights::FNiagaraAnalyzer::OnAnalysisBegin

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraAnalyzer.h, строка 19 · prototype

```
void UE::NiagaraInsights::FNiagaraAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0404.md#sym-403584)

<a id="sym-403588"></a>

## UE::NiagaraInsights::FNiagaraAnalyzer::OnAnalysisEnd

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraAnalyzer.h, строка 20 · function

```
void UE::NiagaraInsights::FNiagaraAnalyzer::OnAnalysisEnd()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-403589"></a>

## UE::NiagaraInsights::FNiagaraAnalyzer::OnEvent

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraAnalyzer.h, строка 21 · prototype

```
bool UE::NiagaraInsights::FNiagaraAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0404.md#sym-403585)

<a id="sym-403590"></a>

## UE::NiagaraInsights::INSIGHTS_IMPLEMENT_RTTI

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraDataChannelTrack.cpp, строка 19 · function

```
UE::NiagaraInsights::INSIGHTS_IMPLEMENT_RTTI(FNiagaraDataChannelTrack)
```

Границы Ctags · строки 19–44

```
25 Объявляет — constexpr double NumEventTypes = 2.0;
27 Обновляет EnabledOptions операцией = //EGraphOptions::ShowDebugInfo | с EGraphOptions::ShowPoints | EGraphOptions::ShowLines | EGraphOptions::ShowPolygon | EGraphOptions::ShowVerticalAxisGrid | EGraphOptions::ShowHeader
34 Вызывает SetValidLocations(ETimingTrackLocation::Scrollable | ETimingTrackLocation::TopDocked | ETimingTrackLocation::BottomDocked)
35 Вызывает SetHeight(NumEventTypes * 10.0)
37 Объявляет — TSharedRef<FGraphSeries> GraphSeries = MakeShared<FGraphSeries>();
38 Вызывает GraphSeries->SetName(TEXT("Events"))
39 Вызывает GraphSeries->SetColor(Common::Color_MemoryCostTotal)
40 Вызывает GraphSeries->SetBaselineY(GetHeight())
41 Вызывает GraphSeries->SetScaleY(GetHeight() / (NumEventTypes + 1.0))
42 Вызывает GraphSeries->EnableAutoZoom()
43 Вызывает GetSeries().Add(GraphSeries)
```

<a id="sym-403591"></a>

## UE::NiagaraInsights::FNiagaraDataChannelTrack::Update

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraDataChannelTrack.cpp, строка 46 · function

```
void UE::NiagaraInsights::FNiagaraDataChannelTrack::Update(const ITimingTrackUpdateContext & Context)
```

AST · строки 46–72

```
48 Вызывает Super::Update(Context)
50 Объявляет — const FNiagaraProvider* Provider = SharedData.GetAnalysisSession().ReadProvider<FNiagaraProvider>(FNiagaraProvider::GetProviderName());
51 Если (Provider == nullptr)
53   Завершает вызов без значения
56 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
58 Объявляет — const TSharedPtr<FGraphSeries> GraphSeries = GetSeries()[0];
59 Если (GraphSeries->IsVisible())
61   Объявляет — FGraphTrackBuilder Builder(*this, *GraphSeries, Viewport);
62   Вызывает Provider->EnumerateDataChannelEvent( Viewport.GetStartTime(), Viewport.GetEndTime(), [&Builder, &GraphSeries](const FDataChannelEvent& DataChannelEvent) { const double Offset = double(DataChannelEvent.Payload.GetIndex()) + 0.5; Builder.AddEvent(DataChannelEvent.Time, 0.0, Offset, false); } )
```

<a id="sym-403592"></a>

## UE::NiagaraInsights::FNiagaraDataChannelTrack::Update::__anon8deb7c6f0102

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraDataChannelTrack.cpp, строка 66 · function

```
UE::NiagaraInsights::FNiagaraDataChannelTrack::Update::__anon8deb7c6f0102(const FDataChannelEvent& DataChannelEvent)
```

Лямбда AST · строки 66–69

```
65 Захват лямбды — [&Builder, &GraphSeries]
67 Объявляет — const double Offset = double(DataChannelEvent.Payload.GetIndex()) + 0.5;
68 Вызывает Builder.AddEvent(DataChannelEvent.Time, 0.0, Offset, false)
```

<a id="sym-403593"></a>

## UE::NiagaraInsights::FNiagaraDataChannelTrack::InitTooltip

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraDataChannelTrack.cpp, строка 74 · function

```
void UE::NiagaraInsights::FNiagaraDataChannelTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

AST · строки 74–134

```
76 Если (!InTooltipEvent.CheckTrack(this) || !InTooltipEvent.Is<FGraphTrackEvent>())
78   Завершает вызов без значения
81 Объявляет — const FGraphTrackEvent& GraphEvent = InTooltipEvent.As<FGraphTrackEvent>();
82 Объявляет — const TSharedRef<const FGraphSeries> HoveredSeries = GraphEvent.GetSeries();
84 Объявляет — const FNiagaraProvider* Provider = SharedData.GetAnalysisSession().ReadProvider<FNiagaraProvider>(FNiagaraProvider::GetProviderName());
85 Если (Provider == nullptr)
87   Завершает вызов без значения
90 Вызывает InOutTooltip.ResetContent()
91 Вызывает InOutTooltip.AddTitle(HoveredSeries->GetName().ToString(), HoveredSeries->GetColor())
93 Объявляет — const double EventTime = GraphEvent.GetStartTime();
94 Объявляет — constexpr double TimeTolerance = 1e-9;
96 Вызывает Provider->EnumerateDataChannelEvent( EventTime - TimeTolerance, EventTime + TimeTolerance, [&InOutTooltip](const FDataChannelEvent& DataChannelEvent) { switch (DataChannelEvent.Payload.GetIndex()) { case 0: { const FDataChannelEvent::FPublish& Payload = DataChannelEvent.Payload.Get<FDataChannelEvent::FPublish>(); InOutTooltip.AddNameValueTextLine(TEXT("Publish"), TEXT("")); InOutTooltip.AddNameValueTextLine(TEXT("SourceName"), Payload.SourceName.IsEmpty() ? TEXT("<No Data>") : Payload.SourceName); InOutTooltip.AddNameValueTextLine(TEXT("bGpuRequest"), LexToString(Payload.bGpuRequest)); InOutTooltip.AddNameValueTextLine(TEXT("bVisibleToGame"), LexToString(Payload.bVisibleToGame)); InOutTooltip.AddNameValueTextLine(TEXT("bVisibleToCPUSims"), LexToString(Payload.bVisibleToCPUSims)); InOutTooltip.AddNameValueTextLine(TEXT("bVisibleToGPUSims"), LexToString(Payload.bVisibleToGPUSims)); InOutTooltip.AddNameValueTextLine(TEXT("NumInstances"), LexToString(Payload.NumInstances)); InOutTooltip.AddNameValueTextLine(TEXT("NumInstanceAllocated"), LexToString(Payload.NumInstanceAllocated)); break; } case 1: { const FDataChannelEvent::FWrite& Payload = DataChannelEvent.Payload.Get<FDataChannelEvent::FWrite>(); InOutTooltip.AddNameValueTextLine(TEXT("Write"), TEXT("")); InOutTooltip.AddNameValueTextLine(TEXT("DataChannelName"), Payload.DataChannelName); InOutTooltip.AddNameValueTextLine(TEXT("SourceName"), Payload.SourceName.IsEmpty() ? TEXT("<No Data>") : *Payload.SourceName); InOutTooltip.AddNameValueTextLine(TEXT("NumInstances"), LexToString(Payload.NumInstances)); InOutTooltip.AddNameValueTextLine(TEXT("bVisibleToGame"), LexToString(Payload.bVisibleToGame)); InOutTooltip.AddNameValueTextLine(TEXT("bVisibleToCPU"), LexToString(Payload.bVisibleToCPU)); InOutTooltip.AddNameValueTextLine(TEXT("bVisibleToGPU"), LexToString(Payload.bVisibleToGPU)); break; } } } )
133 Вызывает InOutTooltip.UpdateLayout()
```

<a id="sym-403594"></a>

## UE::NiagaraInsights::FNiagaraDataChannelTrack::InitTooltip::__anon8deb7c6f0202

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraDataChannelTrack.cpp, строка 100 · function

```
UE::NiagaraInsights::FNiagaraDataChannelTrack::InitTooltip::__anon8deb7c6f0202(const FDataChannelEvent& DataChannelEvent)
```

Лямбда AST · строки 100–130

```
99 Захват лямбды — [&InOutTooltip]
101 Выбор ветви — switch (DataChannelEvent.Payload.GetIndex())
103   Ветка 0
105     Объявляет — const FDataChannelEvent::FPublish& Payload = DataChannelEvent.Payload.Get<FDataChannelEvent::FPublish>();
106     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Publish"), TEXT(""))
107     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("SourceName"), Payload.SourceName.IsEmpty() ? TEXT("<No Data>") : Payload.SourceName)
108     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("bGpuRequest"), LexToString(Payload.bGpuRequest))
109     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("bVisibleToGame"), LexToString(Payload.bVisibleToGame))
110     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("bVisibleToCPUSims"), LexToString(Payload.bVisibleToCPUSims))
111     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("bVisibleToGPUSims"), LexToString(Payload.bVisibleToGPUSims))
112     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("NumInstances"), LexToString(Payload.NumInstances))
113     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("NumInstanceAllocated"), LexToString(Payload.NumInstanceAllocated))
114     Выходит из ближайшего цикла или switch — break;
117   Ветка 1
119     Объявляет — const FDataChannelEvent::FWrite& Payload = DataChannelEvent.Payload.Get<FDataChannelEvent::FWrite>();
120     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Write"), TEXT(""))
121     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("DataChannelName"), Payload.DataChannelName)
122     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("SourceName"), Payload.SourceName.IsEmpty() ? TEXT("<No Data>") : *Payload.SourceName)
123     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("NumInstances"), LexToString(Payload.NumInstances))
124     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("bVisibleToGame"), LexToString(Payload.bVisibleToGame))
125     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("bVisibleToCPU"), LexToString(Payload.bVisibleToCPU))
126     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("bVisibleToGPU"), LexToString(Payload.bVisibleToGPU))
127     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-403595"></a>

## UE::NiagaraInsights::FNiagaraDataChannelTrack::FNiagaraDataChannelTrack

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraDataChannelTrack.h, строка 19 · prototype

```
UE::NiagaraInsights::FNiagaraDataChannelTrack::FNiagaraDataChannelTrack(const FNiagaraTimingViewSession & InSharedData)
```

Реализация для этой записи пока не установлена.

<a id="sym-403596"></a>

## UE::NiagaraInsights::FNiagaraDataChannelTrack::Update

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraDataChannelTrack.h, строка 22 · prototype

```
void UE::NiagaraInsights::FNiagaraDataChannelTrack::Update(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0404.md#sym-403591)

Комментарий исходника

```
BEGIN: FGraphTrack interface
```

<a id="sym-403597"></a>

## UE::NiagaraInsights::FNiagaraDataChannelTrack::InitTooltip

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraDataChannelTrack.h, строка 23 · prototype

```
void UE::NiagaraInsights::FNiagaraDataChannelTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403593)

<a id="sym-403598"></a>

## UE::NiagaraInsights::FNiagaraInsightsComponent::Initialize

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInsightsComponent.cpp, строка 21 · function

```
void UE::NiagaraInsights::FNiagaraInsightsComponent::Initialize(IUnrealInsightsModule & InsightsModule)
```

AST · строки 21–24

```
22 Пустое тело функции.
```

<a id="sym-403599"></a>

## UE::NiagaraInsights::FNiagaraInsightsComponent::Shutdown

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInsightsComponent.cpp, строка 26 · function

```
void UE::NiagaraInsights::FNiagaraInsightsComponent::Shutdown()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-403600"></a>

## UE::NiagaraInsights::FNiagaraInsightsComponent::RegisterMajorTabs

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInsightsComponent.cpp, строка 30 · function

```
void UE::NiagaraInsights::FNiagaraInsightsComponent::RegisterMajorTabs(IUnrealInsightsModule & InsightsModule)
```

AST · строки 30–36

```
33 Объявляет — FOnRegisterMajorTabExtensions& Delegate = InsightsModule.OnRegisterMajorTabExtension(FInsightsManagerTabs::TimingProfilerTabId);
35 Записывает в ExtensionDelegateHandle значение Delegate.AddRaw(this, &FNiagaraInsightsComponent::OnRegisterTimingProfilerTabExtensions)
```

<a id="sym-403601"></a>

## UE::NiagaraInsights::FNiagaraInsightsComponent::UnregisterMajorTabs

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInsightsComponent.cpp, строка 38 · function

```
void UE::NiagaraInsights::FNiagaraInsightsComponent::UnregisterMajorTabs()
```

AST · строки 38–50

```
40 Если (ExtensionDelegateHandle.IsValid() && FModuleManager::Get().IsModuleLoaded("TraceInsights"))
42   Объявляет — IUnrealInsightsModule& InsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
43   Объявляет — FOnRegisterMajorTabExtensions* Delegate = InsightsModule.FindMajorTabLayoutExtension(FInsightsManagerTabs::TimingProfilerTabId);
44   Если (Delegate)
46     Вызывает Delegate->Remove(ExtensionDelegateHandle)
49 Вызывает ExtensionDelegateHandle.Reset()
```

<a id="sym-403602"></a>

## UE::NiagaraInsights::FNiagaraInsightsComponent::OnRegisterTimingProfilerTabExtensions

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInsightsComponent.cpp, строка 54 · function

```
void UE::NiagaraInsights::FNiagaraInsightsComponent::OnRegisterTimingProfilerTabExtensions(FInsightsMajorTabExtender & Extender)
```

AST · строки 54–71

```
57 Объявляет — FMinorTabConfig& TabConfig = Extender.AddMinorTabConfig();
58 Записывает в TabConfig.TabId значение FNiagaraInsightsTabs::RangeStatsViewID
59 Записывает в TabConfig.TabLabel значение LOCTEXT("NiagaraStatsTabTitle", "Niagara Stats")
60 Записывает в TabConfig.TabTooltip значение LOCTEXT("NiagaraStatsTabTooltip", "Shows top-5 Niagara systems by various metrics for the selected time range.")
62 Записывает в TabConfig.OnSpawnTab значение FOnSpawnTab::CreateRaw(this, &FNiagaraInsightsComponent::SpawnTab_RangeStatsView)
66 Вызывает Extender.GetLayoutExtender().ExtendLayout( FTimingProfilerTabs::TimersID, ELayoutExtensionPosition::After, FTabManager::FTab(FNiagaraInsightsTabs::RangeStatsViewID, ETabState::OpenedTab) )
```

<a id="sym-403603"></a>

## UE::NiagaraInsights::FNiagaraInsightsComponent::SpawnTab_RangeStatsView

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInsightsComponent.cpp, строка 73 · function

```
TSharedRef<SDockTab> UE::NiagaraInsights::FNiagaraInsightsComponent::SpawnTab_RangeStatsView(const FSpawnTabArgs & Args)
```

AST · строки 73–81

```
75 Возвращает SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SNew(SNiagaraRangeStatsView) ]
```

<a id="sym-403604"></a>

## UE::NiagaraInsights::FNiagaraInsightsComponent::Initialize

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInsightsComponent.h, строка 25 · prototype

```
void UE::NiagaraInsights::FNiagaraInsightsComponent::Initialize(IUnrealInsightsModule & InsightsModule)
```

[Разбор связанной реализации](symbols-0404.md#sym-403598)

Комментарий исходника

```
~ Begin IInsightsComponent interface
```

<a id="sym-403605"></a>

## UE::NiagaraInsights::FNiagaraInsightsComponent::Shutdown

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInsightsComponent.h, строка 26 · prototype

```
void UE::NiagaraInsights::FNiagaraInsightsComponent::Shutdown()
```

[Разбор связанной реализации](symbols-0404.md#sym-403599)

<a id="sym-403606"></a>

## UE::NiagaraInsights::FNiagaraInsightsComponent::RegisterMajorTabs

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInsightsComponent.h, строка 27 · prototype

```
void UE::NiagaraInsights::FNiagaraInsightsComponent::RegisterMajorTabs(IUnrealInsightsModule & InsightsModule)
```

[Разбор связанной реализации](symbols-0404.md#sym-403600)

<a id="sym-403607"></a>

## UE::NiagaraInsights::FNiagaraInsightsComponent::UnregisterMajorTabs

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInsightsComponent.h, строка 28 · prototype

```
void UE::NiagaraInsights::FNiagaraInsightsComponent::UnregisterMajorTabs()
```

[Разбор связанной реализации](symbols-0404.md#sym-403601)

<a id="sym-403608"></a>

## UE::NiagaraInsights::FNiagaraInsightsComponent::OnRegisterTimingProfilerTabExtensions

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInsightsComponent.h, строка 32 · prototype

```
void UE::NiagaraInsights::FNiagaraInsightsComponent::OnRegisterTimingProfilerTabExtensions(FInsightsMajorTabExtender & Extender)
```

[Разбор связанной реализации](symbols-0404.md#sym-403602)

<a id="sym-403609"></a>

## UE::NiagaraInsights::FNiagaraInsightsComponent::SpawnTab_RangeStatsView

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInsightsComponent.h, строка 34 · prototype

```
TSharedRef<SDockTab> UE::NiagaraInsights::FNiagaraInsightsComponent::SpawnTab_RangeStatsView(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0404.md#sym-403603)

<a id="sym-403610"></a>

## UE::NiagaraInsights::FNiagaraInsightsModule::StartupModule

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInsightsModule.cpp, строка 13 · function

```
void UE::NiagaraInsights::FNiagaraInsightsModule::StartupModule()
```

AST · строки 13–25

```
15 Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, &TraceModule)
16 Вызывает IModularFeatures::Get().RegisterModularFeature(UE::Insights::Timing::TimingViewExtenderFeatureName, &TimingViewExtender)
19 Вызывает TryRegisterInsightsComponent()
20 Если (!InsightsComponent.IsValid())
22   Записывает в ModuleChangedHandle значение FModuleManager::Get().OnModulesChanged().AddRaw( this, &FNiagaraInsightsModule::OnModulesChanged)
```

<a id="sym-403611"></a>

## UE::NiagaraInsights::FNiagaraInsightsModule::TryRegisterInsightsComponent

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInsightsModule.cpp, строка 27 · function

```
void UE::NiagaraInsights::FNiagaraInsightsModule::TryRegisterInsightsComponent()
```

AST · строки 27–40

```
29 Если (InsightsComponent.IsValid())
31   Завершает вызов без значения
33 Если (!FModuleManager::Get().IsModuleLoaded("TraceInsights"))
35   Завершает вызов без значения
37 Объявляет — IUnrealInsightsModule& InsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
38 Записывает в InsightsComponent значение MakeShared<FNiagaraInsightsComponent>()
39 Вызывает InsightsModule.RegisterComponent(InsightsComponent)
```

<a id="sym-403612"></a>

## UE::NiagaraInsights::FNiagaraInsightsModule::OnModulesChanged

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInsightsModule.cpp, строка 42 · function

```
void UE::NiagaraInsights::FNiagaraInsightsModule::OnModulesChanged(FName ModuleName,EModuleChangeReason Reason)
```

AST · строки 42–51

```
44 Если (ModuleName == "TraceInsights" && Reason == EModuleChangeReason::ModuleLoaded)
46   Вызывает TryRegisterInsightsComponent()
48   Вызывает FModuleManager::Get().OnModulesChanged().Remove(ModuleChangedHandle)
49   Вызывает ModuleChangedHandle.Reset()
```

<a id="sym-403613"></a>

## UE::NiagaraInsights::FNiagaraInsightsModule::ShutdownModule

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInsightsModule.cpp, строка 53 · function

```
void UE::NiagaraInsights::FNiagaraInsightsModule::ShutdownModule()
```

AST · строки 53–70

```
55 Если (ModuleChangedHandle.IsValid())
57   Вызывает FModuleManager::Get().OnModulesChanged().Remove(ModuleChangedHandle)
58   Вызывает ModuleChangedHandle.Reset()
61 Если (InsightsComponent.IsValid() && FModuleManager::Get().IsModuleLoaded("TraceInsights"))
63   Объявляет — IUnrealInsightsModule& InsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
64   Вызывает InsightsModule.UnregisterComponent(InsightsComponent)
66 Вызывает InsightsComponent.Reset()
68 Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, &TraceModule)
69 Вызывает IModularFeatures::Get().UnregisterModularFeature(UE::Insights::Timing::TimingViewExtenderFeatureName, &TimingViewExtender)
```

<a id="sym-403614"></a>

## UE::NiagaraInsights::FNiagaraInsightsModule::Get

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInsightsModule.cpp, строка 72 · function

```
FNiagaraInsightsModule & UE::NiagaraInsights::FNiagaraInsightsModule::Get()
```

Границы Ctags · строки 72–75

```
74 Возвращает FModuleManager::LoadModuleChecked<FNiagaraInsightsModule>("NiagaraInsights")
```

<a id="sym-403615"></a>

## IMPLEMENT_MODULE

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInsightsModule.cpp, строка 79 · prototype

```
IMPLEMENT_MODULE(UE::NiagaraInsights::FNiagaraInsightsModule,NiagaraInsights)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-403616"></a>

## UE::NiagaraInsights::FNiagaraInsightsModule::StartupModule

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInsightsModule.h, строка 19 · prototype

```
void UE::NiagaraInsights::FNiagaraInsightsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0404.md#sym-403610)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-403617"></a>

## UE::NiagaraInsights::FNiagaraInsightsModule::ShutdownModule

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInsightsModule.h, строка 20 · prototype

```
void UE::NiagaraInsights::FNiagaraInsightsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0404.md#sym-403613)

<a id="sym-403618"></a>

## UE::NiagaraInsights::FNiagaraInsightsModule::Get

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInsightsModule.h, строка 23 · prototype

```
FNiagaraInsightsModule & UE::NiagaraInsights::FNiagaraInsightsModule::Get()
```

[Разбор связанной реализации](symbols-0404.md#sym-403614)

<a id="sym-403619"></a>

## UE::NiagaraInsights::FNiagaraInsightsModule::GetTimingViewExtender

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInsightsModule.h, строка 25 · function

```
FNiagaraTimingViewExtender & UE::NiagaraInsights::FNiagaraInsightsModule::GetTimingViewExtender()
```

Границы Ctags · строки 25–25

```
25 Возвращает TimingViewExtender
```

<a id="sym-403620"></a>

## UE::NiagaraInsights::FNiagaraInsightsModule::TryRegisterInsightsComponent

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInsightsModule.h, строка 28 · prototype

```
void UE::NiagaraInsights::FNiagaraInsightsModule::TryRegisterInsightsComponent()
```

[Разбор связанной реализации](symbols-0404.md#sym-403611)

<a id="sym-403621"></a>

## UE::NiagaraInsights::FNiagaraInsightsModule::OnModulesChanged

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInsightsModule.h, строка 29 · prototype

```
void UE::NiagaraInsights::FNiagaraInsightsModule::OnModulesChanged(FName ModuleName,EModuleChangeReason Reason)
```

[Разбор связанной реализации](symbols-0404.md#sym-403612)

<a id="sym-403622"></a>

## UE::NiagaraInsights::INSIGHTS_IMPLEMENT_RTTI

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInstanceLifecycleTrack.cpp, строка 19 · function

```
UE::NiagaraInsights::INSIGHTS_IMPLEMENT_RTTI(FNiagaraInstanceLifecycleTrack)
```

Границы Ctags · строки 19–44

```
25 Объявляет — constexpr double NumEventTypes = 3.0;
27 Обновляет EnabledOptions операцией = //EGraphOptions::ShowDebugInfo | с EGraphOptions::ShowPoints | EGraphOptions::ShowLines | EGraphOptions::ShowPolygon | EGraphOptions::ShowVerticalAxisGrid | EGraphOptions::ShowHeader
34 Вызывает SetValidLocations(ETimingTrackLocation::Scrollable | ETimingTrackLocation::TopDocked | ETimingTrackLocation::BottomDocked)
35 Вызывает SetHeight(NumEventTypes * 10.0)
37 Объявляет — TSharedRef<FGraphSeries> GraphSeries = MakeShared<FGraphSeries>();
38 Вызывает GraphSeries->SetName(TEXT("Events"))
39 Вызывает GraphSeries->SetColor(Common::Color_GTCostTotal)
40 Вызывает GraphSeries->SetBaselineY(GetHeight())
41 Вызывает GraphSeries->SetScaleY(GetHeight() / (NumEventTypes + 1.0))
42 Вызывает GraphSeries->EnableAutoZoom()
43 Вызывает GetSeries().Add(GraphSeries)
```

<a id="sym-403623"></a>

## UE::NiagaraInsights::FNiagaraInstanceLifecycleTrack::Update

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInstanceLifecycleTrack.cpp, строка 46 · function

```
void UE::NiagaraInsights::FNiagaraInstanceLifecycleTrack::Update(const ITimingTrackUpdateContext & Context)
```

AST · строки 46–72

```
48 Вызывает Super::Update(Context)
50 Объявляет — const FNiagaraProvider* Provider = SharedData.GetAnalysisSession().ReadProvider<FNiagaraProvider>(FNiagaraProvider::GetProviderName());
51 Если (Provider == nullptr)
53   Завершает вызов без значения
56 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
58 Объявляет — const TSharedPtr<FGraphSeries> GraphSeries = GetSeries()[0];
59 Если (GraphSeries->IsVisible())
61   Объявляет — FGraphTrackBuilder Builder(*this, *GraphSeries, Viewport);
62   Вызывает Provider->EnumerateComponentEvent( Viewport.GetStartTime(), Viewport.GetEndTime(), [&Builder, &GraphSeries](const FLifetimeEvent& LifetimeEvent) { const double Offset = double(LifetimeEvent.Payload.GetIndex()) + 0.5; Builder.AddEvent(LifetimeEvent.Time, 0.0, Offset, false); } )
```

<a id="sym-403624"></a>

## UE::NiagaraInsights::FNiagaraInstanceLifecycleTrack::Update::__anon1d1a68610102

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInstanceLifecycleTrack.cpp, строка 66 · function

```
UE::NiagaraInsights::FNiagaraInstanceLifecycleTrack::Update::__anon1d1a68610102(const FLifetimeEvent& LifetimeEvent)
```

Лямбда AST · строки 66–69

```
65 Захват лямбды — [&Builder, &GraphSeries]
67 Объявляет — const double Offset = double(LifetimeEvent.Payload.GetIndex()) + 0.5;
68 Вызывает Builder.AddEvent(LifetimeEvent.Time, 0.0, Offset, false)
```

<a id="sym-403625"></a>

## UE::NiagaraInsights::FNiagaraInstanceLifecycleTrack::InitTooltip

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInstanceLifecycleTrack.cpp, строка 74 · function

```
void UE::NiagaraInsights::FNiagaraInstanceLifecycleTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

AST · строки 74–140

```
76 Если (!InTooltipEvent.CheckTrack(this) || !InTooltipEvent.Is<FGraphTrackEvent>())
78   Завершает вызов без значения
81 Объявляет — const FGraphTrackEvent& GraphEvent = InTooltipEvent.As<FGraphTrackEvent>();
82 Объявляет — const TSharedRef<const FGraphSeries> HoveredSeries = GraphEvent.GetSeries();
84 Объявляет — const FNiagaraProvider* Provider = SharedData.GetAnalysisSession().ReadProvider<FNiagaraProvider>(FNiagaraProvider::GetProviderName());
85 Если (Provider == nullptr)
87   Завершает вызов без значения
90 Вызывает InOutTooltip.ResetContent()
91 Вызывает InOutTooltip.AddTitle(HoveredSeries->GetName().ToString(), HoveredSeries->GetColor())
93 Объявляет — const double EventTime = GraphEvent.GetStartTime();
94 Объявляет — constexpr double TimeTolerance = 1e-9;
96 Вызывает Provider->EnumerateComponentEvent( EventTime - TimeTolerance, EventTime + TimeTolerance, [&InOutTooltip](const FLifetimeEvent& LifetimeEvent) { switch (LifetimeEvent.Payload.GetIndex()) { case 0: { const FLifetimeEvent::FActivate& Payload = LifetimeEvent.Payload.Get<FLifetimeEvent::FActivate>(); InOutTooltip.AddNameValueTextLine(TEXT("Activate"), TEXT("")); InOutTooltip.AddNameValueTextLine(TEXT("Component"), LifetimeEvent.ComponentName); InOutTooltip.AddNameValueTextLine(TEXT("System"), LifetimeEvent.SystemName); InOutTooltip.AddNameValueTextLine(TEXT("bReset"), LexToString(Payload.bReset)); InOutTooltip.AddNameValueTextLine(TEXT("bIsScalabilityCull"), LexToString(Payload.bIsScalabilityCull)); InOutTooltip.AddNameValueTextLine(TEXT("bAwaitingActivationDueToNotReady"), LexToString(Payload.bAwaitingActivationDueToNotReady)); break; } case 1: { const FLifetimeEvent::FDeactivate& Payload = LifetimeEvent.Payload.Get<FLifetimeEvent::FDeactivate>(); InOutTooltip.AddNameValueTextLine(TEXT("DeActivate"), TEXT("")); InOutTooltip.AddNameValueTextLine(TEXT("Component"), LifetimeEvent.ComponentName); InOutTooltip.AddNameValueTextLine(TEXT("System"), LifetimeEvent.SystemName); InOutTooltip.AddNameValueTextLine(TEXT("bImmediate"), LexToString(Payload.bImmediate)); InOutTooltip.AddNameValueTextLine(TEXT("bIsScalabilityCull"), LexToString(Payload.bIsScalabilityCull)); break; } case 2: { const FLifetimeEvent::FComplete& Payload = LifetimeEvent.Payload.Get<FLifetimeEvent::FComplete>(); InOutTooltip.AddNameValueTextLine(TEXT("Complete"), TEXT("")); InOutTooltip.AddNameValueTextLine(TEXT("Component"), LifetimeEvent.ComponentName); InOutTooltip.AddNameValueTextLine(TEXT("System"), LifetimeEvent.SystemName); InOutTooltip.AddNameValueTextLine(TEXT("bExternalCompletion"), LexToString(Payload.bExternalCompletion)); break; } } } )
139 Вызывает InOutTooltip.UpdateLayout()
```

<a id="sym-403626"></a>

## UE::NiagaraInsights::FNiagaraInstanceLifecycleTrack::InitTooltip::__anon1d1a68610202

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInstanceLifecycleTrack.cpp, строка 100 · function

```
UE::NiagaraInsights::FNiagaraInstanceLifecycleTrack::InitTooltip::__anon1d1a68610202(const FLifetimeEvent& LifetimeEvent)
```

Лямбда AST · строки 100–136

```
99 Захват лямбды — [&InOutTooltip]
101 Выбор ветви — switch (LifetimeEvent.Payload.GetIndex())
103   Ветка 0
105     Объявляет — const FLifetimeEvent::FActivate& Payload = LifetimeEvent.Payload.Get<FLifetimeEvent::FActivate>();
106     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Activate"), TEXT(""))
107     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Component"), LifetimeEvent.ComponentName)
108     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("System"), LifetimeEvent.SystemName)
109     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("bReset"), LexToString(Payload.bReset))
110     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("bIsScalabilityCull"), LexToString(Payload.bIsScalabilityCull))
111     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("bAwaitingActivationDueToNotReady"), LexToString(Payload.bAwaitingActivationDueToNotReady))
112     Выходит из ближайшего цикла или switch — break;
115   Ветка 1
117     Объявляет — const FLifetimeEvent::FDeactivate& Payload = LifetimeEvent.Payload.Get<FLifetimeEvent::FDeactivate>();
118     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("DeActivate"), TEXT(""))
119     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Component"), LifetimeEvent.ComponentName)
120     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("System"), LifetimeEvent.SystemName)
121     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("bImmediate"), LexToString(Payload.bImmediate))
122     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("bIsScalabilityCull"), LexToString(Payload.bIsScalabilityCull))
123     Выходит из ближайшего цикла или switch — break;
126   Ветка 2
128     Объявляет — const FLifetimeEvent::FComplete& Payload = LifetimeEvent.Payload.Get<FLifetimeEvent::FComplete>();
129     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Complete"), TEXT(""))
130     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Component"), LifetimeEvent.ComponentName)
131     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("System"), LifetimeEvent.SystemName)
132     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("bExternalCompletion"), LexToString(Payload.bExternalCompletion))
133     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-403627"></a>

## UE::NiagaraInsights::FNiagaraInstanceLifecycleTrack::FNiagaraInstanceLifecycleTrack

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInstanceLifecycleTrack.h, строка 19 · prototype

```
UE::NiagaraInsights::FNiagaraInstanceLifecycleTrack::FNiagaraInstanceLifecycleTrack(const FNiagaraTimingViewSession & InSharedData)
```

Реализация для этой записи пока не установлена.

<a id="sym-403628"></a>

## UE::NiagaraInsights::FNiagaraInstanceLifecycleTrack::Update

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInstanceLifecycleTrack.h, строка 22 · prototype

```
void UE::NiagaraInsights::FNiagaraInstanceLifecycleTrack::Update(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0404.md#sym-403623)

Комментарий исходника

```
BEGIN: FGraphTrack interface
```

<a id="sym-403629"></a>

## UE::NiagaraInsights::FNiagaraInstanceLifecycleTrack::InitTooltip

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraInstanceLifecycleTrack.h, строка 23 · prototype

```
void UE::NiagaraInsights::FNiagaraInstanceLifecycleTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403625)

<a id="sym-403630"></a>

## UE::NiagaraInsights::INSIGHTS_IMPLEMENT_RTTI

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraPerformanceGraphTrack.cpp, строка 19 · function

```
UE::NiagaraInsights::INSIGHTS_IMPLEMENT_RTTI(FNiagaraPerformanceGraphTrack)
```

Границы Ctags · строки 19–64

```
25 Обновляет EnabledOptions операцией = //EGraphOptions::ShowDebugInfo | с EGraphOptions::ShowPoints | EGraphOptions::ShowLines | EGraphOptions::ShowPolygon | EGraphOptions::ShowVerticalAxisGrid | EGraphOptions::ShowHeader
32 Вызывает SetValidLocations(ETimingTrackLocation::Scrollable | ETimingTrackLocation::TopDocked | ETimingTrackLocation::BottomDocked)
33 Вызывает SetHeight(200.0f)
37 Записывает в GameTimeSeries значение MakeShared<FGraphSeries>()
38 Вызывает GameTimeSeries->SetName(TEXT("Game Time"))
39 Вызывает GameTimeSeries->SetColor(Common::Color_GTCostTotal)
40 Вызывает GameTimeSeries->EnableAutoZoom()
41 Вызывает GetSeries().Add(GameTimeSeries)
44 Записывает в RenderTimeSeries значение MakeShared<FGraphSeries>()
45 Вызывает RenderTimeSeries->SetName(TEXT("Render Time"))
46 Вызывает RenderTimeSeries->SetColor(Common::Color_RTCostTotal)
47 Вызывает RenderTimeSeries->EnableAutoZoom()
48 Вызывает GetSeries().Add(RenderTimeSeries)
51 Записывает в GpuTimeSeries значение MakeShared<FGraphSeries>()
52 Вызывает GpuTimeSeries->SetName(TEXT("GPU Time"))
53 Вызывает GpuTimeSeries->SetColor(Common::Color_GpuCostTotal)
54 Вызывает GpuTimeSeries->EnableAutoZoom()
55 Вызывает GetSeries().Add(GpuTimeSeries)
58 Записывает в MemoryUsageSeries значение MakeShared<FGraphSeries>()
59 Вызывает MemoryUsageSeries->SetName(TEXT("Memory Usage"))
60 Вызывает MemoryUsageSeries->SetColor(Common::Color_MemoryCostTotal)
61 Вызывает MemoryUsageSeries->EnableAutoZoom()
62 Вызывает GetSeries().Add(MemoryUsageSeries)
```

<a id="sym-403631"></a>

## UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::Update

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraPerformanceGraphTrack.cpp, строка 66 · function

```
void UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::Update(const ITimingTrackUpdateContext & Context)
```

AST · строки 66–183

```
68 Вызывает Super::Update(Context)
70 Объявляет — const FNiagaraProvider* Provider = SharedData.GetAnalysisSession().ReadProvider<FNiagaraProvider>(FNiagaraProvider::GetProviderName());
71 Если (Provider == nullptr)
73   Завершает вызов без значения
76 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
79 Объявляет — float SeriesHeight = GetHeight();
81 Объявляет — int NumVisible = 0;
82 Перебор — for (TSharedPtr<FGraphSeries>& Series : GetSeries())
84   Обновляет NumVisible операцией += с Series->IsVisible() ? 1 : 0
87 Если (NumVisible == 0)
89   Завершает вызов без значения
92 Записывает в SeriesHeight значение SeriesHeight / double(NumVisible)
93 Объявляет — float CurrentSeriesHeight = SeriesHeight;
94 Перебор — for (TSharedPtr<FGraphSeries>& Series : GetSeries())
96   Если (Series->IsVisible())
98     Вызывает Series->SetBaselineY(CurrentSeriesHeight)
99     Обновляет CurrentSeriesHeight операцией += с SeriesHeight
104 Обновляет SeriesHeight операцией -= с 5.0
108 Если (GameTimeSeries->IsVisible())
110   Объявляет — double MaxValue = 0.0;
111   Объявляет — FGraphTrackBuilder Builder(*this, *GameTimeSeries, Viewport);
112   Вызывает Provider->EnumeratePerformance_GT( Viewport.GetStartTime(), Viewport.GetEndTime(), true, [&Builder, &MaxValue](const FSystemPerformanceFrame_GT& Frame) { const FSystemPerformanceFrame_GT::FStats& A = Frame.AccumulatedStats; const double Value = (A.TickGameThreadSeconds + A.TickConcurrentSeconds + A.FinalizeSeconds + A.EndOfFrameSeconds + A.ActivationSeconds + A.WaitSeconds) * 1000.0; MaxValue = FMath::Max(MaxValue, Value); Builder.AddEvent(Frame.Time, 0.0, Value); } )
124   Вызывает GameTimeSeries->SetScaleY(MaxValue > 0.0 ? SeriesHeight / MaxValue : 1.0)
128 Если (RenderTimeSeries->IsVisible())
130   Объявляет — double MaxValue = 0.0;
131   Объявляет — FGraphTrackBuilder Builder(*this, *RenderTimeSeries, Viewport);
132   Вызывает Provider->EnumeratePerformance_RT( Viewport.GetStartTime(), Viewport.GetEndTime(), true, [&Builder, &MaxValue](const FSystemPerformanceFrame_RT& Frame) { const double Value = (Frame.AccumulatedStats.RenderUpdateSeconds + Frame.AccumulatedStats.GetDynamicMeshElementsSeconds) * 1000.0; MaxValue = FMath::Max(MaxValue, Value); Builder.AddEvent(Frame.Time, 0.0, Value); } )
143   Вызывает RenderTimeSeries->SetScaleY(MaxValue > 0.0 ? SeriesHeight / MaxValue : 1.0)
147 Если (GpuTimeSeries->IsVisible())
149   Объявляет — double MaxValue = 0.0;
150   Объявляет — FGraphTrackBuilder Builder(*this, *GpuTimeSeries, Viewport);
151   Вызывает Provider->EnumeratePerformance_RT( Viewport.GetStartTime(), Viewport.GetEndTime(), true, [&Builder, &MaxValue](const FSystemPerformanceFrame_RT& Frame) { const double Value = Frame.AccumulatedStats.GpuTotalMicroseconds / 1000.0; MaxValue = FMath::Max(MaxValue, Value); Builder.AddEvent(Frame.Time, 0.0, Value); } )
162   Вызывает GpuTimeSeries->SetScaleY(MaxValue > 0.0 ? SeriesHeight / MaxValue : 1.0)
166 Если (MemoryUsageSeries->IsVisible())
168   Объявляет — double MaxValue = 0.0;
169   Объявляет — FGraphTrackBuilder Builder(*this, *MemoryUsageSeries, Viewport);
170   Вызывает Provider->EnumeratePerformance_GT( Viewport.GetStartTime(), Viewport.GetEndTime(), true, [&Builder, &MaxValue](const FSystemPerformanceFrame_GT& Frame) { const double Value = double(Frame.AccumulatedStats.MemoryBytes) / 1024.0; MaxValue = FMath::Max(MaxValue, Value); Builder.AddEvent(Frame.Time, 0.0, Value); } )
181   Вызывает MemoryUsageSeries->SetScaleY(MaxValue > 0.0 ? SeriesHeight / MaxValue : 1.0)
```

<a id="sym-403632"></a>

## UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::Update::__anon00f891400102

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraPerformanceGraphTrack.cpp, строка 117 · function

```
UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::Update::__anon00f891400102(const FSystemPerformanceFrame_GT& Frame)
```

Лямбда AST · строки 117–122

```
116 Захват лямбды — [&Builder, &MaxValue]
118 Объявляет — const FSystemPerformanceFrame_GT::FStats& A = Frame.AccumulatedStats;
119 Объявляет — const double Value = (A.TickGameThreadSeconds + A.TickConcurrentSeconds + A.FinalizeSeconds + A.EndOfFrameSeconds + A.ActivationSeconds + A.WaitSeconds) * 1000.0;
120 Записывает в MaxValue значение FMath::Max(MaxValue, Value)
121 Вызывает Builder.AddEvent(Frame.Time, 0.0, Value)
```

<a id="sym-403633"></a>

## UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::Update::__anon00f891400202

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraPerformanceGraphTrack.cpp, строка 137 · function

```
UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::Update::__anon00f891400202(const FSystemPerformanceFrame_RT& Frame)
```

Лямбда AST · строки 137–141

```
136 Захват лямбды — [&Builder, &MaxValue]
138 Объявляет — const double Value = (Frame.AccumulatedStats.RenderUpdateSeconds + Frame.AccumulatedStats.GetDynamicMeshElementsSeconds) * 1000.0;
139 Записывает в MaxValue значение FMath::Max(MaxValue, Value)
140 Вызывает Builder.AddEvent(Frame.Time, 0.0, Value)
```

<a id="sym-403634"></a>

## UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::Update::__anon00f891400302

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraPerformanceGraphTrack.cpp, строка 156 · function

```
UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::Update::__anon00f891400302(const FSystemPerformanceFrame_RT& Frame)
```

Лямбда AST · строки 156–160

```
155 Захват лямбды — [&Builder, &MaxValue]
157 Объявляет — const double Value = Frame.AccumulatedStats.GpuTotalMicroseconds / 1000.0;
158 Записывает в MaxValue значение FMath::Max(MaxValue, Value)
159 Вызывает Builder.AddEvent(Frame.Time, 0.0, Value)
```

<a id="sym-403635"></a>

## UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::Update::__anon00f891400402

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraPerformanceGraphTrack.cpp, строка 175 · function

```
UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::Update::__anon00f891400402(const FSystemPerformanceFrame_GT& Frame)
```

Лямбда AST · строки 175–179

```
174 Захват лямбды — [&Builder, &MaxValue]
176 Объявляет — const double Value = double(Frame.AccumulatedStats.MemoryBytes) / 1024.0;
177 Записывает в MaxValue значение FMath::Max(MaxValue, Value)
178 Вызывает Builder.AddEvent(Frame.Time, 0.0, Value)
```

<a id="sym-403636"></a>

## UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::InitTooltip

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraPerformanceGraphTrack.cpp, строка 185 · function

```
void UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

AST · строки 185–381

```
187 Если (!InTooltipEvent.CheckTrack(this) || !InTooltipEvent.Is<FGraphTrackEvent>())
189   Завершает вызов без значения
192 Объявляет — const FGraphTrackEvent& GraphEvent = InTooltipEvent.As<FGraphTrackEvent>();
193 Объявляет — const TSharedRef<const FGraphSeries> HoveredSeries = GraphEvent.GetSeries();
195 Объявляет — const FNiagaraProvider* Provider = SharedData.GetAnalysisSession().ReadProvider<FNiagaraProvider>(FNiagaraProvider::GetProviderName());
196 Если (Provider == nullptr)
198   Завершает вызов без значения
201 Вызывает InOutTooltip.ResetContent()
202 Вызывает InOutTooltip.AddTitle(HoveredSeries->GetName().ToString(), HoveredSeries->GetColor())
206 Объявляет — const double EventTime = GraphEvent.GetStartTime();
207 Объявляет — constexpr double TimeTolerance = 1e-9;
209 Если (HoveredSeries == GameTimeSeries)
211   Вызывает Provider->EnumeratePerformance_GT( EventTime - TimeTolerance, EventTime + TimeTolerance, false, [&InOutTooltip](const FSystemPerformanceFrame_GT& Frame) { struct FSystemEntry { FStringView Name; double TotalMs; uint64 NumInstances; }; TArray<FSystemEntry> Entries; for (const TPair<FString, FSystemPerformanceFrame_GT::FStats>& Pair : Frame.SystemData) { const FSystemPerformanceFrame_GT::FStats& Sys = Pair.Value; const double TotalMs = (Sys.TickGameThreadSeconds + Sys.TickConcurrentSeconds + Sys.FinalizeSeconds + Sys.EndOfFrameSeconds + Sys.ActivationSeconds + Sys.WaitSeconds) * 1000.0; Entries.Add({ Pair.Key, TotalMs, Sys.NumInstances }); } const FSystemPerformanceFrame_GT::FStats& A = Frame.AccumulatedStats; const double GrandTotalMs = (A.TickGameThreadSeconds + A.TickConcurrentSeconds + A.FinalizeSeconds + A.EndOfFrameSeconds + A.ActivationSeconds + A.WaitSeconds) * 1000.0; Entries.Sort([](const FSystemEntry& A, const FSystemEntry& B) { return A.TotalMs > B.TotalMs; }); InOutTooltip.AddNameValueTextLine(TEXT("Total:"), FString::Printf(TEXT("%.3f ms"), GrandTotalMs)); InOutTooltip.AddTextLine(TEXT("Per System (sorted by cost):"), FLinearColor::Gray); constexpr int32 MaxSystems = 10; for (int32 i = 0; i < FMath::Min(Entries.Num(), MaxSystems); ++i) { const FSystemEntry& Entry = Entries[i]; const FString Label = FString::Printf(TEXT("  %s (x%llu)"), *FString(Entry.Name), Entry.NumInstances); InOutTooltip.AddNameValueTextLine(*Label, FString::Printf(TEXT("%.3f ms"), Entry.TotalMs)); } if (Entries.Num() > MaxSystems) { InOutTooltip.AddTextLine(FString::Printf(TEXT("  ... and %d more"), Entries.Num() - MaxSystems), FLinearColor::Gray); } } )
253 Иначе
253   Если (HoveredSeries == RenderTimeSeries)
255     Вызывает Provider->EnumeratePerformance_RT( EventTime - TimeTolerance, EventTime + TimeTolerance, false, [&InOutTooltip](const FSystemPerformanceFrame_RT& Frame) { struct FSystemEntry { FStringView Name; double TotalMs; uint64 NumInstances; }; TArray<FSystemEntry> Entries; for (const TPair<FString, FSystemPerformanceFrame_RT::FStats>& Pair : Frame.SystemData) { const FSystemPerformanceFrame_RT::FStats& Sys = Pair.Value; const double TotalMs = (Sys.RenderUpdateSeconds + Sys.GetDynamicMeshElementsSeconds) * 1000.0; Entries.Add({ Pair.Key, TotalMs, Sys.NumInstances }); } const FSystemPerformanceFrame_RT::FStats& A = Frame.AccumulatedStats; const double GrandTotalMs = (A.RenderUpdateSeconds + A.GetDynamicMeshElementsSeconds) * 1000.0; Entries.Sort([](const FSystemEntry& A, const FSystemEntry& B) { return A.TotalMs > B.TotalMs; }); InOutTooltip.AddNameValueTextLine(TEXT("Total:"), FString::Printf(TEXT("%.3f ms"), GrandTotalMs)); InOutTooltip.AddTextLine(TEXT("Per System (sorted by cost):"), FLinearColor::Gray); constexpr int32 MaxSystems = 10; for (int32 i = 0; i < FMath::Min(Entries.Num(), MaxSystems); ++i) { const FSystemEntry& Entry = Entries[i]; const FString Label = FString::Printf(TEXT("  %s (x%llu)"), *FString(Entry.Name), Entry.NumInstances); InOutTooltip.AddNameValueTextLine(*Label, FString::Printf(TEXT("%.3f ms"), Entry.TotalMs)); } if (Entries.Num() > MaxSystems) { InOutTooltip.AddTextLine(FString::Printf(TEXT("  ... and %d more"), Entries.Num() - MaxSystems), FLinearColor::Gray); } } )
295   Иначе
295     Если (HoveredSeries == GpuTimeSeries)
297       Вызывает Provider->EnumeratePerformance_RT( EventTime - TimeTolerance, EventTime + TimeTolerance, false, [&InOutTooltip](const FSystemPerformanceFrame_RT& Frame) { struct FSystemEntry { FStringView Name; double TotalMs; uint64 GpuNumInstances; }; TArray<FSystemEntry> Entries; for (const TPair<FString, FSystemPerformanceFrame_RT::FStats>& Pair : Frame.SystemData) { const FSystemPerformanceFrame_RT::FStats& Sys = Pair.Value; if (Sys.GpuNumInstances == 0) { continue; } Entries.Add({ Pair.Key, Sys.GpuTotalMicroseconds / 1000.0, Sys.GpuNumInstances }); } const double GrandTotalMs = Frame.AccumulatedStats.GpuTotalMicroseconds / 1000.0; Entries.Sort([](const FSystemEntry& A, const FSystemEntry& B) { return A.TotalMs > B.TotalMs; }); InOutTooltip.AddNameValueTextLine(TEXT("Total:"), FString::Printf(TEXT("%.3f ms"), GrandTotalMs)); InOutTooltip.AddTextLine(TEXT("Per System (sorted by cost):"), FLinearColor::Gray); constexpr int32 MaxSystems = 10; for (int32 i = 0; i < FMath::Min(Entries.Num(), MaxSystems); ++i) { const FSystemEntry& Entry = Entries[i]; const FString Label = FString::Printf(TEXT("  %s (x%llu)"), *FString(Entry.Name), Entry.GpuNumInstances); InOutTooltip.AddNameValueTextLine(*Label, FString::Printf(TEXT("%.3f ms"), Entry.TotalMs)); } if (Entries.Num() > MaxSystems) { InOutTooltip.AddTextLine(FString::Printf(TEXT("  ... and %d more"), Entries.Num() - MaxSystems), FLinearColor::Gray); } } )
339     Иначе
339       Если (HoveredSeries == MemoryUsageSeries)
341         Вызывает Provider->EnumeratePerformance_GT( EventTime - TimeTolerance, EventTime + TimeTolerance, false, [&InOutTooltip](const FSystemPerformanceFrame_GT& Frame) { struct FSystemEntry { FStringView Name; uint64 MemoryTotalBytes; uint64 NumInstances; }; TArray<FSystemEntry> Entries; for (const TPair<FString, FSystemPerformanceFrame_GT::FStats>& Pair : Frame.SystemData) { const FSystemPerformanceFrame_GT::FStats& Sys = Pair.Value; Entries.Add({ Pair.Key, Sys.MemoryBytes, Sys.NumInstances }); } const uint64 MemoryTotalBytes = Frame.AccumulatedStats.MemoryBytes; Entries.Sort([](const FSystemEntry& A, const FSystemEntry& B) { return A.MemoryTotalBytes > B.MemoryTotalBytes; }); InOutTooltip.AddNameValueTextLine(TEXT("Total:"), FString::Printf(TEXT("%.3f KB"), double(MemoryTotalBytes) / 1024.0)); InOutTooltip.AddTextLine(TEXT("Per System (sorted by cost):"), FLinearColor::Gray); constexpr int32 MaxSystems = 10; for (int32 i = 0; i < FMath::Min(Entries.Num(), MaxSystems); ++i) { const FSystemEntry& Entry = Entries[i]; const FString Label = FString::Printf(TEXT("  %s (x%llu)"), *FString(Entry.Name), Entry.NumInstances); InOutTooltip.AddNameValueTextLine(*Label, FString::Printf(TEXT("%.3f KB"), double(Entry.MemoryTotalBytes) / 1024.0)); } if (Entries.Num() > MaxSystems) { InOutTooltip.AddTextLine(FString::Printf(TEXT("  ... and %d more"), Entries.Num() - MaxSystems), FLinearColor::Gray); } } )
380 Вызывает InOutTooltip.UpdateLayout()
```

<a id="sym-403637"></a>

## UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::InitTooltip::__anon00f891400502

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraPerformanceGraphTrack.cpp, строка 216 · function

```
UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::InitTooltip::__anon00f891400502(const FSystemPerformanceFrame_GT& Frame)
```

Лямбда AST · строки 216–250

```
215 Захват лямбды — [&InOutTooltip]
217 Операция — struct FSystemEntry { FStringView Name; double TotalMs; uint64 NumInstances; }
219 Объявляет — TArray<FSystemEntry> Entries;
221 Перебор — for (const TPair<FString, FSystemPerformanceFrame_GT::FStats>& Pair : Frame.SystemData)
223   Объявляет — const FSystemPerformanceFrame_GT::FStats& Sys = Pair.Value;
224   Объявляет — const double TotalMs = (Sys.TickGameThreadSeconds + Sys.TickConcurrentSeconds + Sys.FinalizeSeconds + Sys.EndOfFrameSeconds + Sys.ActivationSeconds + Sys.WaitSeconds) * 1000.0;
227   Вызывает Entries.Add({ Pair.Key, TotalMs, Sys.NumInstances })
230 Объявляет — const FSystemPerformanceFrame_GT::FStats& A = Frame.AccumulatedStats;
231 Объявляет — const double GrandTotalMs = (A.TickGameThreadSeconds + A.TickConcurrentSeconds + A.FinalizeSeconds + A.EndOfFrameSeconds + A.ActivationSeconds + A.WaitSeconds) * 1000.0;
233 Вызывает Entries.Sort([](const FSystemEntry& A, const FSystemEntry& B) { return A.TotalMs > B.TotalMs; })
235 Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Total:"), FString::Printf(TEXT("%.3f ms"), GrandTotalMs))
236 Вызывает InOutTooltip.AddTextLine(TEXT("Per System (sorted by cost):"), FLinearColor::Gray)
238 Объявляет — constexpr int32 MaxSystems = 10;
239 Цикл — for (int32 i = 0; i < FMath::Min(Entries.Num(), MaxSystems); ++i)
241   Объявляет — const FSystemEntry& Entry = Entries[i];
242   Объявляет — const FString Label = FString::Printf(TEXT("  %s (x%llu)"), *FString(Entry.Name), Entry.NumInstances);
243   Вызывает InOutTooltip.AddNameValueTextLine(*Label, FString::Printf(TEXT("%.3f ms"), Entry.TotalMs))
246 Если (Entries.Num() > MaxSystems)
248   Вызывает InOutTooltip.AddTextLine(FString::Printf(TEXT("  ... and %d more"), Entries.Num() - MaxSystems), FLinearColor::Gray)
```

<a id="sym-403638"></a>

## UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::InitTooltip::__anon00f891400502::__anon00f891400602

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraPerformanceGraphTrack.cpp, строка 233 · function

```
UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::InitTooltip::__anon00f891400502::__anon00f891400602(const FSystemEntry& A, const FSystemEntry& B)
```

Лямбда AST · строки 233–233

```
233 Захват лямбды — []
233 Возвращает A.TotalMs > B.TotalMs
```

<a id="sym-403639"></a>

## UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::InitTooltip::__anon00f891400702

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraPerformanceGraphTrack.cpp, строка 260 · function

```
UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::InitTooltip::__anon00f891400702(const FSystemPerformanceFrame_RT& Frame)
```

Лямбда AST · строки 260–292

```
259 Захват лямбды — [&InOutTooltip]
261 Операция — struct FSystemEntry { FStringView Name; double TotalMs; uint64 NumInstances; }
263 Объявляет — TArray<FSystemEntry> Entries;
265 Перебор — for (const TPair<FString, FSystemPerformanceFrame_RT::FStats>& Pair : Frame.SystemData)
267   Объявляет — const FSystemPerformanceFrame_RT::FStats& Sys = Pair.Value;
268   Объявляет — const double TotalMs = (Sys.RenderUpdateSeconds + Sys.GetDynamicMeshElementsSeconds) * 1000.0;
269   Вызывает Entries.Add({ Pair.Key, TotalMs, Sys.NumInstances })
272 Объявляет — const FSystemPerformanceFrame_RT::FStats& A = Frame.AccumulatedStats;
273 Объявляет — const double GrandTotalMs = (A.RenderUpdateSeconds + A.GetDynamicMeshElementsSeconds) * 1000.0;
275 Вызывает Entries.Sort([](const FSystemEntry& A, const FSystemEntry& B) { return A.TotalMs > B.TotalMs; })
277 Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Total:"), FString::Printf(TEXT("%.3f ms"), GrandTotalMs))
278 Вызывает InOutTooltip.AddTextLine(TEXT("Per System (sorted by cost):"), FLinearColor::Gray)
280 Объявляет — constexpr int32 MaxSystems = 10;
281 Цикл — for (int32 i = 0; i < FMath::Min(Entries.Num(), MaxSystems); ++i)
283   Объявляет — const FSystemEntry& Entry = Entries[i];
284   Объявляет — const FString Label = FString::Printf(TEXT("  %s (x%llu)"), *FString(Entry.Name), Entry.NumInstances);
285   Вызывает InOutTooltip.AddNameValueTextLine(*Label, FString::Printf(TEXT("%.3f ms"), Entry.TotalMs))
288 Если (Entries.Num() > MaxSystems)
290   Вызывает InOutTooltip.AddTextLine(FString::Printf(TEXT("  ... and %d more"), Entries.Num() - MaxSystems), FLinearColor::Gray)
```

<a id="sym-403640"></a>

## UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::InitTooltip::__anon00f891400702::__anon00f891400802

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraPerformanceGraphTrack.cpp, строка 275 · function

```
UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::InitTooltip::__anon00f891400702::__anon00f891400802(const FSystemEntry& A, const FSystemEntry& B)
```

Лямбда AST · строки 275–275

```
275 Захват лямбды — []
275 Возвращает A.TotalMs > B.TotalMs
```

<a id="sym-403641"></a>

## UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::InitTooltip::__anon00f891400902

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraPerformanceGraphTrack.cpp, строка 302 · function

```
UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::InitTooltip::__anon00f891400902(const FSystemPerformanceFrame_RT& Frame)
```

Лямбда AST · строки 302–336

```
301 Захват лямбды — [&InOutTooltip]
303 Операция — struct FSystemEntry { FStringView Name; double TotalMs; uint64 GpuNumInstances; }
305 Объявляет — TArray<FSystemEntry> Entries;
307 Перебор — for (const TPair<FString, FSystemPerformanceFrame_RT::FStats>& Pair : Frame.SystemData)
309   Объявляет — const FSystemPerformanceFrame_RT::FStats& Sys = Pair.Value;
310   Если (Sys.GpuNumInstances == 0)
312     Переходит к следующей итерации — continue;
314   Вызывает Entries.Add({ Pair.Key, Sys.GpuTotalMicroseconds / 1000.0, Sys.GpuNumInstances })
317 Объявляет — const double GrandTotalMs = Frame.AccumulatedStats.GpuTotalMicroseconds / 1000.0;
319 Вызывает Entries.Sort([](const FSystemEntry& A, const FSystemEntry& B) { return A.TotalMs > B.TotalMs; })
321 Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Total:"), FString::Printf(TEXT("%.3f ms"), GrandTotalMs))
322 Вызывает InOutTooltip.AddTextLine(TEXT("Per System (sorted by cost):"), FLinearColor::Gray)
324 Объявляет — constexpr int32 MaxSystems = 10;
325 Цикл — for (int32 i = 0; i < FMath::Min(Entries.Num(), MaxSystems); ++i)
327   Объявляет — const FSystemEntry& Entry = Entries[i];
328   Объявляет — const FString Label = FString::Printf(TEXT("  %s (x%llu)"), *FString(Entry.Name), Entry.GpuNumInstances);
329   Вызывает InOutTooltip.AddNameValueTextLine(*Label, FString::Printf(TEXT("%.3f ms"), Entry.TotalMs))
332 Если (Entries.Num() > MaxSystems)
334   Вызывает InOutTooltip.AddTextLine(FString::Printf(TEXT("  ... and %d more"), Entries.Num() - MaxSystems), FLinearColor::Gray)
```

<a id="sym-403642"></a>

## UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::InitTooltip::__anon00f891400902::__anon00f891400a02

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraPerformanceGraphTrack.cpp, строка 319 · function

```
UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::InitTooltip::__anon00f891400902::__anon00f891400a02(const FSystemEntry& A, const FSystemEntry& B)
```

Лямбда AST · строки 319–319

```
319 Захват лямбды — []
319 Возвращает A.TotalMs > B.TotalMs
```

<a id="sym-403643"></a>

## UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::InitTooltip::__anon00f891400b02

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraPerformanceGraphTrack.cpp, строка 346 · function

```
UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::InitTooltip::__anon00f891400b02(const FSystemPerformanceFrame_GT& Frame)
```

Лямбда AST · строки 346–376

```
345 Захват лямбды — [&InOutTooltip]
347 Операция — struct FSystemEntry { FStringView Name; uint64 MemoryTotalBytes; uint64 NumInstances; }
349 Объявляет — TArray<FSystemEntry> Entries;
351 Перебор — for (const TPair<FString, FSystemPerformanceFrame_GT::FStats>& Pair : Frame.SystemData)
353   Объявляет — const FSystemPerformanceFrame_GT::FStats& Sys = Pair.Value;
354   Вызывает Entries.Add({ Pair.Key, Sys.MemoryBytes, Sys.NumInstances })
357 Объявляет — const uint64 MemoryTotalBytes = Frame.AccumulatedStats.MemoryBytes;
359 Вызывает Entries.Sort([](const FSystemEntry& A, const FSystemEntry& B) { return A.MemoryTotalBytes > B.MemoryTotalBytes; })
361 Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Total:"), FString::Printf(TEXT("%.3f KB"), double(MemoryTotalBytes) / 1024.0))
362 Вызывает InOutTooltip.AddTextLine(TEXT("Per System (sorted by cost):"), FLinearColor::Gray)
364 Объявляет — constexpr int32 MaxSystems = 10;
365 Цикл — for (int32 i = 0; i < FMath::Min(Entries.Num(), MaxSystems); ++i)
367   Объявляет — const FSystemEntry& Entry = Entries[i];
368   Объявляет — const FString Label = FString::Printf(TEXT("  %s (x%llu)"), *FString(Entry.Name), Entry.NumInstances);
369   Вызывает InOutTooltip.AddNameValueTextLine(*Label, FString::Printf(TEXT("%.3f KB"), double(Entry.MemoryTotalBytes) / 1024.0))
372 Если (Entries.Num() > MaxSystems)
374   Вызывает InOutTooltip.AddTextLine(FString::Printf(TEXT("  ... and %d more"), Entries.Num() - MaxSystems), FLinearColor::Gray)
```

<a id="sym-403644"></a>

## UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::InitTooltip::__anon00f891400b02::__anon00f891400c02

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraPerformanceGraphTrack.cpp, строка 359 · function

```
UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::InitTooltip::__anon00f891400b02::__anon00f891400c02(const FSystemEntry& A, const FSystemEntry& B)
```

Лямбда AST · строки 359–359

```
359 Захват лямбды — []
359 Возвращает A.MemoryTotalBytes > B.MemoryTotalBytes
```

<a id="sym-403645"></a>

## UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::FNiagaraPerformanceGraphTrack

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraPerformanceGraphTrack.h, строка 21 · prototype

```
UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::FNiagaraPerformanceGraphTrack(const FNiagaraTimingViewSession & InSharedData)
```

Реализация для этой записи пока не установлена.

<a id="sym-403646"></a>

## UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::Update

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraPerformanceGraphTrack.h, строка 24 · prototype

```
void UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::Update(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0404.md#sym-403631)

Комментарий исходника

```
BEGIN: FGraphTrack interface
```

<a id="sym-403647"></a>

## UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::InitTooltip

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraPerformanceGraphTrack.h, строка 25 · prototype

```
void UE::NiagaraInsights::FNiagaraPerformanceGraphTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403636)

<a id="sym-403648"></a>

## UE::NiagaraInsights::Private::ParseComponentName

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.cpp, строка 14 · function

```
void UE::NiagaraInsights::Private::ParseComponentName(FLifetimeEvent & Event,FStringView ComponentName)
```

AST · строки 14–25

```
16 Объявляет — const int32 Length = ComponentName.Len();
17 Объявляет — int32 FoundIndex = INDEX_NONE;
18 Если (ComponentName.FindChar(',', FoundIndex) == false)
20   Записывает в FoundIndex значение Length
23 Записывает в Event.ComponentName значение ComponentName.Mid(0, FoundIndex)
24 Записывает в Event.SystemName значение ComponentName.Mid(FoundIndex + 1, FMath::Max(0, Length - FoundIndex - 1))
```

<a id="sym-403649"></a>

## UE::NiagaraInsights::FNiagaraProvider::FNiagaraProvider

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.cpp, строка 28 · function

```
UE::NiagaraInsights::FNiagaraProvider::FNiagaraProvider(TraceServices::IAnalysisSession & InSession)
```

AST · строки 28–31

```
29 Инициализирует — : Session(InSession)
30 Пустое тело функции.
```

<a id="sym-403650"></a>

## UE::NiagaraInsights::FNiagaraProvider::BeginRead

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.cpp, строка 33 · function

```
void UE::NiagaraInsights::FNiagaraProvider::BeginRead() const
```

Передаёт управление ProviderLock.BeginRead с аргументами Private::GProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает ProviderLock.BeginRead(Private::GProviderLockState)
```

<a id="sym-403651"></a>

## UE::NiagaraInsights::FNiagaraProvider::EndRead

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.cpp, строка 38 · function

```
void UE::NiagaraInsights::FNiagaraProvider::EndRead() const
```

Передаёт управление ProviderLock.EndRead с аргументами Private::GProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает ProviderLock.EndRead(Private::GProviderLockState)
```

<a id="sym-403652"></a>

## UE::NiagaraInsights::FNiagaraProvider::ReadAccessCheck

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.cpp, строка 43 · function

```
void UE::NiagaraInsights::FNiagaraProvider::ReadAccessCheck() const
```

Передаёт управление ProviderLock.ReadAccessCheck с аргументами Private::GProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает ProviderLock.ReadAccessCheck(Private::GProviderLockState)
```

<a id="sym-403653"></a>

## UE::NiagaraInsights::FNiagaraProvider::BeginEdit

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.cpp, строка 48 · function

```
void UE::NiagaraInsights::FNiagaraProvider::BeginEdit() const
```

Передаёт управление ProviderLock.BeginWrite с аргументами Private::GProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает ProviderLock.BeginWrite(Private::GProviderLockState)
```

<a id="sym-403654"></a>

## UE::NiagaraInsights::FNiagaraProvider::EndEdit

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.cpp, строка 53 · function

```
void UE::NiagaraInsights::FNiagaraProvider::EndEdit() const
```

Передаёт управление ProviderLock.EndWrite с аргументами Private::GProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает ProviderLock.EndWrite(Private::GProviderLockState)
```

<a id="sym-403655"></a>

## UE::NiagaraInsights::FNiagaraProvider::EditAccessCheck

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.cpp, строка 58 · function

```
void UE::NiagaraInsights::FNiagaraProvider::EditAccessCheck() const
```

Передаёт управление ProviderLock.WriteAccessCheck с аргументами Private::GProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает ProviderLock.WriteAccessCheck(Private::GProviderLockState)
```

<a id="sym-403656"></a>

## UE::NiagaraInsights::FNiagaraProvider::GetProviderName

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.cpp, строка 63 · function

```
FName UE::NiagaraInsights::FNiagaraProvider::GetProviderName()
```

AST · строки 63–66

```
65 Возвращает Private::ProviderName
```

<a id="sym-403657"></a>

## UE::NiagaraInsights::FNiagaraProvider::HasAnyData

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.cpp, строка 68 · function

```
bool UE::NiagaraInsights::FNiagaraProvider::HasAnyData() const
```

AST · строки 68–75

```
70 Объявляет — TraceServices::FProviderReadScopeLock ReadLock(*this);
71 Возвращает PerformanceFrames_GT.Num() > 0 || PerformanceFrames_RT.Num() > 0 || LifetimeEvents.Num() > 0 || DataChannelEvents.Num() > 0
```

<a id="sym-403658"></a>

## UE::NiagaraInsights::FNiagaraProvider::AddSystemPerformance_GT

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.cpp, строка 77 · function

```
void UE::NiagaraInsights::FNiagaraProvider::AddSystemPerformance_GT(double EventTime,FStringView SystemName,uint64 NumInstances,double TickGameThreadSeconds,double TickConcurrentSeconds,double FinalizeSeconds,double EndOfFrameSeconds,double ActivationSeconds,double WaitSeconds,uint64 MemoryBytes)
```

AST · строки 77–106

```
79 Объявляет — TraceServices::FProviderEditScopeLock WriteLock(*this);
82 Если (PerformanceFrames_GT.Num() == 0 || !FMath::IsNearlyEqual(PerformanceFrames_GT.Last().Time, EventTime))
84   Записывает в PerformanceFrames_GT.AddDefaulted_GetRef().Time значение EventTime
87 Объявляет — FSystemPerformanceFrame_GT& Frame_GT = PerformanceFrames_GT.Last();
88 Объявляет — FSystemPerformanceFrame_GT::FStats& Stats_GT = Frame_GT.SystemData.Emplace_GetRef(FString(SystemName), FSystemPerformanceFrame_GT::FStats{}).Value;
89 Записывает в Stats_GT.NumInstances значение NumInstances
90 Записывает в Stats_GT.TickGameThreadSeconds значение TickGameThreadSeconds
91 Записывает в Stats_GT.TickConcurrentSeconds значение TickConcurrentSeconds
92 Записывает в Stats_GT.FinalizeSeconds значение FinalizeSeconds
93 Записывает в Stats_GT.EndOfFrameSeconds значение EndOfFrameSeconds
94 Записывает в Stats_GT.ActivationSeconds значение ActivationSeconds
95 Записывает в Stats_GT.WaitSeconds значение WaitSeconds
96 Записывает в Stats_GT.MemoryBytes значение MemoryBytes
98 Обновляет Frame_GT.AccumulatedStats.NumInstances операцией += с NumInstances
99 Обновляет Frame_GT.AccumulatedStats.TickGameThreadSeconds операцией += с TickGameThreadSeconds
100 Обновляет Frame_GT.AccumulatedStats.TickConcurrentSeconds операцией += с TickConcurrentSeconds
101 Обновляет Frame_GT.AccumulatedStats.FinalizeSeconds операцией += с FinalizeSeconds
102 Обновляет Frame_GT.AccumulatedStats.EndOfFrameSeconds операцией += с EndOfFrameSeconds
103 Обновляет Frame_GT.AccumulatedStats.ActivationSeconds операцией += с ActivationSeconds
104 Обновляет Frame_GT.AccumulatedStats.WaitSeconds операцией += с WaitSeconds
105 Обновляет Frame_GT.AccumulatedStats.MemoryBytes операцией += с MemoryBytes
```

<a id="sym-403659"></a>

## UE::NiagaraInsights::FNiagaraProvider::AddSystemPerformance_RT

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.cpp, строка 108 · function

```
void UE::NiagaraInsights::FNiagaraProvider::AddSystemPerformance_RT(double EventTime,FStringView SystemName,uint64 NumInstances,double RenderUpdateSeconds,double GetDynamicMeshElementsSeconds,uint64 GpuNumInstances,uint64 GpuTotalMicroseconds)
```

AST · строки 108–131

```
110 Объявляет — TraceServices::FProviderEditScopeLock WriteLock(*this);
113 Если (PerformanceFrames_RT.Num() == 0 || !FMath::IsNearlyEqual(PerformanceFrames_RT.Last().Time, EventTime))
115   Записывает в PerformanceFrames_RT.AddDefaulted_GetRef().Time значение EventTime
118 Объявляет — FSystemPerformanceFrame_RT& Frame_RT = PerformanceFrames_RT.Last();
119 Объявляет — FSystemPerformanceFrame_RT::FStats& Stats_RT = Frame_RT.SystemData.Emplace_GetRef(FString(SystemName), FSystemPerformanceFrame_RT::FStats{}).Value;
120 Записывает в Stats_RT.NumInstances значение NumInstances
121 Записывает в Stats_RT.RenderUpdateSeconds значение RenderUpdateSeconds
122 Записывает в Stats_RT.GetDynamicMeshElementsSeconds значение GetDynamicMeshElementsSeconds
123 Записывает в Stats_RT.GpuNumInstances значение GpuNumInstances
124 Записывает в Stats_RT.GpuTotalMicroseconds значение GpuTotalMicroseconds
126 Обновляет Frame_RT.AccumulatedStats.NumInstances операцией += с NumInstances
127 Обновляет Frame_RT.AccumulatedStats.RenderUpdateSeconds операцией += с RenderUpdateSeconds
128 Обновляет Frame_RT.AccumulatedStats.GetDynamicMeshElementsSeconds операцией += с GetDynamicMeshElementsSeconds
129 Обновляет Frame_RT.AccumulatedStats.GpuNumInstances операцией += с GpuNumInstances
130 Обновляет Frame_RT.AccumulatedStats.GpuTotalMicroseconds операцией += с GpuTotalMicroseconds
```

<a id="sym-403660"></a>

## UE::NiagaraInsights::FNiagaraProvider::EnumeratePerformance_GT

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.cpp, строка 133 · function

```
void UE::NiagaraInsights::FNiagaraProvider::EnumeratePerformance_GT(double StartTime,double EndTime,bool bIncludeOverlapping,TFunction<void (const FSystemPerformanceFrame_GT &)> Evaluate) const
```

AST · строки 133–156

```
135 Объявляет — TraceServices::FProviderReadScopeLock ReadLock(*this);
137 Объявляет — const int32 Num = PerformanceFrames_GT.Num();
138 Если (Num == 0)
140   Завершает вызов без значения
143 Объявляет — int32 StartIndex = Algo::LowerBoundBy(PerformanceFrames_GT, StartTime, &FSystemPerformanceFrame_GT::Time);
144 Объявляет — int32 EndIndex = Algo::UpperBoundBy(PerformanceFrames_GT, EndTime, &FSystemPerformanceFrame_GT::Time);
146 Если (bIncludeOverlapping)
148   Записывает в StartIndex значение FMath::Max(StartIndex - 1, 0)
149   Записывает в EndIndex значение FMath::Min(EndIndex + 1, Num)
152 Цикл — for (int32 i = StartIndex; i < EndIndex; ++i)
154   Вызывает Evaluate(PerformanceFrames_GT[i])
```

<a id="sym-403661"></a>

## UE::NiagaraInsights::FNiagaraProvider::EnumeratePerformance_RT

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.cpp, строка 158 · function

```
void UE::NiagaraInsights::FNiagaraProvider::EnumeratePerformance_RT(double StartTime,double EndTime,bool bIncludeOverlapping,TFunction<void (const FSystemPerformanceFrame_RT &)> Evaluate) const
```

AST · строки 158–181

```
160 Объявляет — TraceServices::FProviderReadScopeLock ReadLock(*this);
162 Объявляет — const int32 Num = PerformanceFrames_RT.Num();
163 Если (Num == 0)
165   Завершает вызов без значения
168 Объявляет — int32 StartIndex = Algo::LowerBoundBy(PerformanceFrames_RT, StartTime, &FSystemPerformanceFrame_RT::Time);
169 Объявляет — int32 EndIndex = Algo::UpperBoundBy(PerformanceFrames_RT, EndTime, &FSystemPerformanceFrame_RT::Time);
171 Если (bIncludeOverlapping)
173   Записывает в StartIndex значение FMath::Max(StartIndex - 1, 0)
174   Записывает в EndIndex значение FMath::Min(EndIndex + 1, Num)
177 Цикл — for (int32 i = StartIndex; i < EndIndex; ++i)
179   Вызывает Evaluate(PerformanceFrames_RT[i])
```

<a id="sym-403662"></a>

## UE::NiagaraInsights::FNiagaraProvider::AddComponentActivate

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.cpp, строка 183 · function

```
void UE::NiagaraInsights::FNiagaraProvider::AddComponentActivate(double EventTime,FStringView ComponentName,bool bReset,bool bIsScalabilityCull,bool bAwaitingActivationDueToNotReady)
```

AST · строки 183–191

```
185 Объявляет — TraceServices::FProviderEditScopeLock WriteLock(*this);
187 Объявляет — FLifetimeEvent& Event = LifetimeEvents.AddDefaulted_GetRef();
188 Записывает в Event.Time значение EventTime
189 Вызывает Private::ParseComponentName(Event, ComponentName)
190 Вызывает Event.Payload.Emplace<FLifetimeEvent::FActivate>(bReset, bIsScalabilityCull, bAwaitingActivationDueToNotReady)
```

<a id="sym-403663"></a>

## UE::NiagaraInsights::FNiagaraProvider::AddComponentDeactivate

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.cpp, строка 193 · function

```
void UE::NiagaraInsights::FNiagaraProvider::AddComponentDeactivate(double EventTime,FStringView ComponentName,bool bImmediate,bool bIsScalabilityCull)
```

AST · строки 193–201

```
195 Объявляет — TraceServices::FProviderEditScopeLock WriteLock(*this);
197 Объявляет — FLifetimeEvent& Event = LifetimeEvents.AddDefaulted_GetRef();
198 Записывает в Event.Time значение EventTime
199 Вызывает Private::ParseComponentName(Event, ComponentName)
200 Вызывает Event.Payload.Emplace<FLifetimeEvent::FDeactivate>(bImmediate, bIsScalabilityCull)
```

<a id="sym-403664"></a>

## UE::NiagaraInsights::FNiagaraProvider::AddComponentComplete

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.cpp, строка 203 · function

```
void UE::NiagaraInsights::FNiagaraProvider::AddComponentComplete(double EventTime,FStringView ComponentName,bool bExternalCompletion)
```

AST · строки 203–211

```
205 Объявляет — TraceServices::FProviderEditScopeLock WriteLock(*this);
207 Объявляет — FLifetimeEvent& Event = LifetimeEvents.AddDefaulted_GetRef();
208 Записывает в Event.Time значение EventTime
209 Вызывает Private::ParseComponentName(Event, ComponentName)
210 Вызывает Event.Payload.Emplace<FLifetimeEvent::FComplete>(bExternalCompletion)
```

<a id="sym-403665"></a>

## UE::NiagaraInsights::FNiagaraProvider::EnumerateComponentEvent

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.cpp, строка 213 · function

```
void UE::NiagaraInsights::FNiagaraProvider::EnumerateComponentEvent(double StartTime,double EndTime,TFunction<void (const FLifetimeEvent &)> Evaluate) const
```

AST · строки 213–228

```
215 Объявляет — TraceServices::FProviderReadScopeLock ReadLock(*this);
217 Объявляет — const int32 StartIndex = Algo::LowerBoundBy(LifetimeEvents, StartTime, &FLifetimeEvent::Time);
218 Объявляет — const int32 Num = LifetimeEvents.Num();
219 Цикл — for (int32 i = StartIndex; i < Num; ++i)
221   Объявляет — const FLifetimeEvent& Event = LifetimeEvents[i];
222   Если (Event.Time > EndTime)
224     Выходит из ближайшего цикла или switch — break;
226   Вызывает Evaluate(Event)
```

<a id="sym-403666"></a>

## UE::NiagaraInsights::FNiagaraProvider::AddDataChannelPublish

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.cpp, строка 230 · function

```
void UE::NiagaraInsights::FNiagaraProvider::AddDataChannelPublish(double EventTime,FStringView SourceName,bool bGpuRequest,bool bVisibleToGame,bool bVisibleToCPUSims,bool bVisibleToGPUSims,uint32 NumInstances,uint32 NumInstanceAllocated)
```

AST · строки 230–237

```
232 Объявляет — TraceServices::FProviderEditScopeLock WriteLock(*this);
234 Объявляет — FDataChannelEvent& Event = DataChannelEvents.AddDefaulted_GetRef();
235 Записывает в Event.Time значение EventTime
236 Вызывает Event.Payload.Emplace<FDataChannelEvent::FPublish>(FString(SourceName), bGpuRequest, bVisibleToGame, bVisibleToCPUSims, bVisibleToGPUSims, NumInstances, NumInstanceAllocated)
```

<a id="sym-403667"></a>

## UE::NiagaraInsights::FNiagaraProvider::AddDataChannelWrite

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.cpp, строка 239 · function

```
void UE::NiagaraInsights::FNiagaraProvider::AddDataChannelWrite(double EventTime,FStringView DataChannelName,FStringView SourceName,int32 NumInstances,bool bVisibleToGame,bool bVisibleToCPU,bool bVisibleToGPU)
```

AST · строки 239–246

```
241 Объявляет — TraceServices::FProviderEditScopeLock WriteLock(*this);
243 Объявляет — FDataChannelEvent& Event = DataChannelEvents.AddDefaulted_GetRef();
244 Записывает в Event.Time значение EventTime
245 Вызывает Event.Payload.Emplace<FDataChannelEvent::FWrite>(FString(DataChannelName), FString(SourceName), NumInstances, bVisibleToGame, bVisibleToCPU, bVisibleToGPU)
```

<a id="sym-403668"></a>

## UE::NiagaraInsights::FNiagaraProvider::EnumerateDataChannelEvent

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.cpp, строка 248 · function

```
void UE::NiagaraInsights::FNiagaraProvider::EnumerateDataChannelEvent(double StartTime,double EndTime,TFunction<void (const FDataChannelEvent &)> Evaluate) const
```

AST · строки 248–263

```
250 Объявляет — TraceServices::FProviderReadScopeLock ReadLock(*this);
252 Объявляет — const int32 StartIndex = Algo::LowerBoundBy(DataChannelEvents, StartTime, &FDataChannelEvent::Time);
253 Объявляет — const int32 Num = DataChannelEvents.Num();
254 Цикл — for (int32 i = StartIndex; i < Num; ++i)
256   Объявляет — const FDataChannelEvent& Event = DataChannelEvents[i];
257   Если (Event.Time > EndTime)
259     Выходит из ближайшего цикла или switch — break;
261   Вызывает Evaluate(Event)
```

<a id="sym-403669"></a>

## UE::NiagaraInsights::FNiagaraProvider::FNiagaraProvider

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.h, строка 105 · prototype

```
UE::NiagaraInsights::FNiagaraProvider::FNiagaraProvider(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0404.md#sym-403649)

<a id="sym-403670"></a>

## UE::NiagaraInsights::FNiagaraProvider::BeginRead

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.h, строка 108 · prototype

```
void UE::NiagaraInsights::FNiagaraProvider::BeginRead() const
```

[Разбор связанной реализации](symbols-0404.md#sym-403650)

Комментарий исходника

```
Begin: TraceServices::IProvider Impl
```

<a id="sym-403671"></a>

## UE::NiagaraInsights::FNiagaraProvider::EndRead

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.h, строка 109 · prototype

```
void UE::NiagaraInsights::FNiagaraProvider::EndRead() const
```

[Разбор связанной реализации](symbols-0404.md#sym-403651)

<a id="sym-403672"></a>

## UE::NiagaraInsights::FNiagaraProvider::ReadAccessCheck

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.h, строка 110 · prototype

```
void UE::NiagaraInsights::FNiagaraProvider::ReadAccessCheck() const
```

[Разбор связанной реализации](symbols-0404.md#sym-403652)

<a id="sym-403673"></a>

## UE::NiagaraInsights::FNiagaraProvider::BeginEdit

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.h, строка 114 · prototype

```
void UE::NiagaraInsights::FNiagaraProvider::BeginEdit() const
```

[Разбор связанной реализации](symbols-0404.md#sym-403653)

Комментарий исходника

```
Begin: TraceServices::IEditableProvider Impl
```

<a id="sym-403674"></a>

## UE::NiagaraInsights::FNiagaraProvider::EndEdit

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.h, строка 115 · prototype

```
void UE::NiagaraInsights::FNiagaraProvider::EndEdit() const
```

[Разбор связанной реализации](symbols-0404.md#sym-403654)

<a id="sym-403675"></a>

## UE::NiagaraInsights::FNiagaraProvider::EditAccessCheck

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.h, строка 116 · prototype

```
void UE::NiagaraInsights::FNiagaraProvider::EditAccessCheck() const
```

[Разбор связанной реализации](symbols-0404.md#sym-403655)

<a id="sym-403676"></a>

## UE::NiagaraInsights::FNiagaraProvider::GetProviderName

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.h, строка 119 · prototype

```
FName UE::NiagaraInsights::FNiagaraProvider::GetProviderName()
```

[Разбор связанной реализации](symbols-0404.md#sym-403656)

<a id="sym-403677"></a>

## UE::NiagaraInsights::FNiagaraProvider::HasAnyData

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.h, строка 122 · prototype

```
bool UE::NiagaraInsights::FNiagaraProvider::HasAnyData() const
```

[Разбор связанной реализации](symbols-0404.md#sym-403657)

Комментарий исходника

```
Returns true if any trace events have been received
```

<a id="sym-403678"></a>

## UE::NiagaraInsights::FNiagaraProvider::AddSystemPerformance_GT

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.h, строка 125 · prototype

```
void UE::NiagaraInsights::FNiagaraProvider::AddSystemPerformance_GT(double EventTime,FStringView SystemName,uint64 NumInstances,double TickGameThreadSeconds,double TickConcurrentSeconds,double FinalizeSeconds,double EndOfFrameSeconds,double ActivationSeconds,double WaitSeconds,uint64 MemoryBytes)
```

[Разбор связанной реализации](symbols-0404.md#sym-403658)

Комментарий исходника

```
Add system performance data for the game thread
```

<a id="sym-403679"></a>

## UE::NiagaraInsights::FNiagaraProvider::AddSystemPerformance_RT

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.h, строка 127 · prototype

```
void UE::NiagaraInsights::FNiagaraProvider::AddSystemPerformance_RT(double EventTime,FStringView SystemName,uint64 NumInstances,double RenderUpdateSeconds,double GetDynamicMeshElementsSeconds,uint64 GpuNumInstances,uint64 GpuTotalMicroseconds)
```

[Разбор связанной реализации](symbols-0404.md#sym-403659)

Комментарий исходника

```
Add system performnace data for the render thread
```

<a id="sym-403680"></a>

## UE::NiagaraInsights::FNiagaraProvider::EnumeratePerformance_GT

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.h, строка 130 · prototype

```
void UE::NiagaraInsights::FNiagaraProvider::EnumeratePerformance_GT(double StartTime,double EndTime,bool bIncludeOverlapping,TFunction<void (const FSystemPerformanceFrame_GT &)> Evaluate) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403660)

Комментарий исходника

```
Enumerate a range of game thread frames
```

<a id="sym-403681"></a>

## UE::NiagaraInsights::FNiagaraProvider::EnumeratePerformance_RT

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.h, строка 132 · prototype

```
void UE::NiagaraInsights::FNiagaraProvider::EnumeratePerformance_RT(double StartTime,double EndTime,bool bIncludeOverlapping,TFunction<void (const FSystemPerformanceFrame_RT &)> Evaluate) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403661)

Комментарий исходника

```
Enumerate a range of render thread frames
```

<a id="sym-403682"></a>

## UE::NiagaraInsights::FNiagaraProvider::AddComponentActivate

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.h, строка 135 · prototype

```
void UE::NiagaraInsights::FNiagaraProvider::AddComponentActivate(double EventTime,FStringView ComponentName,bool bReset,bool bIsScalabilityCull,bool bAwaitingActivationDueToNotReady)
```

[Разбор связанной реализации](symbols-0404.md#sym-403662)

Комментарий исходника

```
Add component activate event
```

<a id="sym-403683"></a>

## UE::NiagaraInsights::FNiagaraProvider::AddComponentDeactivate

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.h, строка 137 · prototype

```
void UE::NiagaraInsights::FNiagaraProvider::AddComponentDeactivate(double EventTime,FStringView ComponentName,bool bImmediate,bool bIsScalabilityCull)
```

[Разбор связанной реализации](symbols-0404.md#sym-403663)

Комментарий исходника

```
Add component deactivate event
```

<a id="sym-403684"></a>

## UE::NiagaraInsights::FNiagaraProvider::AddComponentComplete

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.h, строка 139 · prototype

```
void UE::NiagaraInsights::FNiagaraProvider::AddComponentComplete(double EventTime,FStringView ComponentName,bool bExternalCompletion)
```

[Разбор связанной реализации](symbols-0404.md#sym-403664)

Комментарий исходника

```
Add component complete event
```

<a id="sym-403685"></a>

## UE::NiagaraInsights::FNiagaraProvider::EnumerateComponentEvent

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.h, строка 142 · prototype

```
void UE::NiagaraInsights::FNiagaraProvider::EnumerateComponentEvent(double StartTime,double EndTime,TFunction<void (const FLifetimeEvent &)> Evaluate) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403665)

Комментарий исходника

```
Enumerate a range of component events
```

<a id="sym-403686"></a>

## UE::NiagaraInsights::FNiagaraProvider::AddDataChannelPublish

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.h, строка 145 · prototype

```
void UE::NiagaraInsights::FNiagaraProvider::AddDataChannelPublish(double EventTime,FStringView SourceName,bool bGpuRequest,bool bVisibleToGame,bool bVisibleToCPUSims,bool bVisibleToGPUSims,uint32 NumInstances,uint32 NumInstanceAllocated)
```

[Разбор связанной реализации](symbols-0404.md#sym-403666)

Комментарий исходника

```
Add data channel publish event
```

<a id="sym-403687"></a>

## UE::NiagaraInsights::FNiagaraProvider::AddDataChannelWrite

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.h, строка 147 · prototype

```
void UE::NiagaraInsights::FNiagaraProvider::AddDataChannelWrite(double EventTime,FStringView DataChannelName,FStringView SourceName,int32 NumInstances,bool bVisibleToGame,bool bVisibleToCPU,bool bVisibleToGPU)
```

[Разбор связанной реализации](symbols-0404.md#sym-403667)

Комментарий исходника

```
Add data channel write event
```

<a id="sym-403688"></a>

## UE::NiagaraInsights::FNiagaraProvider::EnumerateDataChannelEvent

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraProvider.h, строка 150 · prototype

```
void UE::NiagaraInsights::FNiagaraProvider::EnumerateDataChannelEvent(double StartTime,double EndTime,TFunction<void (const FDataChannelEvent &)> Evaluate) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403668)

Комментарий исходника

```
Enumerate a range of data channel events
```

<a id="sym-403689"></a>

## UE::NiagaraInsights::FNiagaraTimingViewExtender::OnBeginSession

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTimingViewExtender.cpp, строка 12 · function

```
void UE::NiagaraInsights::FNiagaraTimingViewExtender::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

AST · строки 12–28

```
14 Если (InSession.GetName() != FInsightsManagerTabs::TimingProfilerTabId)
16   Завершает вызов без значения
19 Объявляет — FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InSession);
20 Если (PerSessionData == nullptr)
22   Записывает в PerSessionData значение &PerSessionDataMap.Add(&InSession)
23   Записывает в PerSessionData->SharedData значение MakeUnique<FNiagaraTimingViewSession>()
26 Вызывает PerSessionData->SharedData->OnBeginSession(InSession)
27 Вызывает OnSessionBegun.Broadcast(*PerSessionData->SharedData)
```

<a id="sym-403690"></a>

## UE::NiagaraInsights::FNiagaraTimingViewExtender::FindFirstActiveSession

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTimingViewExtender.cpp, строка 30 · function

```
FNiagaraTimingViewSession * UE::NiagaraInsights::FNiagaraTimingViewExtender::FindFirstActiveSession()
```

AST · строки 30–40

```
32 Перебор — for (auto& KV : PerSessionDataMap)
34   Если (KV.Value.SharedData.IsValid())
36     Возвращает KV.Value.SharedData.Get()
39 Возвращает nullptr
```

<a id="sym-403691"></a>

## UE::NiagaraInsights::FNiagaraTimingViewExtender::OnEndSession

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTimingViewExtender.cpp, строка 42 · function

```
void UE::NiagaraInsights::FNiagaraTimingViewExtender::OnEndSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

AST · строки 42–57

```
44 Если (InSession.GetName() != FInsightsManagerTabs::TimingProfilerTabId)
46   Завершает вызов без значения
49 Объявляет — FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InSession);
50 Если (PerSessionData != nullptr)
52   Вызывает OnSessionEnded.Broadcast(*PerSessionData->SharedData)
53   Вызывает PerSessionData->SharedData->OnEndSession(InSession)
56 Вызывает PerSessionDataMap.Remove(&InSession)
```

<a id="sym-403692"></a>

## UE::NiagaraInsights::FNiagaraTimingViewExtender::Tick

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTimingViewExtender.cpp, строка 59 · function

```
void UE::NiagaraInsights::FNiagaraTimingViewExtender::Tick(UE::Insights::Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 59–66

```
61 Объявляет — FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InSession);
62 Если (PerSessionData != nullptr)
64   Вызывает PerSessionData->SharedData->Tick(InSession, InAnalysisSession)
```

<a id="sym-403693"></a>

## UE::NiagaraInsights::FNiagaraTimingViewExtender::ExtendFilterMenu

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTimingViewExtender.cpp, строка 68 · function

```
void UE::NiagaraInsights::FNiagaraTimingViewExtender::ExtendFilterMenu(UE::Insights::Timing::ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

AST · строки 68–75

```
70 Объявляет — FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InSession);
71 Если (PerSessionData != nullptr)
73   Вызывает PerSessionData->SharedData->ExtendFilterMenu(InMenuBuilder)
```

<a id="sym-403694"></a>

## UE::NiagaraInsights::FNiagaraTimingViewExtender::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTimingViewExtender.h, строка 19 · prototype

```
UE::NiagaraInsights::FNiagaraTimingViewExtender::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSessionBegun,FNiagaraTimingViewSession &)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSessionBegun,FNiagaraTimingViewSession &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-403695"></a>

## UE::NiagaraInsights::FNiagaraTimingViewExtender::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTimingViewExtender.h, строка 20 · prototype

```
UE::NiagaraInsights::FNiagaraTimingViewExtender::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSessionEnded,FNiagaraTimingViewSession &)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSessionEnded,FNiagaraTimingViewSession &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-403696"></a>

## UE::NiagaraInsights::FNiagaraTimingViewExtender::OnBeginSession

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTimingViewExtender.h, строка 23 · prototype

```
void UE::NiagaraInsights::FNiagaraTimingViewExtender::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0404.md#sym-403689)

Комментарий исходника

```
~ Begin UE::Insights::Timing::ITimingViewExtender impl
```

<a id="sym-403697"></a>

## UE::NiagaraInsights::FNiagaraTimingViewExtender::OnEndSession

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTimingViewExtender.h, строка 24 · prototype

```
void UE::NiagaraInsights::FNiagaraTimingViewExtender::OnEndSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0404.md#sym-403691)

<a id="sym-403698"></a>

## UE::NiagaraInsights::FNiagaraTimingViewExtender::Tick

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTimingViewExtender.h, строка 25 · prototype

```
void UE::NiagaraInsights::FNiagaraTimingViewExtender::Tick(UE::Insights::Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

[Разбор связанной реализации](symbols-0404.md#sym-403692)

<a id="sym-403699"></a>

## UE::NiagaraInsights::FNiagaraTimingViewExtender::ExtendFilterMenu

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTimingViewExtender.h, строка 26 · prototype

```
void UE::NiagaraInsights::FNiagaraTimingViewExtender::ExtendFilterMenu(UE::Insights::Timing::ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0404.md#sym-403693)

<a id="sym-403700"></a>

## UE::NiagaraInsights::FNiagaraTimingViewExtender::FindFirstActiveSession

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTimingViewExtender.h, строка 31 · prototype

```
FNiagaraTimingViewSession * UE::NiagaraInsights::FNiagaraTimingViewExtender::FindFirstActiveSession()
```

[Разбор связанной реализации](symbols-0404.md#sym-403690)

Комментарий исходника

```
Returns the first active Niagara timing-view session, or nullptr if none has started.
The stats view uses this to bind to the range-selection delegate.
```

<a id="sym-403701"></a>

## UE::NiagaraInsights::FNiagaraTimingViewSession::OnBeginSession

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTimingViewSession.cpp, строка 17 · function

```
void UE::NiagaraInsights::FNiagaraTimingViewSession::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InTimingViewSession)
```

AST · строки 17–26

```
19 Записывает в TimingViewSession значение &InTimingViewSession
21 Вызывает DataChannelTrack.Reset()
22 Вызывает InstanceLifecycleTrack.Reset()
23 Вызывает PerformanceGraphTrack.Reset()
25 Вызывает InTimingViewSession.OnSelectionChanged().AddRaw(this, &FNiagaraTimingViewSession::HandleTimingViewSelectionChanged)
```

<a id="sym-403702"></a>

## UE::NiagaraInsights::FNiagaraTimingViewSession::OnEndSession

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTimingViewSession.cpp, строка 28 · function

```
void UE::NiagaraInsights::FNiagaraTimingViewSession::OnEndSession(UE::Insights::Timing::ITimingViewSession & InTimingViewSession)
```

AST · строки 28–37

```
30 Вызывает InTimingViewSession.OnSelectionChanged().RemoveAll(this)
32 Вызывает DataChannelTrack.Reset()
33 Вызывает InstanceLifecycleTrack.Reset()
34 Вызывает PerformanceGraphTrack.Reset()
35 Записывает в TimingViewSession значение nullptr
36 Записывает в AnalysisSession значение nullptr
```

<a id="sym-403703"></a>

## UE::NiagaraInsights::FNiagaraTimingViewSession::HandleTimingViewSelectionChanged

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTimingViewSession.cpp, строка 39 · function

```
void UE::NiagaraInsights::FNiagaraTimingViewSession::HandleTimingViewSelectionChanged(UE::Insights::Timing::ETimeChangedFlags,double StartTime,double EndTime)
```

AST · строки 39–44

```
41 Записывает в SelectionStartTime значение StartTime
42 Записывает в SelectionEndTime значение EndTime
43 Вызывает OnRangeChanged.Broadcast(StartTime, EndTime)
```

<a id="sym-403704"></a>

## UE::NiagaraInsights::FNiagaraTimingViewSession::Tick

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTimingViewSession.cpp, строка 46 · function

```
void UE::NiagaraInsights::FNiagaraTimingViewSession::Tick(UE::Insights::Timing::ITimingViewSession & InTimingViewSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 46–78

```
48 Записывает в AnalysisSession значение &InAnalysisSession
50 Объявляет — const FNiagaraProvider* NiagaraProvider = InAnalysisSession.ReadProvider<FNiagaraProvider>(FNiagaraProvider::GetProviderName());
52 Если (NiagaraProvider)
54   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
56   Если (!InstanceLifecycleTrack.IsValid() && NiagaraProvider->HasAnyData())
58     Объявляет — constexpr int32 TrackOrder = MAX_int32 / 2;
60     Записывает в PerformanceGraphTrack значение MakeShared<FNiagaraPerformanceGraphTrack>(*this)
61     Вызывает PerformanceGraphTrack->SetVisibilityFlag(bTrackVisible)
62     Вызывает PerformanceGraphTrack->SetOrder(TrackOrder)
63     Вызывает InTimingViewSession.AddScrollableTrack(PerformanceGraphTrack)
65     Записывает в InstanceLifecycleTrack значение MakeShared<FNiagaraInstanceLifecycleTrack>(*this)
66     Вызывает InstanceLifecycleTrack->SetVisibilityFlag(bTrackVisible)
67     Вызывает InstanceLifecycleTrack->SetOrder(TrackOrder + 1)
68     Вызывает InTimingViewSession.AddScrollableTrack(InstanceLifecycleTrack)
70     Записывает в DataChannelTrack значение MakeShared<FNiagaraDataChannelTrack>(*this)
71     Вызывает DataChannelTrack->SetVisibilityFlag(bTrackVisible)
72     Вызывает DataChannelTrack->SetOrder(TrackOrder + 2)
73     Вызывает InTimingViewSession.AddScrollableTrack(DataChannelTrack)
75     Вызывает InTimingViewSession.InvalidateScrollableTracksOrder()
```

<a id="sym-403705"></a>

## UE::NiagaraInsights::FNiagaraTimingViewSession::ExtendFilterMenu

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTimingViewSession.cpp, строка 80 · function

```
void UE::NiagaraInsights::FNiagaraTimingViewSession::ExtendFilterMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 80–98

```
82 Вызывает InMenuBuilder.BeginSection("NiagaraTracks", LOCTEXT("NiagaraHeader", "Niagara"))
84 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("NiagaraTimingTracks", "Niagara Tracks"), LOCTEXT("NiagaraTimingTracks_Tooltip", "Show/hide the Niagara track"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FNiagaraTimingViewSession::ToggleNiagaraTrack), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return bTrackVisible; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
97 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-403706"></a>

## UE::NiagaraInsights::FNiagaraTimingViewSession::ExtendFilterMenu::__anon9c50dfce0102

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTimingViewSession.cpp, строка 91 · function

```
UE::NiagaraInsights::FNiagaraTimingViewSession::ExtendFilterMenu::__anon9c50dfce0102()
```

Лямбда AST · строки 91–91

```
91 Захват лямбды — [this]
91 Возвращает bTrackVisible
```

<a id="sym-403707"></a>

## UE::NiagaraInsights::FNiagaraTimingViewSession::ToggleNiagaraTrack

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTimingViewSession.cpp, строка 100 · function

```
void UE::NiagaraInsights::FNiagaraTimingViewSession::ToggleNiagaraTrack()
```

AST · строки 100–116

```
102 Записывает в bTrackVisible значение !bTrackVisible
104 Если (DataChannelTrack)
106   Вызывает DataChannelTrack->SetVisibilityFlag(bTrackVisible)
108 Если (InstanceLifecycleTrack)
110   Вызывает InstanceLifecycleTrack->SetVisibilityFlag(bTrackVisible)
112 Если (PerformanceGraphTrack)
114   Вызывает PerformanceGraphTrack->SetVisibilityFlag(bTrackVisible)
```

<a id="sym-403708"></a>

## UE::NiagaraInsights::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTimingViewSession.h, строка 21 · prototype

```
UE::NiagaraInsights::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnNiagaraTimingRangeChanged,double,double)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNiagaraTimingRangeChanged,double,double). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-403709"></a>

## UE::NiagaraInsights::FNiagaraTimingViewSession::OnBeginSession

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTimingViewSession.h, строка 26 · prototype

```
void UE::NiagaraInsights::FNiagaraTimingViewSession::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InTimingViewSession)
```

[Разбор связанной реализации](symbols-0404.md#sym-403701)

<a id="sym-403710"></a>

## UE::NiagaraInsights::FNiagaraTimingViewSession::OnEndSession

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTimingViewSession.h, строка 27 · prototype

```
void UE::NiagaraInsights::FNiagaraTimingViewSession::OnEndSession(UE::Insights::Timing::ITimingViewSession & InTimingViewSession)
```

[Разбор связанной реализации](symbols-0404.md#sym-403702)

<a id="sym-403711"></a>

## UE::NiagaraInsights::FNiagaraTimingViewSession::Tick

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTimingViewSession.h, строка 28 · prototype

```
void UE::NiagaraInsights::FNiagaraTimingViewSession::Tick(UE::Insights::Timing::ITimingViewSession & InTimingViewSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

[Разбор связанной реализации](symbols-0404.md#sym-403704)

<a id="sym-403712"></a>

## UE::NiagaraInsights::FNiagaraTimingViewSession::ExtendFilterMenu

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTimingViewSession.h, строка 29 · prototype

```
void UE::NiagaraInsights::FNiagaraTimingViewSession::ExtendFilterMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0404.md#sym-403705)

<a id="sym-403713"></a>

## UE::NiagaraInsights::FNiagaraTimingViewSession::IsAnalysisSessionValid

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTimingViewSession.h, строка 31 · function

```
bool UE::NiagaraInsights::FNiagaraTimingViewSession::IsAnalysisSessionValid() const
```

Результат определяет оператор != для левого операнда AnalysisSession и правого операнда nullptr.

AST · строки 31–31

```
31 Возвращает AnalysisSession != nullptr
```

<a id="sym-403714"></a>

## UE::NiagaraInsights::FNiagaraTimingViewSession::GetAnalysisSession

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTimingViewSession.h, строка 32 · function

```
const TraceServices::IAnalysisSession & UE::NiagaraInsights::FNiagaraTimingViewSession::GetAnalysisSession() const
```

Границы Ctags · строки 32–32

```
32 Вызывает check(AnalysisSession)
32 Возвращает *AnalysisSession
```

<a id="sym-403715"></a>

## UE::NiagaraInsights::FNiagaraTimingViewSession::GetSelectionStartTime

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTimingViewSession.h, строка 34 · function

```
double UE::NiagaraInsights::FNiagaraTimingViewSession::GetSelectionStartTime() const
```

AST · строки 34–34

```
34 Возвращает SelectionStartTime
```

<a id="sym-403716"></a>

## UE::NiagaraInsights::FNiagaraTimingViewSession::GetSelectionEndTime

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTimingViewSession.h, строка 35 · function

```
double UE::NiagaraInsights::FNiagaraTimingViewSession::GetSelectionEndTime() const
```

AST · строки 35–35

```
35 Возвращает SelectionEndTime
```

<a id="sym-403717"></a>

## UE::NiagaraInsights::FNiagaraTimingViewSession::ToggleNiagaraTrack

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTimingViewSession.h, строка 41 · prototype

```
void UE::NiagaraInsights::FNiagaraTimingViewSession::ToggleNiagaraTrack()
```

[Разбор связанной реализации](symbols-0404.md#sym-403707)

Комментарий исходника

```
Show / hide the track
```

<a id="sym-403718"></a>

## UE::NiagaraInsights::FNiagaraTimingViewSession::HandleTimingViewSelectionChanged

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTimingViewSession.h, строка 44 · prototype

```
void UE::NiagaraInsights::FNiagaraTimingViewSession::HandleTimingViewSelectionChanged(UE::Insights::Timing::ETimeChangedFlags Flags,double StartTime,double EndTime)
```

[Разбор связанной реализации](symbols-0404.md#sym-403703)

<a id="sym-403719"></a>

## UE::NiagaraInsights::FNiagaraTraceModule::GetModuleInfo

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTraceModule.cpp, строка 14 · function

```
void UE::NiagaraInsights::FNiagaraTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

AST · строки 14–18

```
16 Записывает в OutModuleInfo.Name значение Private::ModuleName
17 Записывает в OutModuleInfo.DisplayName значение TEXT("Niagara")
```

<a id="sym-403720"></a>

## UE::NiagaraInsights::FNiagaraTraceModule::OnAnalysisBegin

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTraceModule.cpp, строка 20 · function

```
void UE::NiagaraInsights::FNiagaraTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & InSession)
```

AST · строки 20–26

```
22 Объявляет — TSharedPtr<FNiagaraProvider> Provider = MakeShared<FNiagaraProvider>(InSession);
23 Вызывает InSession.AddProvider(FNiagaraProvider::GetProviderName(), Provider)
25 Вызывает InSession.AddAnalyzer(new FNiagaraAnalyzer(InSession, *Provider))
```

<a id="sym-403721"></a>

## UE::NiagaraInsights::FNiagaraTraceModule::GetLoggers

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTraceModule.cpp, строка 28 · function

```
void UE::NiagaraInsights::FNiagaraTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

AST · строки 28–31

```
30 Вызывает OutLoggers.Add(TEXT("Niagara"))
```

<a id="sym-403722"></a>

## UE::NiagaraInsights::FNiagaraTraceModule::GenerateReports

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTraceModule.cpp, строка 33 · function

```
void UE::NiagaraInsights::FNiagaraTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

AST · строки 33–36

```
34 Пустое тело функции.
```

<a id="sym-403723"></a>

## UE::NiagaraInsights::FNiagaraTraceModule::GetModuleInfo

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTraceModule.h, строка 14 · prototype

```
void UE::NiagaraInsights::FNiagaraTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0404.md#sym-403719)

Комментарий исходника

```
~ Begin TraceServices::IModule interface
```

<a id="sym-403724"></a>

## UE::NiagaraInsights::FNiagaraTraceModule::OnAnalysisBegin

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTraceModule.h, строка 15 · prototype

```
void UE::NiagaraInsights::FNiagaraTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0404.md#sym-403720)

<a id="sym-403725"></a>

## UE::NiagaraInsights::FNiagaraTraceModule::GetLoggers

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTraceModule.h, строка 16 · prototype

```
void UE::NiagaraInsights::FNiagaraTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

[Разбор связанной реализации](symbols-0404.md#sym-403721)

<a id="sym-403726"></a>

## UE::NiagaraInsights::FNiagaraTraceModule::GenerateReports

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTraceModule.h, строка 17 · prototype

```
void UE::NiagaraInsights::FNiagaraTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

[Разбор связанной реализации](symbols-0404.md#sym-403722)

<a id="sym-403727"></a>

## UE::NiagaraInsights::FNiagaraTraceModule::GetCommandLineArgument

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/NiagaraTraceModule.h, строка 18 · function

```
const TCHAR * UE::NiagaraInsights::FNiagaraTraceModule::GetCommandLineArgument()
```

Возвращает результат TEXT с аргументами "niagaratrace". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает TEXT("niagaratrace")
```

<a id="sym-403728"></a>

## UE::NiagaraInsights::SNiagaraStatsTableRow::SLATE_BEGIN_ARGS

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 41 · function

```
UE::NiagaraInsights::SNiagaraStatsTableRow::SLATE_BEGIN_ARGS(SNiagaraStatsTableRow)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-403729"></a>

## UE::NiagaraInsights::SNiagaraStatsTableRow::SLATE_ARGUMENT

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 42 · function

```
UE::NiagaraInsights::SNiagaraStatsTableRow::SLATE_ARGUMENT(FNiagaraStatsRowPtr,Row)
```

Границы Ctags · строки 42–53

```
49 Записывает в Row значение InArgs._Row
50 Записывает в PrimaryColumnLabel значение InArgs._PrimaryColumnLabel
51 Записывает в SecondaryColumnLabel значение InArgs._SecondaryColumnLabel
52 Вызывает SMultiColumnTableRow::Construct(SMultiColumnTableRow::FArguments(), InOwnerTable)
```

<a id="sym-403730"></a>

## UE::NiagaraInsights::SNiagaraStatsTableRow::GenerateWidgetForColumn

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 55 · function

```
TSharedRef<SWidget> UE::NiagaraInsights::SNiagaraStatsTableRow::GenerateWidgetForColumn(const FName & ColumnId)
```

AST · строки 55–101

```
57 Если (!Row.IsValid())
59   Возвращает SNullWidget::NullWidget
62 Объявляет — const FMargin CellPad(4.f, 2.f);
64 Если (ColumnId == ColId_Rank)
66   Возвращает SNew(SBox).Padding(CellPad).HAlign(HAlign_Center) [ SNew(STextBlock) .Text(FText::AsNumber(Row->Rank)) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ]
73 Если (ColumnId == ColId_System)
75   Возвращает SNew(SBox).Padding(CellPad) [ SNew(STextBlock) .Text(FText::FromString(Row->SystemName)) .ToolTipText(FText::FromString(Row->SystemName)) ]
82 Если (ColumnId == ColId_Primary)
84   Объявляет — const FString Formatted = FString::Printf(TEXT("%.3f %s"), Row->PrimaryValue, *Row->PrimaryUnit);
85   Возвращает SNew(SBox).Padding(CellPad).HAlign(HAlign_Right) [ SNew(STextBlock).Text(FText::FromString(Formatted)) ]
90 Если (ColumnId == ColId_Secondary)
92   Объявляет — const FString Formatted = FString::Printf(TEXT("%.3f %s"), Row->SecondaryValue, *Row->SecondaryUnit);
93   Возвращает SNew(SBox).Padding(CellPad).HAlign(HAlign_Right) [ SNew(STextBlock) .Text(FText::FromString(Formatted)) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ]
100 Возвращает SNullWidget::NullWidget
```

<a id="sym-403731"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::Construct

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 111 · function

```
void UE::NiagaraInsights::SNiagaraRangeStatsView::Construct(const FArguments & InArgs)
```

AST · строки 111–235

```
113 Записывает в RangeText значение LOCTEXT("NoRange", "No range selected")
114 Записывает в FrameCountText значение LOCTEXT("NoSession", "No active Niagara session")
117 Объявляет — auto MakeEmpty = [](TArray<FNiagaraStatsRowPtr>& Rows) { for (int32 i = 1; i <= 5; ++i) { auto Row = MakeShared<FNiagaraStatsRow>(); Row->Rank = i; Row->SystemName = TEXT("—"); Rows.Add(Row); } };
127 Вызывает MakeEmpty(Rows_InstanceCount)
128 Вызывает MakeEmpty(Rows_GTCostTotal)
129 Вызывает MakeEmpty(Rows_GTCostPerInst)
130 Вызывает MakeEmpty(Rows_RTCostTotal)
131 Вызывает MakeEmpty(Rows_RTCostPerInst)
132 Вызывает MakeEmpty(Rows_GpuCostTotal)
134 Операция — ChildSlot [ SNew(SVerticalBox) // ---- Range info header ---- + SVerticalBox::Slot() .AutoHeight() .Padding(4.f, 4.f, 4.f, 2.f) [ MakeRangeHeaderBar() ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) ] // ---- Six top-5 sections in a scroll box ---- + SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SScrollBox) + SScrollBox::Slot() [ MakeStatsSection( LOCTEXT("Sec_InstanceCount", "Top 5 by Instance Count"), Common::Color_InstanceCount, LOCTEXT("Col_AvgInstances", "Avg Instances (GT)"), LOCTEXT("Col_TotalGTms", "Total GT (ms)"), Rows_InstanceCount) ] + SScrollBox::Slot() .Padding(0.f, 4.f, 0.f, 0.f) [ MakeStatsSection( LOCTEXT("Sec_GTCostTotal", "Top 5 by Game Thread Cost"), Common::Color_GTCostTotal, LOCTEXT("Col_TotalGTms2", "Total GT (ms)"), LOCTEXT("Col_AvgInst2", "Avg Instances"), Rows_GTCostTotal) ] + SScrollBox::Slot() .Padding(0.f, 4.f, 0.f, 0.f) [ MakeStatsSection( LOCTEXT("Sec_GTCostPerInst", "Top 5 by GT Cost / Instance"), Common::Color_GTCostPerInst, LOCTEXT("Col_GTmsPerInst", "GT ms / Instance"), LOCTEXT("Col_TotalGT3", "Total GT (ms)"), Rows_GTCostPerInst) ] + SScrollBox::Slot() .Padding(0.f, 4.f, 0.f, 0.f) [ MakeStatsSection( LOCTEXT("Sec_RTCostTotal", "Top 5 by Render Thread Cost"), Common::Color_RTCostTotal, LOCTEXT("Col_TotalRTms", "Total RT (ms)"), LOCTEXT("Col_AvgInst3", "Avg Instances"), Rows_RTCostTotal) ] + SScrollBox::Slot() .Padding(0.f, 4.f, 0.f, 0.f) [ MakeStatsSection( LOCTEXT("Sec_RTCostPerInst", "Top 5 by RT Cost / Instance"), Common::Color_RTCostPerInst, LOCTEXT("Col_RTmsPerInst", "RT ms / Instance"), LOCTEXT("Col_TotalRT3", "Total RT (ms)"), Rows_RTCostPerInst) ] + SScrollBox::Slot() .Padding(0.f, 4.f, 0.f, 4.f) [ MakeStatsSection( LOCTEXT("Sec_GpuCostTotal", "Top 5 by GPU Cost"), Common::Color_GpuCostTotal, LOCTEXT("Col_TotalGPUms", "Total GPU (ms)"), LOCTEXT("Col_GpuInstances", "GPU Instances"), Rows_GpuCostTotal) ] ] ]
226 Вызывает TryBindToActiveSession()
229 Если (FModuleManager::Get().IsModuleLoaded("NiagaraInsights"))
231   Объявляет — FNiagaraInsightsModule& Module = FNiagaraInsightsModule::Get();
232   Вызывает Module.GetTimingViewExtender().OnSessionBegun.AddSP(this, &SNiagaraRangeStatsView::OnNiagaraTimingSessionBegun)
233   Вызывает Module.GetTimingViewExtender().OnSessionEnded.AddSP(this, &SNiagaraRangeStatsView::OnNiagaraTimingSessionEnded)
```

<a id="sym-403732"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::Construct::__anonb836faf70102

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 118 · function

```
UE::NiagaraInsights::SNiagaraRangeStatsView::Construct::__anonb836faf70102(TArray<FNiagaraStatsRowPtr>& Rows)
```

Лямбда AST · строки 118–126

```
117 Захват лямбды — []
119 Цикл — for (int32 i = 1; i <= 5; ++i)
121   Объявляет — auto Row = MakeShared<FNiagaraStatsRow>();
122   Записывает в Row->Rank значение i
123   Записывает в Row->SystemName значение TEXT("—")
124   Вызывает Rows.Add(Row)
```

<a id="sym-403733"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::~SNiagaraRangeStatsView

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 237 · function

```
UE::NiagaraInsights::SNiagaraRangeStatsView::~SNiagaraRangeStatsView()
```

AST · строки 237–247

```
239 Вызывает UnbindCurrentSession()
241 Если (FModuleManager::Get().IsModuleLoaded("NiagaraInsights"))
243   Объявляет — FNiagaraInsightsModule& Module = FNiagaraInsightsModule::Get();
244   Вызывает Module.GetTimingViewExtender().OnSessionBegun.RemoveAll(this)
245   Вызывает Module.GetTimingViewExtender().OnSessionEnded.RemoveAll(this)
```

<a id="sym-403734"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::TryBindToActiveSession

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 251 · function

```
void UE::NiagaraInsights::SNiagaraRangeStatsView::TryBindToActiveSession()
```

AST · строки 251–269

```
253 Если (!FModuleManager::Get().IsModuleLoaded("NiagaraInsights"))
255   Завершает вызов без значения
258 Объявляет — FNiagaraTimingViewSession* Session = FNiagaraInsightsModule::Get().GetTimingViewExtender().FindFirstActiveSession();
261 Если (Session && Session != BoundSession)
263   Вызывает UnbindCurrentSession()
265   Записывает в BoundSession значение Session
266   Записывает в RangeChangedHandle значение Session->OnRangeChanged.AddSP( this, &SNiagaraRangeStatsView::OnTimingRangeChanged)
```

<a id="sym-403735"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::OnNiagaraTimingSessionEnded

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 271 · function

```
void UE::NiagaraInsights::SNiagaraRangeStatsView::OnNiagaraTimingSessionEnded(FNiagaraTimingViewSession & Session)
```

AST · строки 271–277

```
273 Если (&Session == BoundSession)
275   Вызывает UnbindCurrentSession()
```

<a id="sym-403736"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::OnNiagaraTimingSessionBegun

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 279 · function

```
void UE::NiagaraInsights::SNiagaraRangeStatsView::OnNiagaraTimingSessionBegun(FNiagaraTimingViewSession & Session)
```

AST · строки 279–290

```
281 Если (&Session == BoundSession)
283   Завершает вызов без значения
285 Вызывает UnbindCurrentSession()
287 Записывает в BoundSession значение &Session
288 Записывает в RangeChangedHandle значение Session.OnRangeChanged.AddSP( this, &SNiagaraRangeStatsView::OnTimingRangeChanged)
```

<a id="sym-403737"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::UnbindCurrentSession

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 292 · function

```
void UE::NiagaraInsights::SNiagaraRangeStatsView::UnbindCurrentSession()
```

AST · строки 292–300

```
294 Если (BoundSession)
296   Вызывает BoundSession->OnRangeChanged.Remove(RangeChangedHandle)
297   Записывает в BoundSession значение nullptr
299 Вызывает RangeChangedHandle.Reset()
```

<a id="sym-403738"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::OnTimingRangeChanged

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 302 · function

```
void UE::NiagaraInsights::SNiagaraRangeStatsView::OnTimingRangeChanged(double StartTime,double EndTime)
```

Передаёт управление RebuildStats с аргументами StartTime, EndTime. Сам вызов записан как отдельная инструкция.

AST · строки 302–305

```
304 Вызывает RebuildStats(StartTime, EndTime)
```

<a id="sym-403739"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 309 · function

```
void UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats(double StartTime,double EndTime)
```

AST · строки 309–448

```
311 Записывает в CurrentStartTime значение StartTime
312 Записывает в CurrentEndTime значение EndTime
314 Объявляет — const double DurationS = EndTime - StartTime;
317 Если (RangeTextWidget.IsValid())
319   Вызывает RangeTextWidget->SetText(FText::FromString( FString::Printf(TEXT("Range: %.4f s  →  %.4f s   (%.4f s)"), StartTime, EndTime, DurationS)))
325 Если (!FModuleManager::Get().IsModuleLoaded("TraceInsights"))
327   Завершает вызов без значения
329 Объявляет — IUnrealInsightsModule& InsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
331 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> AnalysisSession = InsightsModule.GetAnalysisSession();
333 Если (!AnalysisSession.IsValid())
335   Завершает вызов без значения
338 Объявляет — TraceServices::FAnalysisSessionReadScope ReadScope(*AnalysisSession);
340 Объявляет — const FNiagaraProvider* Provider = AnalysisSession->ReadProvider<FNiagaraProvider>(FNiagaraProvider::GetProviderName());
342 Если (!Provider)
344   Завершает вызов без значения
348 Объявляет — TMap<FString, FAggregated> AggMap;
350 Объявляет — int32 GTFrameCount = 0;
351 Вызывает Provider->EnumeratePerformance_GT( StartTime, EndTime, false, [&](const FSystemPerformanceFrame_GT& Frame) { ++GTFrameCount; for (const TPair<FString, FSystemPerformanceFrame_GT::FStats>& Pair : Frame.SystemData) { const FSystemPerformanceFrame_GT::FStats& Sys = Pair.Value; FAggregated& A = AggMap.FindOrAdd(Pair.Key); A.SystemName = Pair.Key; A.GTSamples++; A.GTTotalInstances += (double)Sys.NumInstances; A.GTTotalMs += (Sys.TickGameThreadSeconds + Sys.TickConcurrentSeconds + Sys.FinalizeSeconds + Sys.EndOfFrameSeconds + Sys.ActivationSeconds + Sys.WaitSeconds) * 1000.0; } })
376 Вызывает Provider->EnumeratePerformance_RT( StartTime, EndTime, false, [&](const FSystemPerformanceFrame_RT& Frame) { for (const TPair<FString, FSystemPerformanceFrame_RT::FStats>& Pair : Frame.SystemData) { const FSystemPerformanceFrame_RT::FStats& Sys = Pair.Value; FAggregated& A = AggMap.FindOrAdd(Pair.Key); A.SystemName = Pair.Key; A.RTSamples++; A.RTTotalInstances += (double)Sys.NumInstances; A.RTTotalMs += (Sys.RenderUpdateSeconds + Sys.GetDynamicMeshElementsSeconds) * 1000.0; A.GpuTotalMs += (double)Sys.GpuTotalMicroseconds / 1000.0; A.GpuTotalInst += (double)Sys.GpuNumInstances; } })
397 Если (FrameCountWidget.IsValid())
399   Вызывает FrameCountWidget->SetText(FText::FromString( FString::Printf(TEXT("%d GT frames  |  %d systems"), GTFrameCount, AggMap.Num())))
405 Объявляет — TArray<FAggregated> AggArray;
406 Вызывает AggArray.Reserve(AggMap.Num())
407 Перебор — for (auto& KV : AggMap)
409   Вызывает AggArray.Add(MoveTemp(KV.Value))
413 Записывает в Rows_InstanceCount значение BuildTop5(AggArray, [](const FAggregated& A) { return (float)A.AvgGTInstances(); }, TEXT("inst"), [](const FAggregated& A) { return (float)A.GTTotalMs; }, TEXT("ms"))
417 Записывает в Rows_GTCostTotal значение BuildTop5(AggArray, [](const FAggregated& A) { return (float)A.GTTotalMs; }, TEXT("ms"), [](const FAggregated& A) { return (float)A.AvgGTInstances(); }, TEXT("inst"))
421 Записывает в Rows_GTCostPerInst значение BuildTop5(AggArray, [](const FAggregated& A) { return (float)A.GTCostPerInst(); }, TEXT("ms/inst"), [](const FAggregated& A) { return (float)A.GTTotalMs; }, TEXT("ms"))
425 Записывает в Rows_RTCostTotal значение BuildTop5(AggArray, [](const FAggregated& A) { return (float)A.RTTotalMs; }, TEXT("ms"), [](const FAggregated& A) { return (float)A.RTTotalInstances / FMath::Max(1.0, (double)A.RTSamples); }, TEXT("inst"))
429 Записывает в Rows_RTCostPerInst значение BuildTop5(AggArray, [](const FAggregated& A) { return (float)A.RTCostPerInst(); }, TEXT("ms/inst"), [](const FAggregated& A) { return (float)A.RTTotalMs; }, TEXT("ms"))
433 Записывает в Rows_GpuCostTotal значение BuildTop5(AggArray, [](const FAggregated& A) { return (float)A.GpuTotalMs; }, TEXT("ms"), [](const FAggregated& A) { return (float)A.GpuCostPerInst(); }, TEXT("ms/inst"))
438 Объявляет — auto Refresh = [](TSharedPtr<SListView<FNiagaraStatsRowPtr>>& LV) { if (LV.IsValid()) { LV->RequestListRefresh(); } };
442 Вызывает Refresh(ListView_InstanceCount)
443 Вызывает Refresh(ListView_GTCostTotal)
444 Вызывает Refresh(ListView_GTCostPerInst)
445 Вызывает Refresh(ListView_RTCostTotal)
446 Вызывает Refresh(ListView_RTCostPerInst)
447 Вызывает Refresh(ListView_GpuCostTotal)
```

<a id="sym-403740"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats::__anonb836faf70202

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 356 · function

```
UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats::__anonb836faf70202(const FSystemPerformanceFrame_GT& Frame)
```

Лямбда AST · строки 356–374

```
355 Захват лямбды — [&]
357 Операция — ++GTFrameCount
358 Перебор — for (const TPair<FString, FSystemPerformanceFrame_GT::FStats>& Pair : Frame.SystemData)
360   Объявляет — const FSystemPerformanceFrame_GT::FStats& Sys = Pair.Value;
361   Объявляет — FAggregated& A = AggMap.FindOrAdd(Pair.Key);
362   Записывает в A.SystemName значение Pair.Key
364   Операция — A.GTSamples++
365   Обновляет A.GTTotalInstances операцией += с (double)Sys.NumInstances
366   Обновляет A.GTTotalMs операцией += с (Sys.TickGameThreadSeconds + Sys.TickConcurrentSeconds + Sys.FinalizeSeconds + Sys.EndOfFrameSeconds + Sys.ActivationSeconds + Sys.WaitSeconds) * 1000.0
```

<a id="sym-403741"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats::__anonb836faf70302

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 381 · function

```
UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats::__anonb836faf70302(const FSystemPerformanceFrame_RT& Frame)
```

Лямбда AST · строки 381–395

```
380 Захват лямбды — [&]
382 Перебор — for (const TPair<FString, FSystemPerformanceFrame_RT::FStats>& Pair : Frame.SystemData)
384   Объявляет — const FSystemPerformanceFrame_RT::FStats& Sys = Pair.Value;
385   Объявляет — FAggregated& A = AggMap.FindOrAdd(Pair.Key);
386   Записывает в A.SystemName значение Pair.Key
388   Операция — A.RTSamples++
389   Обновляет A.RTTotalInstances операцией += с (double)Sys.NumInstances
390   Обновляет A.RTTotalMs операцией += с (Sys.RenderUpdateSeconds + Sys.GetDynamicMeshElementsSeconds) * 1000.0
392   Обновляет A.GpuTotalMs операцией += с (double)Sys.GpuTotalMicroseconds / 1000.0
393   Обновляет A.GpuTotalInst операцией += с (double)Sys.GpuNumInstances
```

<a id="sym-403742"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats::__anonb836faf70402

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 414 · function

```
UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats::__anonb836faf70402(const FAggregated& A)
```

Лямбда AST · строки 414–414

```
414 Захват лямбды — []
414 Возвращает (float)A.AvgGTInstances()
```

<a id="sym-403743"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats::__anonb836faf70502

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 415 · function

```
UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats::__anonb836faf70502(const FAggregated& A)
```

Лямбда AST · строки 415–415

```
415 Захват лямбды — []
415 Возвращает (float)A.GTTotalMs
```

<a id="sym-403744"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats::__anonb836faf70602

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 418 · function

```
UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats::__anonb836faf70602(const FAggregated& A)
```

Лямбда AST · строки 418–418

```
418 Захват лямбды — []
418 Возвращает (float)A.GTTotalMs
```

<a id="sym-403745"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats::__anonb836faf70702

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 419 · function

```
UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats::__anonb836faf70702(const FAggregated& A)
```

Лямбда AST · строки 419–419

```
419 Захват лямбды — []
419 Возвращает (float)A.AvgGTInstances()
```

<a id="sym-403746"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats::__anonb836faf70802

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 422 · function

```
UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats::__anonb836faf70802(const FAggregated& A)
```

Лямбда AST · строки 422–422

```
422 Захват лямбды — []
422 Возвращает (float)A.GTCostPerInst()
```

<a id="sym-403747"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats::__anonb836faf70902

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 423 · function

```
UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats::__anonb836faf70902(const FAggregated& A)
```

Лямбда AST · строки 423–423

```
423 Захват лямбды — []
423 Возвращает (float)A.GTTotalMs
```

<a id="sym-403748"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats::__anonb836faf70a02

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 426 · function

```
UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats::__anonb836faf70a02(const FAggregated& A)
```

Лямбда AST · строки 426–426

```
426 Захват лямбды — []
426 Возвращает (float)A.RTTotalMs
```

<a id="sym-403749"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats::__anonb836faf70b02

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 427 · function

```
UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats::__anonb836faf70b02(const FAggregated& A)
```

Лямбда AST · строки 427–427

```
427 Захват лямбды — []
427 Возвращает (float)A.RTTotalInstances / FMath::Max(1.0, (double)A.RTSamples)
```

<a id="sym-403750"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats::__anonb836faf70c02

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 430 · function

```
UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats::__anonb836faf70c02(const FAggregated& A)
```

Лямбда AST · строки 430–430

```
430 Захват лямбды — []
430 Возвращает (float)A.RTCostPerInst()
```

<a id="sym-403751"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats::__anonb836faf70d02

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 431 · function

```
UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats::__anonb836faf70d02(const FAggregated& A)
```

Лямбда AST · строки 431–431

```
431 Захват лямбды — []
431 Возвращает (float)A.RTTotalMs
```

<a id="sym-403752"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats::__anonb836faf70e02

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 434 · function

```
UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats::__anonb836faf70e02(const FAggregated& A)
```

Лямбда AST · строки 434–434

```
434 Захват лямбды — []
434 Возвращает (float)A.GpuTotalMs
```

<a id="sym-403753"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats::__anonb836faf70f02

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 435 · function

```
UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats::__anonb836faf70f02(const FAggregated& A)
```

Лямбда AST · строки 435–435

```
435 Захват лямбды — []
435 Возвращает (float)A.GpuCostPerInst()
```

<a id="sym-403754"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats::__anonb836faf71002

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 439 · function

```
UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats::__anonb836faf71002(TSharedPtr<SListView<FNiagaraStatsRowPtr>>& LV)
```

Лямбда AST · строки 439–441

```
438 Захват лямбды — []
440 Если (LV.IsValid())
440   Вызывает LV->RequestListRefresh()
```

<a id="sym-403755"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::BuildTop5

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 452 · function

```
TArray<FNiagaraStatsRowPtr> UE::NiagaraInsights::SNiagaraRangeStatsView::BuildTop5(const TArray<FAggregated> & Data,TFunctionRef<float (const FAggregated &)> PrimaryGetter,const FString & PrimaryUnit,TFunctionRef<float (const FAggregated &)> SecondaryGetter,const FString & SecondaryUnit)
```

AST · строки 452–495

```
460 Объявляет — TArray<const FAggregated*> Sorted;
461 Вызывает Sorted.Reserve(Data.Num())
462 Перебор — for (const FAggregated& A : Data)
464   Вызывает Sorted.Add(&A)
466 Вызывает Sorted.Sort([&PrimaryGetter](const FAggregated& A, const FAggregated& B) { return PrimaryGetter(A) > PrimaryGetter(B); })
471 Объявляет — TArray<FNiagaraStatsRowPtr> Rows;
472 Объявляет — const int32 Count = FMath::Min(Sorted.Num(), 5);
473 Цикл — for (int32 i = 0; i < Count; ++i)
475   Объявляет — auto Row = MakeShared<FNiagaraStatsRow>();
476   Записывает в Row->Rank значение i + 1
477   Записывает в Row->SystemName значение Sorted[i]->SystemName
478   Записывает в Row->PrimaryValue значение PrimaryGetter(*Sorted[i])
479   Записывает в Row->PrimaryUnit значение PrimaryUnit
480   Записывает в Row->SecondaryValue значение SecondaryGetter(*Sorted[i])
481   Записывает в Row->SecondaryUnit значение SecondaryUnit
482   Вызывает Rows.Add(MoveTemp(Row))
486 Цикл с условием — while (Rows.Num() < 5)
488   Объявляет — auto Row = MakeShared<FNiagaraStatsRow>();
489   Записывает в Row->Rank значение Rows.Num() + 1
490   Записывает в Row->SystemName значение TEXT("—")
491   Вызывает Rows.Add(MoveTemp(Row))
494 Возвращает Rows
```

<a id="sym-403756"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::BuildTop5::__anonb836faf71102

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 467 · function

```
UE::NiagaraInsights::SNiagaraRangeStatsView::BuildTop5::__anonb836faf71102(const FAggregated& A, const FAggregated& B)
```

Лямбда AST · строки 467–469

```
466 Захват лямбды — [&PrimaryGetter]
468 Возвращает PrimaryGetter(A) > PrimaryGetter(B)
```

<a id="sym-403757"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::MakeRangeHeaderBar

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 499 · function

```
TSharedRef<SWidget> UE::NiagaraInsights::SNiagaraRangeStatsView::MakeRangeHeaderBar()
```

AST · строки 499–518

```
501 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 16.f, 0.f) [ SAssignNew(RangeTextWidget, STextBlock) .Text(RangeText) ] + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(FrameCountWidget, STextBlock) .Text(FrameCountText) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ]
```

<a id="sym-403758"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::MakeStatsSection

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 520 · function

```
TSharedRef<SWidget> UE::NiagaraInsights::SNiagaraRangeStatsView::MakeStatsSection(const FText & SectionTitle,const FLinearColor & HeaderColor,const FText & PrimaryColumnLabel,const FText & SecondaryColumnLabel,TArray<FNiagaraStatsRowPtr> & Rows)
```

AST · строки 520–587

```
528 Объявляет — TSharedPtr<SListView<FNiagaraStatsRowPtr>> LocalListView;
530 Объявляет — TSharedRef<SHeaderRow> Header = SNew(SHeaderRow) + SHeaderRow::Column(ColId_Rank) .DefaultLabel(LOCTEXT("Col_Rank", "#")) .FixedWidth(28.f) + SHeaderRow::Column(ColId_System) .DefaultLabel(LOCTEXT("Col_System", "System")) .FillWidth(1.f) + SHeaderRow::Column(ColId_Primary) .DefaultLabel(PrimaryColumnLabel) .FixedWidth(130.f) + SHeaderRow::Column(ColId_Secondary) .DefaultLabel(SecondaryColumnLabel) .FixedWidth(130.f);
545 Объявляет — TSharedRef<SListView<FNiagaraStatsRowPtr>> ListView = SNew(SListView<FNiagaraStatsRowPtr>) .ListItemsSource(&Rows) .HeaderRow(Header) .OnGenerateRow_Lambda( [this, PrimaryColumnLabel, SecondaryColumnLabel] (FNiagaraStatsRowPtr Item, const TSharedRef<STableViewBase>& OwnerTable) { return SNew(SNiagaraStatsTableRow, OwnerTable) .Row(Item) .PrimaryColumnLabel(PrimaryColumnLabel) .SecondaryColumnLabel(SecondaryColumnLabel); });
559 Записывает в LocalListView значение ListView
563 Если (&Rows == &Rows_InstanceCount)
563   Записывает в ListView_InstanceCount значение LocalListView
564 Иначе
564   Если (&Rows == &Rows_GTCostTotal)
564     Записывает в ListView_GTCostTotal значение LocalListView
565   Иначе
565     Если (&Rows == &Rows_GTCostPerInst)
565       Записывает в ListView_GTCostPerInst значение LocalListView
566     Иначе
566       Если (&Rows == &Rows_RTCostTotal)
566         Записывает в ListView_RTCostTotal значение LocalListView
567       Иначе
567         Если (&Rows == &Rows_RTCostPerInst)
567           Записывает в ListView_RTCostPerInst значение LocalListView
568         Иначе
568           Если (&Rows == &Rows_GpuCostTotal)
568             Записывает в ListView_GpuCostTotal значение LocalListView
570 Возвращает SNew(SExpandableArea) .InitiallyCollapsed(false) .HeaderContent() [ SNew(SBorder) .BorderBackgroundColor(HeaderColor) .Padding(FMargin(8.f, 4.f)) [ SNew(STextBlock) .Text(SectionTitle) .ColorAndOpacity(FLinearColor::White) ] ] .BodyContent() [ ListView ]
```

<a id="sym-403759"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::MakeStatsSection::__anonb836faf71202

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.cpp, строка 552 · function

```
UE::NiagaraInsights::SNiagaraRangeStatsView::MakeStatsSection::__anonb836faf71202(FNiagaraStatsRowPtr Item, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 552–557

```
550 Захват лямбды — [this, PrimaryColumnLabel, SecondaryColumnLabel]
553 Возвращает SNew(SNiagaraStatsTableRow, OwnerTable) .Row(Item) .PrimaryColumnLabel(PrimaryColumnLabel) .SecondaryColumnLabel(SecondaryColumnLabel)
```

<a id="sym-403760"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::SLATE_BEGIN_ARGS

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.h, строка 42 · function

```
UE::NiagaraInsights::SNiagaraRangeStatsView::SLATE_BEGIN_ARGS(SNiagaraRangeStatsView)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-403761"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::SLATE_END_ARGS

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.h, строка 43 · prototype

```
UE::NiagaraInsights::SNiagaraRangeStatsView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-403762"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::~SNiagaraRangeStatsView

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.h, строка 46 · prototype

```
UE::NiagaraInsights::SNiagaraRangeStatsView::~SNiagaraRangeStatsView()
```

[Разбор связанной реализации](symbols-0404.md#sym-403733)

<a id="sym-403763"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::FAggregated::AvgGTInstances

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.h, строка 71 · function

```
double UE::NiagaraInsights::SNiagaraRangeStatsView::FAggregated::AvgGTInstances() const
```

AST · строки 71–71

```
71 Возвращает GTSamples > 0 ? GTTotalInstances / GTSamples : 0.0
```

<a id="sym-403764"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::FAggregated::GTCostPerInst

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.h, строка 72 · function

```
double UE::NiagaraInsights::SNiagaraRangeStatsView::FAggregated::GTCostPerInst() const
```

AST · строки 72–72

```
72 Возвращает GTTotalInstances > 0 ? GTTotalMs / GTTotalInstances : 0.0
```

<a id="sym-403765"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::FAggregated::RTCostPerInst

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.h, строка 73 · function

```
double UE::NiagaraInsights::SNiagaraRangeStatsView::FAggregated::RTCostPerInst() const
```

AST · строки 73–73

```
73 Возвращает RTTotalInstances > 0 ? RTTotalMs / RTTotalInstances : 0.0
```

<a id="sym-403766"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::FAggregated::GpuCostPerInst

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.h, строка 74 · function

```
double UE::NiagaraInsights::SNiagaraRangeStatsView::FAggregated::GpuCostPerInst() const
```

AST · строки 74–74

```
74 Возвращает GpuTotalInst > 0 ? GpuTotalMs / GpuTotalInst : 0.0
```

<a id="sym-403767"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.h, строка 77 · prototype

```
void UE::NiagaraInsights::SNiagaraRangeStatsView::RebuildStats(double StartTime,double EndTime)
```

[Разбор связанной реализации](symbols-0404.md#sym-403739)

<a id="sym-403768"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::BuildTop5

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.h, строка 79 · prototype

```
TArray<FNiagaraStatsRowPtr> UE::NiagaraInsights::SNiagaraRangeStatsView::BuildTop5(const TArray<FAggregated> & Data,TFunctionRef<float (const FAggregated &)> PrimaryGetter,const FString & PrimaryUnit,TFunctionRef<float (const FAggregated &)> SecondaryGetter,const FString & SecondaryUnit)
```

[Разбор связанной реализации](symbols-0404.md#sym-403755)

<a id="sym-403769"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::MakeRangeHeaderBar

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.h, строка 88 · prototype

```
TSharedRef<SWidget> UE::NiagaraInsights::SNiagaraRangeStatsView::MakeRangeHeaderBar()
```

[Разбор связанной реализации](symbols-0404.md#sym-403757)

<a id="sym-403770"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::MakeStatsSection

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.h, строка 91 · prototype

```
TSharedRef<SWidget> UE::NiagaraInsights::SNiagaraRangeStatsView::MakeStatsSection(const FText & SectionTitle,const FLinearColor & HeaderColor,const FText & PrimaryColumnLabel,const FText & SecondaryColumnLabel,TArray<FNiagaraStatsRowPtr> & Rows)
```

[Разбор связанной реализации](symbols-0404.md#sym-403758)

Комментарий исходника

```
Build one collapsible top-5 section.
```

<a id="sym-403771"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::OnGenerateRow

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.h, строка 98 · prototype

```
TSharedRef<ITableRow> UE::NiagaraInsights::SNiagaraRangeStatsView::OnGenerateRow(FNiagaraStatsRowPtr Item,const TSharedRef<STableViewBase> & OwnerTable,const FText & PrimaryColumnLabel,const FText & SecondaryColumnLabel)
```

Реализация для этой записи пока не установлена.

<a id="sym-403772"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::TryBindToActiveSession

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.h, строка 106 · prototype

```
void UE::NiagaraInsights::SNiagaraRangeStatsView::TryBindToActiveSession()
```

[Разбор связанной реализации](symbols-0404.md#sym-403734)

<a id="sym-403773"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::OnNiagaraTimingSessionBegun

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.h, строка 107 · prototype

```
void UE::NiagaraInsights::SNiagaraRangeStatsView::OnNiagaraTimingSessionBegun(FNiagaraTimingViewSession & Session)
```

[Разбор связанной реализации](symbols-0404.md#sym-403736)

<a id="sym-403774"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::OnNiagaraTimingSessionEnded

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.h, строка 108 · prototype

```
void UE::NiagaraInsights::SNiagaraRangeStatsView::OnNiagaraTimingSessionEnded(FNiagaraTimingViewSession & Session)
```

[Разбор связанной реализации](symbols-0404.md#sym-403735)

<a id="sym-403775"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::OnTimingRangeChanged

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.h, строка 109 · prototype

```
void UE::NiagaraInsights::SNiagaraRangeStatsView::OnTimingRangeChanged(double StartTime,double EndTime)
```

[Разбор связанной реализации](symbols-0404.md#sym-403738)

<a id="sym-403776"></a>

## UE::NiagaraInsights::SNiagaraRangeStatsView::UnbindCurrentSession

Plugins/FX/NiagaraInsights/Source/NiagaraInsights/Private/Widgets/SNiagaraRangeStatsView.h, строка 110 · prototype

```
void UE::NiagaraInsights::SNiagaraRangeStatsView::UnbindCurrentSession()
```

[Разбор связанной реализации](symbols-0404.md#sym-403737)

<a id="sym-403777"></a>

## NDIMRQLocal::FNDIProxy::PerInstanceDataPassedToRenderThreadSize

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.cpp, строка 29 · function

```
int32 NDIMRQLocal::FNDIProxy::PerInstanceDataPassedToRenderThreadSize() const
```

Возвращает результат sizeof с аргументами FNDIInstanceData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает sizeof(FNDIInstanceData)
```

<a id="sym-403778"></a>

## NDIMRQLocal::FNDIProxy::ProvidePerInstanceDataForRenderThread

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.cpp, строка 31 · function

```
void NDIMRQLocal::FNDIProxy::ProvidePerInstanceDataForRenderThread(void * InDataToRenderThread,void * InPerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

AST · строки 31–35

```
33 Объявляет — FNDIInstanceData* DataToRenderThread = new (InDataToRenderThread) FNDIInstanceData();
34 Записывает в *DataToRenderThread значение *static_cast<const FNDIInstanceData*>(InPerInstanceData)
```

<a id="sym-403779"></a>

## NDIMRQLocal::FNDIProxy::ConsumePerInstanceDataFromGameThread

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.cpp, строка 37 · function

```
void NDIMRQLocal::FNDIProxy::ConsumePerInstanceDataFromGameThread(void * InDataFromGameThread,const FNiagaraSystemInstanceID & InstanceID)
```

AST · строки 37–43

```
39 Объявляет — const FNDIInstanceData* DataFromGameThread = static_cast<const FNDIInstanceData*>(InDataFromGameThread);
40 Объявляет — FNDIInstanceData& InstanceData_RT = SystemInstancesToInstanceData_RT.FindOrAdd(InstanceID);
41 Записывает в InstanceData_RT значение *DataFromGameThread
42 Вызывает DataFromGameThread->~FNDIInstanceData()
```

<a id="sym-403780"></a>

## NDIMRQLocal::VMGetMRQInfo

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.cpp, строка 48 · function

```
void NDIMRQLocal::VMGetMRQInfo(FVectorVMExternalFunctionContext & Context)
```

AST · строки 48–63

```
50 Объявляет — VectorVM::FUserPtrHandler<FNDIInstanceData> InstanceData(Context);
51 Объявляет — FNDIOutputParam<bool> OutActive(Context);
52 Объявляет — FNDIOutputParam<int32> OutTemporalSampleCount(Context);
53 Объявляет — FNDIOutputParam<int32> OutTemporalSampleIndex(Context);
54 Объявляет — FNDIOutputParam<float> OutSequenceFPS(Context);
56 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
58   Вызывает OutActive.SetAndAdvance(InstanceData->bActive)
59   Вызывает OutTemporalSampleCount.SetAndAdvance(InstanceData->TemporalSampleCount)
60   Вызывает OutTemporalSampleIndex.SetAndAdvance(InstanceData->TemporalSampleIndex)
61   Вызывает OutSequenceFPS.SetAndAdvance(InstanceData->SequenceFPS)
```

<a id="sym-403781"></a>

## UNiagaraDataInterfaceMRQ::UNiagaraDataInterfaceMRQ

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.cpp, строка 66 · function

```
UNiagaraDataInterfaceMRQ::UNiagaraDataInterfaceMRQ(FObjectInitializer const & ObjectInitializer)
```

AST · строки 66–71

```
67 Инициализирует — : Super(ObjectInitializer)
69 Объявляет — using namespace NDIMRQLocal;
70 Вызывает Proxy.Reset(new FNDIProxy())
```

<a id="sym-403782"></a>

## UNiagaraDataInterfaceMRQ::PostInitProperties

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.cpp, строка 73 · function

```
void UNiagaraDataInterfaceMRQ::PostInitProperties()
```

AST · строки 73–82

```
75 Вызывает Super::PostInitProperties()
77 Если (HasAnyFlags(RF_ClassDefaultObject))
79   Объявляет — ENiagaraTypeRegistryFlags Flags = ENiagaraTypeRegistryFlags::AllowAnyVariable | ENiagaraTypeRegistryFlags::AllowParameter;
80   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(GetClass()), Flags)
```

<a id="sym-403783"></a>

## UNiagaraDataInterfaceMRQ::GetFunctionsInternal

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.cpp, строка 85 · function

```
void UNiagaraDataInterfaceMRQ::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

AST · строки 85–98

```
87 Объявляет — using namespace NDIMRQLocal;
89 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.AddDefaulted_GetRef();
90 Записывает в Sig.Name значение NAME_GetMRQInfo
91 Вызывает Sig.SetDescription(LOCTEXT("GetMRQInfoDesc", "Returns information from MRQ and if it's running or not."))
92 Записывает в Sig.bMemberFunction значение true
93 Вызывает Sig.AddInput(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("MRQInterface")))
94 Вызывает Sig.AddOutput(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("IsActive")), LOCTEXT("IsActiveDesc", "True if we are simulating the frame inside MRQ"))
95 Вызывает Sig.AddOutput(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("TemporalSampleCount")), LOCTEXT("TemporalSampleCountDesc", "Temporal sample count we are rendering with"))
96 Вызывает Sig.AddOutput(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("TemporalSampleIndex")), LOCTEXT("TemporalSampleIndexDesc", "Temporal sample we are simulating this frame for"))
97 Вызывает Sig.AddOutput(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("SequenceFPS")), LOCTEXT("SequenceFPSDesc", "The source sequence frames per second"))
```

<a id="sym-403784"></a>

## UNiagaraDataInterfaceMRQ::GetVMExternalFunction

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.cpp, строка 101 · function

```
void UNiagaraDataInterfaceMRQ::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

AST · строки 101–108

```
103 Объявляет — using namespace NDIMRQLocal;
104 Если (BindingInfo.Name == NAME_GetMRQInfo)
106   Записывает в OutFunc значение FVMExternalFunction::CreateStatic(VMGetMRQInfo)
```

<a id="sym-403785"></a>

## UNiagaraDataInterfaceMRQ::AppendCompileHash

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.cpp, строка 111 · function

```
bool UNiagaraDataInterfaceMRQ::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

AST · строки 111–118

```
113 Объявляет — using namespace NDIMRQLocal;
114 Объявляет — bool bSuccess = Super::AppendCompileHash(InVisitor);
115 Обновляет bSuccess операцией &= с InVisitor->UpdateShaderFile(TemplateShaderFile)
116 Обновляет bSuccess операцией &= с InVisitor->UpdateShaderParameters<FShaderParameters>()
117 Возвращает bSuccess
```

<a id="sym-403786"></a>

## UNiagaraDataInterfaceMRQ::GetFunctionHLSL

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.cpp, строка 120 · function

```
bool UNiagaraDataInterfaceMRQ::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

AST · строки 120–124

```
122 Объявляет — using namespace NDIMRQLocal;
123 Возвращает FunctionInfo.DefinitionName == NAME_GetMRQInfo
```

<a id="sym-403787"></a>

## UNiagaraDataInterfaceMRQ::GetParameterDefinitionHLSL

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.cpp, строка 126 · function

```
void UNiagaraDataInterfaceMRQ::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

AST · строки 126–134

```
128 Объявляет — using namespace NDIMRQLocal;
129 Объявляет — const TMap<FString, FStringFormatArg> TemplateArgs = { {TEXT("ParameterName"), ParamInfo.DataInterfaceHLSLSymbol}, };
133 Вызывает AppendTemplateHLSL(OutHLSL, TemplateShaderFile, TemplateArgs)
```

<a id="sym-403788"></a>

## UNiagaraDataInterfaceMRQ::BuildShaderParameters

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.cpp, строка 137 · function

```
void UNiagaraDataInterfaceMRQ::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 137–140

```
139 Вызывает ShaderParametersBuilder.AddNestedStruct<FShaderParameters>()
```

<a id="sym-403789"></a>

## UNiagaraDataInterfaceMRQ::SetShaderParameters

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.cpp, строка 142 · function

```
void UNiagaraDataInterfaceMRQ::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

AST · строки 142–153

```
144 Объявляет — using namespace NDIMRQLocal;
145 Объявляет — FNDIProxy& DIProxy = Context.GetProxy<FNDIProxy>();
146 Объявляет — FNDIInstanceData& InstanceData = DIProxy.SystemInstancesToInstanceData_RT.FindChecked(Context.GetSystemInstanceID());
148 Объявляет — FShaderParameters* ShaderParameters = Context.GetParameterNestedStruct<FShaderParameters>();
149 Записывает в ShaderParameters->Active значение InstanceData.bActive ? 1 : 0
150 Записывает в ShaderParameters->TemporalSampleCount значение InstanceData.TemporalSampleCount
151 Записывает в ShaderParameters->TemporalSampleIndex значение InstanceData.TemporalSampleIndex
152 Записывает в ShaderParameters->SequenceFPS значение InstanceData.SequenceFPS
```

<a id="sym-403790"></a>

## UNiagaraDataInterfaceMRQ::InitPerInstanceData

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.cpp, строка 155 · function

```
bool UNiagaraDataInterfaceMRQ::InitPerInstanceData(void * InPerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 155–160

```
157 Объявляет — using namespace NDIMRQLocal;
158 Объявляет — FNDIInstanceData* InstanceData = new (InPerInstanceData) FNDIInstanceData();
159 Возвращает true
```

<a id="sym-403791"></a>

## UNiagaraDataInterfaceMRQ::DestroyPerInstanceData

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.cpp, строка 162 · function

```
void UNiagaraDataInterfaceMRQ::DestroyPerInstanceData(void * InPerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 162–175

```
164 Объявляет — using namespace NDIMRQLocal;
165 Объявляет — FNDIInstanceData* InstanceData = reinterpret_cast<FNDIInstanceData*>(InPerInstanceData);
166 Вызывает InstanceData->~FNDIInstanceData()
168 Вызывает ENQUEUE_RENDER_COMMAND(RemoveProxy) ( [RT_Proxy=GetProxyAs<FNDIProxy>(), InstanceID=SystemInstance->GetId()](FRHICommandListImmediate& CmdList) { RT_Proxy->SystemInstancesToInstanceData_RT.Remove(InstanceID); } )
```

<a id="sym-403792"></a>

## UNiagaraDataInterfaceMRQ::DestroyPerInstanceData::__anonf2c1e1b00102

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.cpp, строка 171 · function

```
UNiagaraDataInterfaceMRQ::DestroyPerInstanceData::__anonf2c1e1b00102(FRHICommandListImmediate& CmdList)
```

Лямбда AST · строки 171–173

```
170 Захват лямбды — [RT_Proxy=GetProxyAs<FNDIProxy>(), InstanceID=SystemInstance->GetId()]
172 Вызывает RT_Proxy->SystemInstancesToInstanceData_RT.Remove(InstanceID)
```

<a id="sym-403793"></a>

## UNiagaraDataInterfaceMRQ::PerInstanceDataSize

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.cpp, строка 177 · function

```
int32 UNiagaraDataInterfaceMRQ::PerInstanceDataSize() const
```

AST · строки 177–181

```
179 Объявляет — using namespace NDIMRQLocal;
180 Возвращает sizeof(FNDIInstanceData)
```

<a id="sym-403794"></a>

## UNiagaraDataInterfaceMRQ::PerInstanceTick

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.cpp, строка 183 · function

```
bool UNiagaraDataInterfaceMRQ::PerInstanceTick(void * InPerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

AST · строки 183–200

```
185 Объявляет — using namespace NDIMRQLocal;
187 Объявляет — FNDIInstanceData* InstanceData = reinterpret_cast<FNDIInstanceData*>(InPerInstanceData);
189 Объявляет — FMoviePipelineLightweightTickInfo MRQTickInfo;
190 Если (FMovieRenderPipelineCoreModule* MRQModule = FModuleManager::Get().GetModulePtr<FMovieRenderPipelineCoreModule>("MovieRenderPipelineCore"))
192   Записывает в MRQTickInfo значение MRQModule->GetTickInfo()
194 Записывает в InstanceData->bActive значение MRQTickInfo.bIsActive
195 Записывает в InstanceData->TemporalSampleCount значение MRQTickInfo.TemporalSampleCount
196 Записывает в InstanceData->TemporalSampleIndex значение MRQTickInfo.TemporalSampleIndex
197 Записывает в InstanceData->SequenceFPS значение float(MRQTickInfo.SequenceFPS)
199 Возвращает false
```

<a id="sym-403795"></a>

## UNiagaraDataInterfaceMRQ::ProvidePerInstanceDataForRenderThread

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.cpp, строка 202 · function

```
void UNiagaraDataInterfaceMRQ::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

AST · строки 202–206

```
204 Объявляет — using namespace NDIMRQLocal;
205 Вызывает FNDIProxy::ProvidePerInstanceDataForRenderThread(DataForRenderThread, PerInstanceData, SystemInstance)
```

<a id="sym-403796"></a>

## UNiagaraDataInterfaceMRQ::UNiagaraDataInterfaceMRQ

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.h, строка 25 · prototype

```
UNiagaraDataInterfaceMRQ::UNiagaraDataInterfaceMRQ(FObjectInitializer const & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0404.md#sym-403781)

<a id="sym-403797"></a>

## UNiagaraDataInterfaceMRQ::PostInitProperties

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.h, строка 28 · prototype

```
void UNiagaraDataInterfaceMRQ::PostInitProperties()
```

[Разбор связанной реализации](symbols-0404.md#sym-403782)

Комментарий исходника

```
UObject Interface
```

<a id="sym-403798"></a>

## UNiagaraDataInterfaceMRQ::GetVMExternalFunction

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.h, строка 32 · prototype

```
void UNiagaraDataInterfaceMRQ::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0404.md#sym-403784)

Комментарий исходника

```
UNiagaraDataInterface Interface
```

<a id="sym-403799"></a>

## UNiagaraDataInterfaceMRQ::CanExecuteOnTarget

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.h, строка 33 · function

```
bool UNiagaraDataInterfaceMRQ::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-403800"></a>

## UNiagaraDataInterfaceMRQ::AppendCompileHash

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.h, строка 35 · prototype

```
bool UNiagaraDataInterfaceMRQ::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403785)

<a id="sym-403801"></a>

## UNiagaraDataInterfaceMRQ::GetFunctionHLSL

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.h, строка 36 · prototype

```
bool UNiagaraDataInterfaceMRQ::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0404.md#sym-403786)

<a id="sym-403802"></a>

## UNiagaraDataInterfaceMRQ::GetParameterDefinitionHLSL

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.h, строка 37 · prototype

```
void UNiagaraDataInterfaceMRQ::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0404.md#sym-403787)

<a id="sym-403803"></a>

## UNiagaraDataInterfaceMRQ::BuildShaderParameters

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.h, строка 39 · prototype

```
void UNiagaraDataInterfaceMRQ::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403788)

<a id="sym-403804"></a>

## UNiagaraDataInterfaceMRQ::SetShaderParameters

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.h, строка 40 · prototype

```
void UNiagaraDataInterfaceMRQ::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403789)

<a id="sym-403805"></a>

## UNiagaraDataInterfaceMRQ::InitPerInstanceData

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.h, строка 42 · prototype

```
bool UNiagaraDataInterfaceMRQ::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0404.md#sym-403790)

<a id="sym-403806"></a>

## UNiagaraDataInterfaceMRQ::DestroyPerInstanceData

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.h, строка 43 · prototype

```
void UNiagaraDataInterfaceMRQ::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0404.md#sym-403791)

<a id="sym-403807"></a>

## UNiagaraDataInterfaceMRQ::PerInstanceDataSize

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.h, строка 44 · prototype

```
int32 UNiagaraDataInterfaceMRQ::PerInstanceDataSize() const
```

[Разбор связанной реализации](symbols-0404.md#sym-403793)

<a id="sym-403808"></a>

## UNiagaraDataInterfaceMRQ::HasPreSimulateTick

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.h, строка 45 · function

```
bool UNiagaraDataInterfaceMRQ::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-403809"></a>

## UNiagaraDataInterfaceMRQ::PerInstanceTick

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.h, строка 46 · prototype

```
bool UNiagaraDataInterfaceMRQ::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0404.md#sym-403794)

<a id="sym-403810"></a>

## UNiagaraDataInterfaceMRQ::ProvidePerInstanceDataForRenderThread

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.h, строка 47 · prototype

```
void UNiagaraDataInterfaceMRQ::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

[Разбор связанной реализации](symbols-0404.md#sym-403795)

<a id="sym-403811"></a>

## UNiagaraDataInterfaceMRQ::GetFunctionsInternal

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraDataInterfaceMRQ.h, строка 52 · prototype

```
void UNiagaraDataInterfaceMRQ::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403783)

<a id="sym-403812"></a>

## FNiagaraMRQModule::StartupModule

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraMRQModule.cpp, строка 11 · function

```
void FNiagaraMRQModule::StartupModule()
```

AST · строки 11–16

```
14 Объявляет — FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("NiagaraMRQ"))->GetBaseDir(), TEXT("Shaders"));
15 Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/NiagaraMRQ"), PluginShaderDir)
```

<a id="sym-403813"></a>

## FNiagaraMRQModule::ShutdownModule

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraMRQModule.cpp, строка 18 · function

```
void FNiagaraMRQModule::ShutdownModule()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-403814"></a>

## FNiagaraMRQModule::StartupModule

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraMRQModule.h, строка 13 · prototype

```
void FNiagaraMRQModule::StartupModule()
```

[Разбор связанной реализации](symbols-0404.md#sym-403812)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-403815"></a>

## FNiagaraMRQModule::ShutdownModule

Plugins/FX/NiagaraMRQ/Source/NiagaraMRQ/Private/NiagaraMRQModule.h, строка 14 · prototype

```
void FNiagaraMRQModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0404.md#sym-403813)

<a id="sym-403816"></a>

## GetPayloadDataFlags

Plugins/FX/NiagaraNanite/Shaders/NiagaraNaniteGPUScene.usf, строка 70 · function

```
uint GetPayloadDataFlags()
```

AST · строки 70–76

```
72 Объявляет — uint Flags = 0;
73 Обновляет Flags операцией |= с NumCustomFloats > 0 ? INSTANCE_SCENE_DATA_FLAG_HAS_CUSTOM_DATA : 0
74 Обновляет Flags операцией |= с INSTANCE_SCENE_DATA_FLAG_HAS_DYNAMIC_DATA
75 Возвращает Flags
```

<a id="sym-403817"></a>

## CullInstance

Plugins/FX/NiagaraNanite/Shaders/NiagaraNaniteGPUScene.usf, строка 78 · function

```
void CullInstance(uint InstanceId)
```

Передаёт управление WriteInstancePrimitiveIdAndFlags с аргументами InstanceId, PrimitiveId, INSTANCE_SCENE_DATA_FLAG_HIDDEN. Сам вызов записан как отдельная инструкция.

AST · строки 78–82

```
81 Вызывает WriteInstancePrimitiveIdAndFlags(InstanceId, PrimitiveId, INSTANCE_SCENE_DATA_FLAG_HIDDEN)
```

<a id="sym-403818"></a>

## CullInstance

Plugins/FX/NiagaraNanite/Shaders/NiagaraNaniteGPUScene.usf, строка 109 · prototype

```
CullInstance(InstanceId)
```

Вхождение вызова · строки 109–109

```
109 В теле другой функции вызывается CullInstance(InstanceId). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-403819"></a>

## CullInstance

Plugins/FX/NiagaraNanite/Shaders/NiagaraNaniteGPUScene.usf, строка 116 · prototype

```
CullInstance(InstanceId)
```

Вхождение вызова · строки 116–116

```
116 В теле другой функции вызывается CullInstance(InstanceId). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-403820"></a>

## CullInstance

Plugins/FX/NiagaraNanite/Shaders/NiagaraNaniteGPUScene.usf, строка 122 · prototype

```
CullInstance(InstanceId)
```

Вхождение вызова · строки 122–122

```
122 В теле другой функции вызывается CullInstance(InstanceId). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-403821"></a>

## WriteInstanceDynamicDataWS

Plugins/FX/NiagaraNanite/Shaders/NiagaraNaniteGPUScene.usf, строка 161 · prototype

```
WriteInstanceDynamicDataWS(PayloadOffsets,PrimitiveId,DFFromTileOffset (MakeLWCMatrix (SimulationLWCTile,PrevLocalToWorld)))
```

Вхождение вызова · строки 161–161

```
161 В теле другой функции вызывается WriteInstanceDynamicDataWS(PayloadOffsets, PrimitiveId, DFFromTileOffset(MakeLWCMatrix(SimulationLWCTile, PrevLocalToWorld))). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-403822"></a>

## WriteInstanceCustomData

Plugins/FX/NiagaraNanite/Shaders/NiagaraNaniteGPUScene.usf, строка 170 · prototype

```
WriteInstanceCustomData(PayloadOffsets,i,CustomFloatData)
```

Вхождение вызова · строки 170–170

```
170 В теле другой функции вызывается WriteInstanceCustomData(PayloadOffsets, i, CustomFloatData). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-403823"></a>

## FNiagaraParameterComponentBinding::~FNiagaraParameterComponentBinding

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/NiagaraParameterComponentBinding.h, строка 32 · prototype

```
FNiagaraParameterComponentBinding::~FNiagaraParameterComponentBinding()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-403824"></a>

## FNiagaraParameterComponentBinding::GetTypeDef

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/NiagaraParameterComponentBinding.h, строка 33 · function

```
FNiagaraTypeDefinition FNiagaraParameterComponentBinding::GetTypeDef() const
```

AST · строки 33–33

```
33 Вызывает checkNoEntry()
33 Возвращает FNiagaraTypeDefinition()
```

<a id="sym-403825"></a>

## FNiagaraParameterComponentBinding::OnRenameEmitter

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/NiagaraParameterComponentBinding.h, строка 34 · prototype

```
void FNiagaraParameterComponentBinding::OnRenameEmitter(FStringView EmitterName)
```

[Разбор связанной реализации](symbols-0404.md#sym-403869)

<a id="sym-403826"></a>

## FNiagaraParameterComponentBinding::OnRenameVariable

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/NiagaraParameterComponentBinding.h, строка 35 · prototype

```
void FNiagaraParameterComponentBinding::OnRenameVariable(const FNiagaraVariableBase & OldVariable,const FNiagaraVariableBase & NewVariable,FStringView EmitterName)
```

[Разбор связанной реализации](symbols-0404.md#sym-403870)

<a id="sym-403827"></a>

## FNiagaraParameterComponentBinding::OnRemoveVariable

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/NiagaraParameterComponentBinding.h, строка 36 · prototype

```
void FNiagaraParameterComponentBinding::OnRemoveVariable(const FNiagaraVariableBase & OldVariable,FStringView EmitterName)
```

[Разбор связанной реализации](symbols-0404.md#sym-403871)

<a id="sym-403828"></a>

## FNiagaraFloatParameterComponentBinding::~FNiagaraFloatParameterComponentBinding

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/NiagaraParameterComponentBinding.h, строка 46 · prototype

```
FNiagaraFloatParameterComponentBinding::~FNiagaraFloatParameterComponentBinding()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-403829"></a>

## FNiagaraFloatParameterComponentBinding::GetTypeDef

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/NiagaraParameterComponentBinding.h, строка 47 · function

```
FNiagaraTypeDefinition FNiagaraFloatParameterComponentBinding::GetTypeDef() const
```

Возвращает результат FNiagaraTypeDefinition::GetFloatDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает FNiagaraTypeDefinition::GetFloatDef()
```

<a id="sym-403830"></a>

## FNiagaraNaniteMeshRendererMeshProperties::FNiagaraNaniteMeshRendererMeshProperties

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 39 · prototype

```
UE_API FNiagaraNaniteMeshRendererMeshProperties::FNiagaraNaniteMeshRendererMeshProperties()
```

[Разбор связанной реализации](symbols-0404.md#sym-403874)

<a id="sym-403831"></a>

## FNiagaraNaniteMeshRendererMeshProperties::GetResolvedMesh

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 61 · prototype

```
UStaticMesh * FNiagaraNaniteMeshRendererMeshProperties::GetResolvedMesh(const FNiagaraEmitterInstance * InEmitter) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403875)

<a id="sym-403832"></a>

## FNiagaraNaniteMaterialOverride::GENERATED_USTRUCT_BODY

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 79 · prototype

```
FNiagaraNaniteMaterialOverride::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-403833"></a>

## FNiagaraNaniteMaterialOverride::operator ==

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 91 · function

```
bool FNiagaraNaniteMaterialOverride::operator ==(const FNiagaraNaniteMaterialOverride & Other) const
```

AST · строки 91–94

```
93 Возвращает UserParamBinding == Other.UserParamBinding && ExplicitMat == Other.ExplicitMat
```

<a id="sym-403834"></a>

## UNiagaraNaniteRendererProperties::UNiagaraNaniteRendererProperties

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 103 · prototype

```
UNiagaraNaniteRendererProperties::UNiagaraNaniteRendererProperties()
```

[Разбор связанной реализации](symbols-0404.md#sym-403876)

<a id="sym-403835"></a>

## UNiagaraNaniteRendererProperties::PostLoad

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 106 · prototype

```
void UNiagaraNaniteRendererProperties::PostLoad()
```

[Разбор связанной реализации](symbols-0404.md#sym-403877)

Комментарий исходника

```
UObject Interface
```

<a id="sym-403836"></a>

## UNiagaraNaniteRendererProperties::PostInitProperties

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 107 · prototype

```
void UNiagaraNaniteRendererProperties::PostInitProperties()
```

[Разбор связанной реализации](symbols-0404.md#sym-403878)

<a id="sym-403837"></a>

## UNiagaraNaniteRendererProperties::Serialize

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 108 · prototype

```
void UNiagaraNaniteRendererProperties::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0404.md#sym-403879)

<a id="sym-403838"></a>

## UNiagaraNaniteRendererProperties::PostEditChangeProperty

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 110 · prototype

```
void UNiagaraNaniteRendererProperties::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0404.md#sym-403880)

<a id="sym-403839"></a>

## UNiagaraNaniteRendererProperties::InitCDOPropertiesAfterModuleStartup

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 114 · prototype

```
void UNiagaraNaniteRendererProperties::InitCDOPropertiesAfterModuleStartup()
```

[Разбор связанной реализации](symbols-0404.md#sym-403881)

<a id="sym-403840"></a>

## UNiagaraNaniteRendererProperties::CreateEmitterRenderer

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 117 · prototype

```
FNiagaraRenderer * UNiagaraNaniteRendererProperties::CreateEmitterRenderer(ERHIFeatureLevel::Type FeatureLevel,const FNiagaraEmitterInstance * Emitter,const FNiagaraSystemInstanceController & InController)
```

[Разбор связанной реализации](symbols-0404.md#sym-403882)

Комментарий исходника

```
~ UNiagaraRendererProperties interface
```

<a id="sym-403841"></a>

## UNiagaraNaniteRendererProperties::CreateBoundsCalculator

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 118 · prototype

```
class:FNiagaraBoundsCalculator * UNiagaraNaniteRendererProperties::CreateBoundsCalculator()
```

[Разбор связанной реализации](symbols-0404.md#sym-403883)

<a id="sym-403842"></a>

## UNiagaraNaniteRendererProperties::GetUsedMaterials

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 119 · prototype

```
void UNiagaraNaniteRendererProperties::GetUsedMaterials(const FNiagaraEmitterInstance * InEmitter,TArray<UMaterialInterface * > & OutMaterials) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403884)

<a id="sym-403843"></a>

## UNiagaraNaniteRendererProperties::GetUsedMeshes

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 120 · prototype

```
void UNiagaraNaniteRendererProperties::GetUsedMeshes(const FNiagaraEmitterInstance * InEmitter,TArray<UObject * > & OutMeshes) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403885)

<a id="sym-403844"></a>

## UNiagaraNaniteRendererProperties::IsSimTargetSupported

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 121 · function

```
bool UNiagaraNaniteRendererProperties::IsSimTargetSupported(ENiagaraSimTarget InSimTarget) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 121–121

```
121 Возвращает true
```

<a id="sym-403845"></a>

## UNiagaraNaniteRendererProperties::GetOptionalAttributes

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 123 · prototype

```
const TArray<FNiagaraVariable> & UNiagaraNaniteRendererProperties::GetOptionalAttributes()
```

[Разбор связанной реализации](symbols-0404.md#sym-403889)

<a id="sym-403846"></a>

## UNiagaraNaniteRendererProperties::GetAdditionalVariables

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 124 · prototype

```
void UNiagaraNaniteRendererProperties::GetAdditionalVariables(TArray<FNiagaraVariableBase> & OutArray) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403890)

<a id="sym-403847"></a>

## UNiagaraNaniteRendererProperties::GetRendererWidgets

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 125 · prototype

```
void UNiagaraNaniteRendererProperties::GetRendererWidgets(const FNiagaraEmitterInstance * InEmitter,TArray<TSharedPtr<SWidget>> & OutWidgets,TSharedPtr<FAssetThumbnailPool> InThumbnailPool) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403891)

<a id="sym-403848"></a>

## UNiagaraNaniteRendererProperties::GetRendererTooltipWidgets

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 126 · prototype

```
void UNiagaraNaniteRendererProperties::GetRendererTooltipWidgets(const FNiagaraEmitterInstance * InEmitter,TArray<TSharedPtr<SWidget>> & OutWidgets,TSharedPtr<FAssetThumbnailPool> InThumbnailPool) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403892)

<a id="sym-403849"></a>

## UNiagaraNaniteRendererProperties::GetRendererFeedback

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 127 · prototype

```
void UNiagaraNaniteRendererProperties::GetRendererFeedback(const FVersionedNiagaraEmitter & InEmitter,TArray<FNiagaraRendererFeedback> & OutErrors,TArray<FNiagaraRendererFeedback> & OutWarnings,TArray<FNiagaraRendererFeedback> & OutInfo) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403893)

<a id="sym-403850"></a>

## UNiagaraNaniteRendererProperties::GetBoundAttributes

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 128 · prototype

```
TArray<FNiagaraVariable> UNiagaraNaniteRendererProperties::GetBoundAttributes() const
```

[Разбор связанной реализации](symbols-0404.md#sym-403894)

<a id="sym-403851"></a>

## UNiagaraNaniteRendererProperties::RenameVariable

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 129 · prototype

```
void UNiagaraNaniteRendererProperties::RenameVariable(const FNiagaraVariableBase & OldVariable,const FNiagaraVariableBase & NewVariable,const FVersionedNiagaraEmitterBase & InEmitter)
```

[Разбор связанной реализации](symbols-0404.md#sym-403895)

<a id="sym-403852"></a>

## UNiagaraNaniteRendererProperties::RemoveVariable

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 130 · prototype

```
void UNiagaraNaniteRendererProperties::RemoveVariable(const FNiagaraVariableBase & OldVariable,const FVersionedNiagaraEmitterBase & InEmitter)
```

[Разбор связанной реализации](symbols-0404.md#sym-403896)

<a id="sym-403853"></a>

## UNiagaraNaniteRendererProperties::RenameEmitter

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 131 · prototype

```
void UNiagaraNaniteRendererProperties::RenameEmitter(const FName & InOldName,const UNiagaraEmitter * InRenamedEmitter)
```

[Разбор связанной реализации](symbols-0404.md#sym-403897)

<a id="sym-403854"></a>

## UNiagaraNaniteRendererProperties::CacheFromCompiledData

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 133 · prototype

```
void UNiagaraNaniteRendererProperties::CacheFromCompiledData(const FNiagaraDataSetCompiledData * CompiledData)
```

[Разбор связанной реализации](symbols-0404.md#sym-403886)

<a id="sym-403855"></a>

## UNiagaraNaniteRendererProperties::UpdateSourceModeDerivates

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 134 · prototype

```
void UNiagaraNaniteRendererProperties::UpdateSourceModeDerivates(ENiagaraRendererSourceDataMode InSourceMode,bool bFromPropertyEdit=false)
```

[Разбор связанной реализации](symbols-0404.md#sym-403887)

<a id="sym-403856"></a>

## UNiagaraNaniteRendererProperties::GetCurrentSourceMode

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 135 · function

```
ENiagaraRendererSourceDataMode UNiagaraNaniteRendererProperties::GetCurrentSourceMode() const
```

AST · строки 135–135

```
135 Возвращает SourceMode
```

<a id="sym-403857"></a>

## UNiagaraNaniteRendererProperties::PopulateRequiredBindings

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 136 · prototype

```
bool UNiagaraNaniteRendererProperties::PopulateRequiredBindings(FNiagaraParameterStore & InParameterStore)
```

[Разбор связанной реализации](symbols-0404.md#sym-403888)

<a id="sym-403858"></a>

## UNiagaraNaniteRendererProperties::NeedsMIDsForMaterials

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 137 · function

```
bool UNiagaraNaniteRendererProperties::NeedsMIDsForMaterials() const
```

Возвращает результат MaterialParameters.HasAnyBindings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает MaterialParameters.HasAnyBindings()
```

<a id="sym-403859"></a>

## UNiagaraNaniteRendererProperties::NeedsSystemPostTick

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 138 · function

```
bool UNiagaraNaniteRendererProperties::NeedsSystemPostTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 138–138

```
138 Возвращает true
```

<a id="sym-403860"></a>

## UNiagaraNaniteRendererProperties::NeedsSystemCompletion

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 139 · function

```
bool UNiagaraNaniteRendererProperties::NeedsSystemCompletion() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 139–139

```
139 Возвращает true
```

<a id="sym-403861"></a>

## UNiagaraNaniteRendererProperties::GetMeshUsedMaterials

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 142 · prototype

```
void UNiagaraNaniteRendererProperties::GetMeshUsedMaterials(const FNiagaraNaniteMeshRendererMeshProperties & MeshProperties,const FNiagaraEmitterInstance * InEmitter,TArray<UMaterialInterface * > & OutMaterials) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403898)

<a id="sym-403862"></a>

## UNiagaraNaniteRendererProperties::UpdatePreviousBindings

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 144 · prototype

```
void UNiagaraNaniteRendererProperties::UpdatePreviousBindings(const FVersionedNiagaraEmitterBase & Emitter)
```

[Разбор связанной реализации](symbols-0404.md#sym-403899)

<a id="sym-403863"></a>

## UNiagaraNaniteRendererProperties::UpdateMICs

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 146 · prototype

```
void UNiagaraNaniteRendererProperties::UpdateMICs()
```

[Разбор связанной реализации](symbols-0404.md#sym-403900)

<a id="sym-403864"></a>

## UNiagaraNaniteRendererProperties::ApplyMaterialOverrides

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Internal/Renderer/NiagaraNaniteRendererProperties.h, строка 148 · prototype

```
void UNiagaraNaniteRendererProperties::ApplyMaterialOverrides(const FNiagaraEmitterInstance * EmitterInstance,TArray<UMaterialInterface * > & InOutMaterials) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403902)

<a id="sym-403865"></a>

## FNiagaraNaniteModule::StartupModule

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/NiagaraNaniteModule.cpp, строка 8 · function

```
void FNiagaraNaniteModule::StartupModule()
```

Передаёт управление UNiagaraNaniteRendererProperties::InitCDOPropertiesAfterModuleStartup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 8–11

```
10 Вызывает UNiagaraNaniteRendererProperties::InitCDOPropertiesAfterModuleStartup()
```

<a id="sym-403866"></a>

## FNiagaraNaniteModule::ShutdownModule

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/NiagaraNaniteModule.cpp, строка 13 · function

```
void FNiagaraNaniteModule::ShutdownModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-403867"></a>

## FNiagaraNaniteModule::StartupModule

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/NiagaraNaniteModule.h, строка 13 · prototype

```
void FNiagaraNaniteModule::StartupModule()
```

[Разбор связанной реализации](symbols-0404.md#sym-403865)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-403868"></a>

## FNiagaraNaniteModule::ShutdownModule

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/NiagaraNaniteModule.h, строка 14 · prototype

```
void FNiagaraNaniteModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0404.md#sym-403866)

<a id="sym-403869"></a>

## FNiagaraParameterComponentBinding::OnRenameEmitter

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/NiagaraParameterComponentBinding.cpp, строка 7 · function

```
void FNiagaraParameterComponentBinding::OnRenameEmitter(FStringView EmitterName)
```

AST · строки 7–14

```
9 Если (AliasedParameter.IsInNameSpace(FNiagaraConstants::EmitterNamespaceString))
11   Записывает в ResolvedParameter значение AliasedParameter
12   Вызывает ResolvedParameter.ReplaceRootNamespace(FNiagaraConstants::EmitterNamespaceString, EmitterName)
```

<a id="sym-403870"></a>

## FNiagaraParameterComponentBinding::OnRenameVariable

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/NiagaraParameterComponentBinding.cpp, строка 16 · function

```
void FNiagaraParameterComponentBinding::OnRenameVariable(const FNiagaraVariableBase & OldVariable,const FNiagaraVariableBase & NewVariable,FStringView EmitterName)
```

AST · строки 16–36

```
18 Если (AliasedParameter.GetName() == OldVariable.GetName() && AliasedParameter.GetType() == OldVariable.GetType())
20   Если (!AliasedParameter.IsInNameSpace(FNiagaraConstants::EmitterNamespaceString) || ResolvedParameter.IsInNameSpace(EmitterName))
22     Записывает в AliasedParameter значение NewVariable
23     Записывает в ResolvedParameter значение AliasedParameter
24     Вызывает ResolvedParameter.ReplaceRootNamespace(FNiagaraConstants::EmitterNamespaceString, EmitterName)
26     Объявляет — FNameBuilder OldDisplayName(DisplayParameter.GetName());
27     Если (ensure(OldDisplayName.Len() > 0))
29       Объявляет — FNameBuilder NewDisplayName(AliasedParameter.GetName());
30       Вызывает NewDisplayName.AppendChar('.')
31       Вызывает NewDisplayName.AppendChar(OldDisplayName.LastChar())
32       Вызывает DisplayParameter.SetName(FName(NewDisplayName))
```

<a id="sym-403871"></a>

## FNiagaraParameterComponentBinding::OnRemoveVariable

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/NiagaraParameterComponentBinding.cpp, строка 38 · function

```
void FNiagaraParameterComponentBinding::OnRemoveVariable(const FNiagaraVariableBase & OldVariable,FStringView EmitterName)
```

AST · строки 38–49

```
40 Если (AliasedParameter.GetName() == OldVariable.GetName() && AliasedParameter.GetType() == OldVariable.GetType())
42   Если (!AliasedParameter.IsInNameSpace(FNiagaraConstants::EmitterNamespaceString) || ResolvedParameter.IsInNameSpace(EmitterName) )
44     Записывает в AliasedParameter значение FNiagaraVariableBase()
45     Записывает в ResolvedParameter значение FNiagaraVariableBase()
46     Записывает в DisplayParameter значение FNiagaraVariableBase()
```

<a id="sym-403872"></a>

## NiagaraNaniteRendererPropertiesLocal::SetupBindings

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 32 · function

```
void NiagaraNaniteRendererPropertiesLocal::SetupBindings(UNiagaraNaniteRendererProperties * Props)
```

AST · строки 32–46

```
34 Если (Props->PositionBinding.IsValid())
36   Завершает вызов без значения
38 Записывает в Props->PositionBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_POSITION)
39 Записывает в Props->RotationBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_MESH_ORIENTATION)
40 Записывает в Props->ScaleBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_SCALE)
41 Записывает в Props->RendererVisibilityTagBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_VISIBILITY_TAG)
42 Записывает в Props->MeshIndexBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_MESH_INDEX)
44 Объявляет — FVersionedNiagaraEmitterBase OwnerEmitter = Props->GetOuterEmitterBase();
45 Вызывает Props->UpdatePreviousBindings(OwnerEmitter)
```

<a id="sym-403873"></a>

## FNiagaraNaniteMaterialOverride::FNiagaraNaniteMaterialOverride

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 51 · function

```
FNiagaraNaniteMaterialOverride::FNiagaraNaniteMaterialOverride()
```

AST · строки 51–54

```
52 Инициализирует — : UserParamBinding(FNiagaraTypeDefinition(UMaterialInterface::StaticClass()))
53 Пустое тело функции.
```

<a id="sym-403874"></a>

## FNiagaraNaniteMeshRendererMeshProperties::FNiagaraNaniteMeshRendererMeshProperties

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 58 · function

```
FNiagaraNaniteMeshRendererMeshProperties::FNiagaraNaniteMeshRendererMeshProperties()
```

AST · строки 58–64

```
60 Ветка препроцессора — #if WITH_EDITORONLY_DATA
61   Вызывает MeshParameterBinding.SetUsage(ENiagaraParameterBindingUsage::NotParticle)
62   Вызывает MeshParameterBinding.SetAllowedObjects({ UStaticMesh::StaticClass() })
```

<a id="sym-403875"></a>

## FNiagaraNaniteMeshRendererMeshProperties::GetResolvedMesh

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 66 · function

```
UStaticMesh * FNiagaraNaniteMeshRendererMeshProperties::GetResolvedMesh(const FNiagaraEmitterInstance * InEmitter) const
```

AST · строки 66–73

```
68 Если (InEmitter && MeshParameterBinding.ResolvedParameter.IsValid())
70   Возвращает Cast<UStaticMesh>(InEmitter->GetRendererBoundVariables().GetUObject(MeshParameterBinding.ResolvedParameter))
72 Возвращает Mesh.Get()
```

<a id="sym-403876"></a>

## UNiagaraNaniteRendererProperties::UNiagaraNaniteRendererProperties

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 75 · function

```
UNiagaraNaniteRendererProperties::UNiagaraNaniteRendererProperties()
```

AST · строки 75–88

```
77 Записывает в AttributeBindings значение { &PositionBinding, &RotationBinding, &ScaleBinding, &PreviousPositionBinding, &PreviousRotationBinding, &PreviousScaleBinding, &RendererVisibilityTagBinding, &MeshIndexBinding, }
```

<a id="sym-403877"></a>

## UNiagaraNaniteRendererProperties::PostLoad

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 90 · function

```
void UNiagaraNaniteRendererProperties::PostLoad()
```

AST · строки 90–96

```
92 Вызывает Super::PostLoad()
94 Вызывает PostLoadBindings(SourceMode)
95 Вызывает MaterialParameters.ConditionalPostLoad()
```

<a id="sym-403878"></a>

## UNiagaraNaniteRendererProperties::PostInitProperties

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 98 · function

```
void UNiagaraNaniteRendererProperties::PostInitProperties()
```

AST · строки 98–114

```
100 Объявляет — using namespace NiagaraNaniteRendererPropertiesLocal;
102 Вызывает Super::PostInitProperties()
104 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
107   Если (FModuleManager::Get().IsModuleLoaded("Niagara") == false)
109     Вызывает NiagaraNaniteRendererPropertiesLocal::RendererPropertiesToDeferredInit.Add(this)
110     Завершает вызов без значения
112   Вызывает SetupBindings(this)
```

<a id="sym-403879"></a>

## UNiagaraNaniteRendererProperties::Serialize

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 116 · function

```
void UNiagaraNaniteRendererProperties::Serialize(FArchive & Ar)
```

Передаёт управление Super::Serialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 116–132

```
130 Вызывает Super::Serialize(Ar)
```

<a id="sym-403880"></a>

## UNiagaraNaniteRendererProperties::PostEditChangeProperty

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 135 · function

```
void UNiagaraNaniteRendererProperties::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 135–155

```
137 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
139 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
140 Объявляет — const FName MemberPropertyName = PropertyChangedEvent.GetMemberPropertyName();
142 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraNaniteRendererProperties, SourceMode))
144   Вызывает UpdateSourceModeDerivates(SourceMode, true)
149 Если ((MemberPropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraNaniteRendererProperties, OverrideMaterials)) || (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraNaniteRendererProperties, Meshes)) || (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraNaniteRendererProperties, MaterialParameters)) )
153   Вызывает UpdateMICs()
```

<a id="sym-403881"></a>

## UNiagaraNaniteRendererProperties::InitCDOPropertiesAfterModuleStartup

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 158 · function

```
void UNiagaraNaniteRendererProperties::InitCDOPropertiesAfterModuleStartup()
```

AST · строки 158–172

```
160 Объявляет — using namespace NiagaraNaniteRendererPropertiesLocal;
162 Объявляет — UNiagaraNaniteRendererProperties* CDO = CastChecked<UNiagaraNaniteRendererProperties>(UNiagaraNaniteRendererProperties::StaticClass()->GetDefaultObject());
163 Вызывает SetupBindings(CDO)
165 Перебор — for (TWeakObjectPtr<UNiagaraNaniteRendererProperties>& WeakProps : NiagaraNaniteRendererPropertiesLocal::RendererPropertiesToDeferredInit)
167   Если (UNiagaraNaniteRendererProperties* Props = WeakProps.Get())
169     Вызывает SetupBindings(Props)
```

<a id="sym-403882"></a>

## UNiagaraNaniteRendererProperties::CreateEmitterRenderer

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 174 · function

```
FNiagaraRenderer * UNiagaraNaniteRendererProperties::CreateEmitterRenderer(ERHIFeatureLevel::Type FeatureLevel,const FNiagaraEmitterInstance * Emitter,const FNiagaraSystemInstanceController & InController)
```

AST · строки 174–179

```
176 Объявляет — FNiagaraRenderer* NewRenderer = new FNiagaraRendererNanite(FeatureLevel, this, Emitter);
177 Вызывает NewRenderer->Initialize(this, Emitter, InController)
178 Возвращает NewRenderer
```

<a id="sym-403883"></a>

## UNiagaraNaniteRendererProperties::CreateBoundsCalculator

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 181 · function

```
FNiagaraBoundsCalculator * UNiagaraNaniteRendererProperties::CreateBoundsCalculator()
```

AST · строки 181–217

```
183 Объявляет — FBox LocalBounds;
184 Вызывает LocalBounds.Init()
186 Объявляет — FVector MaxLocalMeshOffset(ForceInitToZero);
187 Объявляет — FVector MaxWorldMeshOffset(ForceInitToZero);
189 Объявляет — bool bLocalSpace = false;
190 Если (FVersionedNiagaraEmitterData* EmitterData = GetEmitterData())
192   Записывает в bLocalSpace значение EmitterData->bLocalSpace
195 Перебор — for (const FNiagaraNaniteMeshRendererMeshProperties& MeshProperties : Meshes)
197   Объявляет — UStaticMesh* ResolvedMesh = MeshProperties.GetResolvedMesh(nullptr);
198   Если (ResolvedMesh == nullptr)
200     Переходит к следующей итерации — continue;
203   Объявляет — FBox MeshBounds = MeshProperties.Mesh->GetBounds().GetBox();
204   Обновляет MeshBounds.Min операцией *= с FVector(MeshProperties.Scale)
205   Обновляет MeshBounds.Max операцией *= с FVector(MeshProperties.Scale)
207   Обновляет LocalBounds операцией += с MeshBounds
210 Если (LocalBounds.IsValid)
213   Объявляет — const FVector Extents = LocalBounds.Max.GetAbs().ComponentMax(LocalBounds.Min.GetAbs());
214   Возвращает new FNiagaraBoundsCalculatorHelper<false, true, false>(Extents, MaxLocalMeshOffset, MaxWorldMeshOffset, bLocalSpace)
216 Возвращает nullptr
```

<a id="sym-403884"></a>

## UNiagaraNaniteRendererProperties::GetUsedMaterials

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 219 · function

```
void UNiagaraNaniteRendererProperties::GetUsedMaterials(const FNiagaraEmitterInstance * InEmitter,TArray<UMaterialInterface * > & OutMaterials) const
```

AST · строки 219–240

```
221 Объявляет — TArray<UMaterialInterface*> OrderedMeshMaterials;
222 Перебор — for (const FNiagaraNaniteMeshRendererMeshProperties& Mesh : Meshes)
224   Вызывает OrderedMeshMaterials.Reset(0)
225   Вызывает GetMeshUsedMaterials(Mesh, InEmitter, OrderedMeshMaterials)
226   Если (OrderedMeshMaterials.Num() > 0)
228     Вызывает ApplyMaterialOverrides(InEmitter, OrderedMeshMaterials)
230     Вызывает OutMaterials.Reserve(OutMaterials.Num() + OrderedMeshMaterials.Num())
231     Перебор — for (TObjectPtr<UMaterialInterface> MaterialInterface : OrderedMeshMaterials)
233       Если (MaterialInterface)
235         Вызывает OutMaterials.AddUnique(MaterialInterface)
```

<a id="sym-403885"></a>

## UNiagaraNaniteRendererProperties::GetUsedMeshes

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 242 · function

```
void UNiagaraNaniteRendererProperties::GetUsedMeshes(const FNiagaraEmitterInstance * InEmitter,TArray<UObject * > & OutMeshes) const
```

AST · строки 242–251

```
244 Перебор — for (const FNiagaraNaniteMeshRendererMeshProperties& Mesh : Meshes)
246   Если (UStaticMesh* ResolvedMesh = Mesh.GetResolvedMesh(InEmitter))
248     Вызывает OutMeshes.AddUnique(ResolvedMesh)
```

<a id="sym-403886"></a>

## UNiagaraNaniteRendererProperties::CacheFromCompiledData

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 253 · function

```
void UNiagaraNaniteRendererProperties::CacheFromCompiledData(const FNiagaraDataSetCompiledData * CompiledData)
```

AST · строки 253–307

```
255 Вызывает UpdateSourceModeDerivates(SourceMode)
256 Вызывает UpdateMICs()
259 Вызывает RendererLayout.Initialize(int32(ENiagaraNaniteVFLayout::Max))
260 Вызывает RendererLayout.SetVariableFromBinding(CompiledData, PositionBinding, int32(ENiagaraNaniteVFLayout::Position))
261 Вызывает RendererLayout.SetVariableFromBinding(CompiledData, RotationBinding, int32(ENiagaraNaniteVFLayout::Rotation))
262 Вызывает RendererLayout.SetVariableFromBinding(CompiledData, ScaleBinding, int32(ENiagaraNaniteVFLayout::Scale))
263 Вызывает RendererLayout.SetVariableFromBinding(CompiledData, PreviousPositionBinding, int32(ENiagaraNaniteVFLayout::PrevPosition))
264 Вызывает RendererLayout.SetVariableFromBinding(CompiledData, PreviousRotationBinding, int32(ENiagaraNaniteVFLayout::PrevRotation))
265 Вызывает RendererLayout.SetVariableFromBinding(CompiledData, PreviousScaleBinding, int32(ENiagaraNaniteVFLayout::PrevScale))
266 Вызывает RendererLayout.Finalize()
269 Вызывает InitParticleDataSetAccessor(PositionDataSetAccessor, CompiledData, PositionBinding)
270 Вызывает InitParticleDataSetAccessor(RotationDataSetAccessor, CompiledData, RotationBinding)
271 Вызывает InitParticleDataSetAccessor(ScaleDataSetAccessor, CompiledData, ScaleBinding)
272 Если (NeedsPreciseMotionVectors())
274   Вызывает InitParticleDataSetAccessor(PreviousPositionDataSetAccessor, CompiledData, PreviousPositionBinding)
275   Вызывает InitParticleDataSetAccessor(PreviousRotationDataSetAccessor, CompiledData, PreviousRotationBinding)
276   Вызывает InitParticleDataSetAccessor(PreviousScaleDataSetAccessor, CompiledData, PreviousScaleBinding)
278 Иначе
280   Вызывает InitParticleDataSetAccessor(PreviousPositionDataSetAccessor, CompiledData, PositionBinding)
281   Вызывает InitParticleDataSetAccessor(PreviousRotationDataSetAccessor, CompiledData, RotationBinding)
282   Вызывает InitParticleDataSetAccessor(PreviousScaleDataSetAccessor, CompiledData, ScaleBinding)
284 Вызывает InitParticleDataSetAccessor(RendererVisTagDataSetAccessor, CompiledData, RendererVisibilityTagBinding)
285 Вызывает InitParticleDataSetAccessor(MeshIndexDataSetAccessor, CompiledData, MeshIndexBinding)
288 Вызывает PerInstanceDataFloatComponents.Empty(PerInstanceDataBindings.Num())
289 Перебор — for (const FNiagaraFloatParameterComponentBinding& ComponentBinding : PerInstanceDataBindings)
291   Объявляет — int32 ComponentIndex = INDEX_NONE;
292   Если (CompiledData && ComponentBinding.ResolvedParameter.IsValid())
294     Объявляет — FNiagaraVariableBase ParticleVariable = ComponentBinding.ResolvedParameter;
295     Если (ParticleVariable.RemoveRootNamespace(FNiagaraConstants::ParticleAttributeNamespaceString))
297       Объявляет — const FNiagaraRendererVariableInfo VariableInfo(CompiledData, ParticleVariable);
298       Если (VariableInfo.GetRawDatasetOffset() != INDEX_NONE)
300         Записывает в ComponentIndex значение VariableInfo.GetEncodedDatasetOffset() + ComponentBinding.Component
305   Вызывает PerInstanceDataFloatComponents.Add(ComponentIndex)
```

<a id="sym-403887"></a>

## UNiagaraNaniteRendererProperties::UpdateSourceModeDerivates

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 309 · function

```
void UNiagaraNaniteRendererProperties::UpdateSourceModeDerivates(ENiagaraRendererSourceDataMode InSourceMode,bool bFromPropertyEdit)
```

AST · строки 309–320

```
311 Вызывает Super::UpdateSourceModeDerivates(InSourceMode, bFromPropertyEdit)
313 Объявляет — FVersionedNiagaraEmitterBase OwnerEmitter = GetOuterEmitterBase();
314 Вызывает UpdatePreviousBindings(OwnerEmitter)
316 Перебор — for (FNiagaraMaterialAttributeBinding& MaterialParamBinding : MaterialParameters.AttributeBindings)
318   Вызывает MaterialParamBinding.CacheValues(OwnerEmitter.Emitter)
```

<a id="sym-403888"></a>

## UNiagaraNaniteRendererProperties::PopulateRequiredBindings

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 322 · function

```
bool UNiagaraNaniteRendererProperties::PopulateRequiredBindings(FNiagaraParameterStore & InParameterStore)
```

AST · строки 322–360

```
324 Объявляет — bool bAnyAdded = Super::PopulateRequiredBindings(InParameterStore);
326 Перебор — for (const FNiagaraVariableAttributeBinding* Binding : AttributeBindings)
328   Если (Binding && Binding->CanBindToHostParameterMap())
330     Вызывает InParameterStore.AddParameter(Binding->GetParamMapBindableVariable(), false)
331     Записывает в bAnyAdded значение true
335 Перебор — for (FNiagaraNaniteMeshRendererMeshProperties& Mesh : Meshes)
337   Если (Mesh.MeshParameterBinding.ResolvedParameter.IsValid())
339     Вызывает InParameterStore.AddParameter(Mesh.MeshParameterBinding.ResolvedParameter, false)
340     Записывает в bAnyAdded значение true
344 Перебор — for (const FNiagaraMaterialAttributeBinding& MaterialParamBinding : MaterialParameters.AttributeBindings)
346   Вызывает InParameterStore.AddParameter(MaterialParamBinding.GetParamMapBindableVariable(), false)
347   Записывает в bAnyAdded значение true
350 Перебор — for (const FNiagaraFloatParameterComponentBinding& PerInstanceBinding : PerInstanceDataBindings)
352   Если (PerInstanceBinding.ResolvedParameter.IsValid())
354     Вызывает InParameterStore.AddParameter(PerInstanceBinding.ResolvedParameter, false)
355     Записывает в bAnyAdded значение true
359 Возвращает bAnyAdded
```

<a id="sym-403889"></a>

## UNiagaraNaniteRendererProperties::GetOptionalAttributes

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 363 · function

```
const TArray<FNiagaraVariable> & UNiagaraNaniteRendererProperties::GetOptionalAttributes()
```

Границы Ctags · строки 363–380

```
365 Объявляет — using namespace NiagaraNaniteRendererPropertiesLocal;
367 Объявляет — static TArray<FNiagaraVariable> Attrs;
368 Если (Attrs.Num() == 0)
370   Записывает в Attrs значение { SYS_PARAM_PARTICLES_POSITION, SYS_PARAM_PARTICLES_MESH_ORIENTATION, SYS_PARAM_PARTICLES_SCALE, SYS_PARAM_PARTICLES_VISIBILITY_TAG, SYS_PARAM_PARTICLES_MESH_INDEX, }
379 Возвращает Attrs
```

<a id="sym-403890"></a>

## UNiagaraNaniteRendererProperties::GetAdditionalVariables

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 382 · function

```
void UNiagaraNaniteRendererProperties::GetAdditionalVariables(TArray<FNiagaraVariableBase> & OutArray) const
```

AST · строки 382–391

```
384 Если (NeedsPreciseMotionVectors())
386   Вызывает OutArray.Reserve(OutArray.Num() + 3)
387   Вызывает OutArray.AddUnique(PreviousPositionBinding.GetParamMapBindableVariable())
388   Вызывает OutArray.AddUnique(PreviousRotationBinding.GetParamMapBindableVariable())
389   Вызывает OutArray.AddUnique(PreviousScaleBinding.GetParamMapBindableVariable())
```

<a id="sym-403891"></a>

## UNiagaraNaniteRendererProperties::GetRendererWidgets

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 393 · function

```
void UNiagaraNaniteRendererProperties::GetRendererWidgets(const FNiagaraEmitterInstance * InEmitter,TArray<TSharedPtr<SWidget>> & OutWidgets,TSharedPtr<FAssetThumbnailPool> InThumbnailPool) const
```

AST · строки 393–404

```
395 Объявляет — TArray<UObject*> Assets;
397 Перебор — for (const FNiagaraNaniteMeshRendererMeshProperties& MeshProperties : Meshes)
399   Объявляет — UStaticMesh* Mesh = MeshProperties.Mesh;
400   Вызывает Assets.Add(Mesh && Mesh->HasValidRenderData() ? Mesh : nullptr)
403 Вызывает CreateRendererWidgetsForAssets(Assets, InThumbnailPool, OutWidgets)
```

<a id="sym-403892"></a>

## UNiagaraNaniteRendererProperties::GetRendererTooltipWidgets

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 406 · function

```
void UNiagaraNaniteRendererProperties::GetRendererTooltipWidgets(const FNiagaraEmitterInstance * InEmitter,TArray<TSharedPtr<SWidget>> & OutWidgets,TSharedPtr<FAssetThumbnailPool> InThumbnailPool) const
```

AST · строки 406–413

```
408 Перебор — for (const FNiagaraNaniteMeshRendererMeshProperties& MeshProperties : Meshes)
410   Объявляет — UStaticMesh* Mesh = MeshProperties.Mesh;
411   Вызывает OutWidgets.Add(SNew(STextBlock).Text(LOCTEXT("NaniteRenderer", "Nanite Renderer")))
```

<a id="sym-403893"></a>

## UNiagaraNaniteRendererProperties::GetRendererFeedback

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 420 · function

```
void UNiagaraNaniteRendererProperties::GetRendererFeedback(const FVersionedNiagaraEmitter & InEmitter,TArray<FNiagaraRendererFeedback> & OutErrors,TArray<FNiagaraRendererFeedback> & OutWarnings,TArray<FNiagaraRendererFeedback> & OutInfo) const
```

AST · строки 420–440

```
422 Вызывает Super::GetRendererFeedback(InEmitter, OutErrors, OutWarnings, OutInfo)
424 Если (MaterialParameters.HasAnyBindings())
426   Объявляет — TArray<UMaterialInterface*> Materials;
427   Вызывает GetUsedMaterials(nullptr, Materials)
428   Вызывает MaterialParameters.GetFeedback(Materials, OutWarnings)
431 Объявляет — const int32 MaxCustomFloats = FNiagaraRendererNanite::GetMaxCustomFloats();
432 Объявляет — const int32 NumCustomFloats = PerInstanceDataBindings.Num();
433 Если (NumCustomFloats > MaxCustomFloats)
435   Вызывает OutWarnings.Emplace( FText::Format(LOCTEXT("MaxCustomFloatsDesc", "The maximum number of custom floats {0} has been exceeded by {1}.  Data will be lost which may result in incorrect rendering, either in case the limit in code or reduce the amount of data sent."), FText::AsNumber(MaxCustomFloats), FText::AsNumber(NumCustomFloats - MaxCustomFloats)), LOCTEXT("MaxCustomFloatsTitle", "The maximum number of custom floats has been exceeded") )
```

<a id="sym-403894"></a>

## UNiagaraNaniteRendererProperties::GetBoundAttributes

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 442 · function

```
TArray<FNiagaraVariable> UNiagaraNaniteRendererProperties::GetBoundAttributes() const
```

AST · строки 442–480

```
444 Объявляет — TArray<FNiagaraVariable> BoundAttributes = Super::GetBoundAttributes();
445 Вызывает BoundAttributes.Reserve(BoundAttributes.Num() + MaterialParameters.AttributeBindings.Num() + PerInstanceDataBindings.Num())
447 Перебор — for (const FNiagaraMaterialAttributeBinding& MaterialParamBinding : MaterialParameters.AttributeBindings)
449   Вызывает BoundAttributes.AddUnique(MaterialParamBinding.GetParamMapBindableVariable())
452 Перебор — for (const FNiagaraFloatParameterComponentBinding& ComponentBinding : PerInstanceDataBindings)
454   Если (ComponentBinding.ResolvedParameter.IsValid())
456     Вызывает BoundAttributes.AddUnique(ComponentBinding.ResolvedParameter)
460 Перебор — for (const FNiagaraNaniteMeshRendererMeshProperties& Mesh : Meshes)
462   Если (Mesh.MeshParameterBinding.IsSetToDefault() == false)
464     Вызывает BoundAttributes.AddUnique(Mesh.MeshParameterBinding.AliasedParameter)
468 Если (bOverrideMaterials)
470   Перебор — for (const FNiagaraNaniteMaterialOverride& MaterialOverride : OverrideMaterials)
472     Если (MaterialOverride.UserParamBinding.Parameter.IsValid())
474       Вызывает BoundAttributes.AddUnique(MaterialOverride.UserParamBinding.Parameter)
479 Возвращает BoundAttributes
```

<a id="sym-403895"></a>

## UNiagaraNaniteRendererProperties::RenameVariable

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 482 · function

```
void UNiagaraNaniteRendererProperties::RenameVariable(const FNiagaraVariableBase & OldVariable,const FNiagaraVariableBase & NewVariable,const FVersionedNiagaraEmitterBase & InEmitter)
```

AST · строки 482–494

```
484 Вызывает Super::RenameVariable(OldVariable, NewVariable, InEmitter)
485 Ветка препроцессора — #if WITH_EDITORONLY_DATA
486   Вызывает MaterialParameters.RenameVariable(OldVariable, NewVariable, InEmitter, GetCurrentSourceMode())
488   Объявляет — const FString EmitterName = InEmitter.Emitter ? InEmitter.Emitter->GetUniqueEmitterName() : FString();
489   Перебор — for (FNiagaraFloatParameterComponentBinding& Binding : PerInstanceDataBindings)
491     Вызывает Binding.OnRenameVariable(OldVariable, NewVariable, EmitterName)
```

<a id="sym-403896"></a>

## UNiagaraNaniteRendererProperties::RemoveVariable

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 496 · function

```
void UNiagaraNaniteRendererProperties::RemoveVariable(const FNiagaraVariableBase & OldVariable,const FVersionedNiagaraEmitterBase & InEmitter)
```

AST · строки 496–508

```
498 Вызывает Super::RemoveVariable(OldVariable, InEmitter)
499 Ветка препроцессора — #if WITH_EDITORONLY_DATA
500   Вызывает MaterialParameters.RemoveVariable(OldVariable, InEmitter, GetCurrentSourceMode())
502   Объявляет — const FString EmitterName = InEmitter.Emitter ? InEmitter.Emitter->GetUniqueEmitterName() : FString();
503   Перебор — for (FNiagaraFloatParameterComponentBinding& Binding : PerInstanceDataBindings)
505     Вызывает Binding.OnRemoveVariable(OldVariable, EmitterName)
```

<a id="sym-403897"></a>

## UNiagaraNaniteRendererProperties::RenameEmitter

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 510 · function

```
void UNiagaraNaniteRendererProperties::RenameEmitter(const FName & InOldName,const UNiagaraEmitter * InRenamedEmitter)
```

AST · строки 510–521

```
512 Вызывает Super::RenameEmitter(InOldName, InRenamedEmitter)
514 Если (InRenamedEmitter)
516   Перебор — for (FNiagaraFloatParameterComponentBinding& Binding : PerInstanceDataBindings)
518     Вызывает Binding.OnRenameEmitter(InRenamedEmitter->GetUniqueEmitterName())
```

<a id="sym-403898"></a>

## UNiagaraNaniteRendererProperties::GetMeshUsedMaterials

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 524 · function

```
void UNiagaraNaniteRendererProperties::GetMeshUsedMaterials(const FNiagaraNaniteMeshRendererMeshProperties & MeshProperties,const FNiagaraEmitterInstance * InEmitter,TArray<UMaterialInterface * > & OutMaterials) const
```

AST · строки 524–557

```
526 Объявляет — const UStaticMesh* StaticMesh = MeshProperties.GetResolvedMesh(InEmitter);
527 Объявляет — const FStaticMeshRenderData* RenderData = StaticMesh ? StaticMesh->GetRenderData() : nullptr;
528 Если (RenderData == nullptr )
530   Завершает вызов без значения
533 Перебор — for (const FStaticMeshLODResources& LODModel : RenderData->LODResources)
535   Перебор — for (const FStaticMeshSection& Section : LODModel.Sections)
537     Если (Section.MaterialIndex >= 0)
539       Если (Section.MaterialIndex >= OutMaterials.Num())
541         Вызывает OutMaterials.AddZeroed(Section.MaterialIndex - OutMaterials.Num() + 1)
543       Иначе
543         Если (OutMaterials[Section.MaterialIndex])
545           Переходит к следующей итерации — continue;
548       Объявляет — UMaterialInterface* Material = StaticMesh->GetMaterial(Section.MaterialIndex);
549       Если (!Material)
551         Записывает в Material значение UMaterial::GetDefaultMaterial(MD_Surface)
553       Записывает в OutMaterials[Section.MaterialIndex] значение Material
```

<a id="sym-403899"></a>

## UNiagaraNaniteRendererProperties::UpdatePreviousBindings

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 559 · function

```
void UNiagaraNaniteRendererProperties::UpdatePreviousBindings(const FVersionedNiagaraEmitterBase & Emitter)
```

AST · строки 559–568

```
562 Если (!HasAnyFlags(RF_NeedPostLoad) && (Emitter.Emitter && !Emitter.Emitter->HasAnyFlags(RF_NeedLoad)))
564   Вызывает PreviousPositionBinding.SetAsPreviousValue(PositionBinding, Emitter, SourceMode)
565   Вызывает PreviousRotationBinding.SetAsPreviousValue(RotationBinding, Emitter, SourceMode)
566   Вызывает PreviousScaleBinding.SetAsPreviousValue(ScaleBinding, Emitter, SourceMode)
```

<a id="sym-403900"></a>

## UNiagaraNaniteRendererProperties::UpdateMICs

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 570 · function

```
void UNiagaraNaniteRendererProperties::UpdateMICs()
```

AST · строки 570–604

```
572 Ветка препроцессора — #if WITH_EDITORONLY_DATA
574   Объявляет — TArray<TObjectPtr<UMaterialInstanceConstant>> MICMaterials;
575   Вызывает MICMaterials.Reserve(MICOverrideMaterials.Num())
576   Перебор — for (const FNiagaraNaniteMICOverride& ExistingOverride : MICOverrideMaterials)
578     Вызывает MICMaterials.Add(ExistingOverride.ReplacementMaterial)
580   Вызывает MICOverrideMaterials.Reset(0)
583   Объявляет — TArray<UMaterialInterface*> Materials;
584   Вызывает GetUsedMaterials(nullptr, Materials)
586   Вызывает UpdateMaterialParametersMIC(MaterialParameters, Materials, MICMaterials)
589   Цикл — for (int i = 0; i < MICMaterials.Num(); ++i)
591     Объявляет — const FNiagaraNaniteMICOverride* ExistingOverride = MICOverrideMaterials.FindByPredicate([FindMaterial = Materials[i]](const FNiagaraNaniteMICOverride& ExistingOverride) { return ExistingOverride.OriginalMaterial == FindMaterial; });
592     Если (ExistingOverride)
594       Вызывает ensureMsgf(ExistingOverride->ReplacementMaterial == MICMaterials[i], TEXT("MIC Material should match replacement material, static bindings will be incorrect.  Please report this issue."))
596     Иначе
598       Объявляет — FNiagaraNaniteMICOverride& NewOverride = MICOverrideMaterials.AddDefaulted_GetRef();
599       Записывает в NewOverride.OriginalMaterial значение Materials[i]
600       Записывает в NewOverride.ReplacementMaterial значение MICMaterials[i]
```

<a id="sym-403901"></a>

## UNiagaraNaniteRendererProperties::UpdateMICs::__anon4693ca5c0102

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 591 · function

```
UNiagaraNaniteRendererProperties::UpdateMICs::__anon4693ca5c0102(const FNiagaraNaniteMICOverride& ExistingOverride)
```

Лямбда AST · строки 591–591

```
591 Захват лямбды — [FindMaterial = Materials[i]]
591 Возвращает ExistingOverride.OriginalMaterial == FindMaterial
```

<a id="sym-403902"></a>

## UNiagaraNaniteRendererProperties::ApplyMaterialOverrides

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 606 · function

```
void UNiagaraNaniteRendererProperties::ApplyMaterialOverrides(const FNiagaraEmitterInstance * EmitterInstance,TArray<UMaterialInterface * > & InOutMaterials) const
```

AST · строки 606–651

```
608 Если (bOverrideMaterials)
610   Объявляет — const int32 NumOverrideMaterials = FMath::Min(OverrideMaterials.Num(), InOutMaterials.Num());
611   Цикл — for (int32 OverrideIndex = 0; OverrideIndex < NumOverrideMaterials; ++OverrideIndex)
613     Если (!InOutMaterials[OverrideIndex])
615       Переходит к следующей итерации — continue;
618     Объявляет — UMaterialInterface* OverrideMat = nullptr;
623     Если (EmitterInstance && OverrideMaterials[OverrideIndex].UserParamBinding.Parameter.IsValid())
625       Записывает в OverrideMat значение Cast<UMaterialInterface>(EmitterInstance->FindBinding(OverrideMaterials[OverrideIndex].UserParamBinding.Parameter))
628     Если (!OverrideMat)
630       Записывает в OverrideMat значение OverrideMaterials[OverrideIndex].ExplicitMat
633     Если (OverrideMat)
635       Записывает в InOutMaterials[OverrideIndex] значение OverrideMat
641 Если (MICOverrideMaterials.Num() > 0)
643   Перебор — for (UMaterialInterface*& Material : InOutMaterials)
645     Если (const FNiagaraNaniteMICOverride* Override = MICOverrideMaterials.FindByPredicate([&Material](const FNiagaraNaniteMICOverride& MICOverride) { return MICOverride.OriginalMaterial == Material; }))
647       Записывает в Material значение Override->ReplacementMaterial
```

<a id="sym-403903"></a>

## UNiagaraNaniteRendererProperties::ApplyMaterialOverrides::__anon4693ca5c0202

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraNaniteRendererProperties.cpp, строка 645 · function

```
UNiagaraNaniteRendererProperties::ApplyMaterialOverrides::__anon4693ca5c0202(const FNiagaraNaniteMICOverride& MICOverride)
```

Лямбда AST · строки 645–645

```
645 Захват лямбды — [&Material]
645 Возвращает MICOverride.OriginalMaterial == Material
```

<a id="sym-403904"></a>

## NiagaraRendererNaniteLocal::FUpdateInstancesContext::MakeTransform

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraRendererNanite.cpp, строка 68 · function

```
FRenderTransform NiagaraRendererNaniteLocal::FUpdateInstancesContext::MakeTransform(const FVector3f & Position,const FQuat4f & Rotation,const FVector3f & Scale) const
```

AST · строки 68–77

```
70 Возвращает FRenderTransform( FTransform3f( SimulationToComponent.TransformRotation(Rotation.GetNormalized()), SimulationToComponent.TransformPosition(Position), Scale ).ToMatrixWithScale() )
```

<a id="sym-403905"></a>

## NiagaraRendererNaniteLocal::FUpdateInstancesContext::MakePreviousTransform

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraRendererNanite.cpp, строка 79 · function

```
FRenderTransform NiagaraRendererNaniteLocal::FUpdateInstancesContext::MakePreviousTransform(const FVector3f & Position,const FQuat4f & Rotation,const FVector3f & Scale) const
```

AST · строки 79–88

```
81 Возвращает FRenderTransform( FTransform3f( PreviousSimulationToComponent.TransformRotation(Rotation.GetNormalized()), PreviousSimulationToComponent.TransformPosition(Position), Scale ).ToMatrixWithScale() )
```

<a id="sym-403906"></a>

## NiagaraRendererNaniteLocal::FUpdateInstancesContext::CopyInstancePerInstanceData

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraRendererNanite.cpp, строка 90 · function

```
void NiagaraRendererNaniteLocal::FUpdateInstancesContext::CopyInstancePerInstanceData(FInstanceSceneDataBuffers::FWriteView & ProxyData,const uint32 iInstance) const
```

AST · строки 90–116

```
92 Объявляет — int32 PerInstanceOffset = iInstance * RendererProperties->PerInstanceDataFloatComponents.Num();
93 Цикл — for (int32 iCustomFloat=0; iCustomFloat < RendererProperties->PerInstanceDataFloatComponents.Num(); ++iCustomFloat )
95   Объявляет — const int32 FloatComponent = RendererProperties->PerInstanceDataFloatComponents[iCustomFloat];
96   Если (FloatComponent == INDEX_NONE)
98     Записывает в ProxyData.InstanceCustomData[PerInstanceOffset++] значение DefaultCustomFloats[iCustomFloat]
100   Иначе
102     Объявляет — const bool bIsHalfFloat = (FloatComponent & (1 << 31)) != 0;
103     Если (bIsHalfFloat)
105       Объявляет — const int32 HalfComponent = FloatComponent & ~(1 << 31);
106       Объявляет — const FFloat16* ParticleData = reinterpret_cast<const FFloat16*>(DataToRender->GetComponentPtrHalf(HalfComponent));
107       Записывает в ProxyData.InstanceCustomData[PerInstanceOffset++] значение ParticleData[iInstance].GetFloat()
109     Иначе
111       Объявляет — const float* ParticleData = reinterpret_cast<const float*>(DataToRender->GetComponentPtrFloat(FloatComponent));
112       Записывает в ProxyData.InstanceCustomData[PerInstanceOffset++] значение ParticleData[iInstance]
```

<a id="sym-403907"></a>

## NiagaraRendererNaniteLocal::FUpdateInstancesContext::UpdateInstancesCPU

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraRendererNanite.cpp, строка 118 · function

```
void NiagaraRendererNaniteLocal::FUpdateInstancesContext::UpdateInstancesCPU(FInstanceSceneDataBuffers::FWriteView & ProxyData) const
```

AST · строки 118–175

```
120 Если (RendererProperties->SourceMode == ENiagaraRendererSourceDataMode::Particles)
123   Объявляет — const auto PositionReader = RendererProperties->PositionDataSetAccessor.GetReader(DataToRender);
124   Объявляет — const auto RotationReader = RendererProperties->RotationDataSetAccessor.GetReader(DataToRender);
125   Объявляет — const auto ScaleReader = RendererProperties->ScaleDataSetAccessor.GetReader(DataToRender);
126   Объявляет — const auto RendererVisReader = RendererProperties->RendererVisTagDataSetAccessor.GetReader(DataToRender);
127   Объявляет — const auto MeshIndexReader = RendererProperties->MeshIndexDataSetAccessor.GetReader(DataToRender);
128   Объявляет — const auto PreviousPositionReader = RendererProperties->PreviousPositionDataSetAccessor.GetReader(DataToRender);
129   Объявляет — const auto PreviousRotationReader = RendererProperties->PreviousRotationDataSetAccessor.GetReader(DataToRender);
130   Объявляет — const auto PreviousScaleReader = RendererProperties->PreviousScaleDataSetAccessor.GetReader(DataToRender);
132   Вызывает ProxyData.InstanceToPrimitiveRelative.SetNumUninitialized(DataToRender->GetNumInstances())
133   Вызывает ProxyData.PrevInstanceToPrimitiveRelative.SetNumUninitialized(DataToRender->GetNumInstances())
134   Вызывает ProxyData.InstanceCustomData.AddUninitialized(DataToRender->GetNumInstances() * RendererProperties->PerInstanceDataFloatComponents.Num())
136   Объявляет — uint32 NumInstances = 0;
137   Цикл — for (uint32 iInstance = 0; iInstance < DataToRender->GetNumInstances(); ++iInstance)
139     Объявляет — const int32 RendererVis = RendererVisReader.GetSafe(iInstance, DefaultRendererVis);
140     Объявляет — const int32 MeshIndex = MeshIndexReader.GetSafe(iInstance, DefaultMeshIndex);
141     Если (RendererVis != DefaultRendererVis || MeshIndex != DefaultMeshIndex)
143       Переходит к следующей итерации — continue;
146     Записывает в ProxyData.InstanceToPrimitiveRelative[NumInstances] значение MakeTransform( PositionReader.GetSafe(iInstance, DefaultPosition), RotationReader.GetSafe(iInstance, DefaultRotation) * MeshRotation, ScaleReader.GetSafe(iInstance, DefaultScale) * MeshScale )
151     Записывает в ProxyData.PrevInstanceToPrimitiveRelative[NumInstances] значение MakePreviousTransform( PreviousPositionReader.GetSafe(iInstance, DefaultPreviousPosition), PreviousRotationReader.GetSafe(iInstance, DefaultPreviousRotation) * MeshRotation, PreviousScaleReader.GetSafe(iInstance, DefaultPreviousScale) * MeshScale )
157     Вызывает CopyInstancePerInstanceData(ProxyData, iInstance)
159     Операция — ++NumInstances
161   Вызывает ProxyData.InstanceToPrimitiveRelative.SetNumUninitialized(NumInstances, EAllowShrinking::No)
162   Вызывает ProxyData.PrevInstanceToPrimitiveRelative.SetNumUninitialized(NumInstances, EAllowShrinking::No)
163   Вызывает ProxyData.InstanceCustomData.SetNumUninitialized(NumInstances * RendererProperties->PerInstanceDataFloatComponents.Num(), EAllowShrinking::No)
165 Иначе
167   Вызывает ProxyData.InstanceToPrimitiveRelative.SetNumUninitialized(1)
168   Вызывает ProxyData.PrevInstanceToPrimitiveRelative.SetNumUninitialized(1)
169   Вызывает ProxyData.InstanceCustomData.SetNumZeroed(RendererProperties->PerInstanceDataFloatComponents.Num())
171   Записывает в ProxyData.InstanceToPrimitiveRelative[0] значение MakeTransform(DefaultPosition, DefaultRotation, DefaultScale)
172   Записывает в ProxyData.PrevInstanceToPrimitiveRelative[0] значение MakeTransform(DefaultPreviousPosition, DefaultPreviousRotation, DefaultPreviousScale)
173   Вызывает CopyInstancePerInstanceData(ProxyData, 0)
```

<a id="sym-403908"></a>

## NiagaraRendererNaniteLocal::FUpdateInstancesContext::UpdateInstancesGPU

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraRendererNanite.cpp, строка 177 · function

```
void NiagaraRendererNaniteLocal::FUpdateInstancesContext::UpdateInstancesGPU(FRDGBuilder & GraphBuilder,const FGPUSceneWriteDelegateParams & GpuSceneParams) const
```

AST с фрагментами · строки 177–245

```
179 Вызывает check(GpuSceneParams.PersistentPrimitiveId != INDEX_NONE)
181 Объявляет — TConstArrayView<FNiagaraRendererVariableInfo> VFVariables = RendererProperties->RendererLayout.GetVFVariables_RenderThread();
183 Объявляет — const int32 NumCustomFloats = FMath::Min(RendererProperties->PerInstanceDataFloatComponents.Num(), FNiagaraNaniteGPUSceneCS::MaxCustomFloats);
184 Объявляет — const int32 NumCustomFloat4s = FMath::DivideAndRoundUp(NumCustomFloats, 4);
186 Объявляет — FNiagaraNaniteGPUSceneCS::FParameters* Parameters = GraphBuilder.AllocParameters<FNiagaraNaniteGPUSceneCS::FParameters>();
187 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Parameters->GPUSceneWriterParameters = GpuSceneParams.GPUWriteParams;
189 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Parameters->NumAllocatedInstances = NumInstancesEstimate;
191 Записывает в Parameters->ParticleCpuCount значение DataToRender->GetNumInstances()
192 Записывает в Parameters->ParticleGpuCountOffset значение DataToRender->GetGPUInstanceCountBufferOffset()
193 Записывает в Parameters->ParticleBufferStride значение DataToRender->GetFloatStride() / sizeof(float)
194 Записывает в Parameters->ParticleFloatData значение FNiagaraRenderer::GetSrvOrDefaultFloat(DataToRender->GetGPUBufferFloat())
195 Записывает в Parameters->ParticleHalfData значение FNiagaraRenderer::GetSrvOrDefaultHalf(DataToRender->GetGPUBufferHalf())
196 Записывает в Parameters->ParticleIntData значение FNiagaraRenderer::GetSrvOrDefaultInt(DataToRender->GetGPUBufferInt())
197 Записывает в Parameters->ParticleCountBuffer значение FNiagaraRenderer::GetSrvOrDefaultUInt(ComputeInterface->GetGPUInstanceCounterManager().GetInstanceCountBuffer())
198 Записывает в Parameters->NumCustomFloats значение NumCustomFloats
199 Записывает в Parameters->NumCustomFloat4s значение NumCustomFloat4s
200 Цикл — for (int32 i=0; i < NumCustomFloat4s; ++i)
202   Цикл — for (int32 j = 0; j < 4; ++j)
204     Объявляет — const int32 Offset = (i * 4) + j;
205     Записывает в Parameters->CustomFloatComponents[i][j] значение RendererProperties->PerInstanceDataFloatComponents.IsValidIndex(Offset) ? RendererProperties->PerInstanceDataFloatComponents[Offset] : INDEX_NONE
206     Записывает в Parameters->DefaultCustomFloats[i][j] значение DefaultCustomFloats[Offset]
209 Записывает в Parameters->PositionComponentOffset значение VFVariables[int32(ENiagaraNaniteVFLayout::Position)].GetGPUOffset()
210 Записывает в Parameters->RotationComponentOffset значение VFVariables[int32(ENiagaraNaniteVFLayout::Rotation)].GetGPUOffset()
211 Записывает в Parameters->ScaleComponentOffset значение VFVariables[int32(ENiagaraNaniteVFLayout::Scale)].GetGPUOffset()
212 Записывает в Parameters->PrevPositionComponentOffset значение VFVariables[int32(ENiagaraNaniteVFLayout::PrevPosition)].GetGPUOffset()
213 Записывает в Parameters->PrevRotationComponentOffset значение VFVariables[int32(ENiagaraNaniteVFLayout::PrevRotation)].GetGPUOffset()
214 Записывает в Parameters->PrevScaleComponentOffset значение VFVariables[int32(ENiagaraNaniteVFLayout::PrevScale)].GetGPUOffset()
215 Записывает в Parameters->DefaultPosition значение DefaultPosition
216 Записывает в Parameters->DefaultRotation значение DefaultRotation
217 Записывает в Parameters->DefaultScale значение DefaultScale
218 Записывает в Parameters->DefaultPrevPosition значение DefaultPreviousPosition
219 Записывает в Parameters->DefaultPrevRotation значение DefaultPreviousRotation
220 Записывает в Parameters->DefaultPrevScale значение DefaultPreviousScale
221 Записывает в Parameters->MeshScale значение MeshScale
222 Записывает в Parameters->MeshRotation значение MeshRotation
223 Записывает в Parameters->MeshIndex значение DefaultMeshIndex
224 Записывает в Parameters->RendererVis значение DefaultRendererVis
225 Записывает в Parameters->MeshIndexComponentOffset значение MeshIndexComponentOffset
226 Записывает в Parameters->RendererVisComponentOffset значение RendererVisComponentOffset
227 Записывает в Parameters->SimulationToComponent_Translation значение SimulationToComponent.GetTranslation()
228 Записывает в Parameters->SimulationToComponent_Rotation значение SimulationToComponent.GetRotation()
229 Записывает в Parameters->SimulationToComponent_Scale значение SimulationToComponent.GetScale3D()
230 Записывает в Parameters->PreviousSimulationToComponent_Translation значение PreviousSimulationToComponent.GetTranslation()
231 Записывает в Parameters->PreviousSimulationToComponent_Rotation значение PreviousSimulationToComponent.GetRotation()
232 Записывает в Parameters->PreviousSimulationToComponent_Scale значение PreviousSimulationToComponent.GetScale3D()
233 Записывает в Parameters->SimulationLWCTile значение SimulationLWCTile
234 Записывает в Parameters->PrimitiveId значение GpuSceneParams.PersistentPrimitiveId
236 Объявляет — TShaderMapRef<FNiagaraNaniteGPUSceneCS> Shader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
237 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NiagaraNanite"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, Shader, Parameters, FComputeShaderUtils::GetGroupCountWrapped(Parameters->NumAllocatedInstances, FNiagaraNaniteGPUSceneCS::ThreadGroupSize) )
```

<a id="sym-403909"></a>

## FNiagaraRendererNanite::FNiagaraRendererNanite

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraRendererNanite.cpp, строка 249 · function

```
FNiagaraRendererNanite::FNiagaraRendererNanite(ERHIFeatureLevel::Type FeatureLevel,const UNiagaraRendererProperties * InProperties,const FNiagaraEmitterInstance * Emitter)
```

AST · строки 249–266

```
250 Инициализирует — : FNiagaraRenderer(FeatureLevel, InProperties, Emitter)
252 Объявляет — const UNiagaraNaniteRendererProperties* RendererProperties = CastChecked<const UNiagaraNaniteRendererProperties>(InProperties);
253 Вызывает MeshDatas.AddDefaulted(RendererProperties->Meshes.Num())
255 Объявляет — const FNiagaraDataSet& ParticleDataSet = Emitter->GetParticleData();
256 Если (RendererProperties->MeshIndexBinding.CanBindToHostParameterMap() == false)
258   Объявляет — int32 DummyFloatOffset, DummyHalfOffset;
259   Вызывает ParticleDataSet.GetVariableComponentOffsets(RendererProperties->MeshIndexBinding.GetDataSetBindableVariable(), DummyFloatOffset, MeshIndexComponentOffset, DummyHalfOffset)
261 Если (RendererProperties->RendererVisibilityTagBinding.CanBindToHostParameterMap() == false)
263   Объявляет — int32 DummyFloatOffset, DummyHalfOffset;
264   Вызывает ParticleDataSet.GetVariableComponentOffsets(RendererProperties->RendererVisibilityTagBinding.GetDataSetBindableVariable(), DummyFloatOffset, RendererVisComponentOffset, DummyHalfOffset)
```

<a id="sym-403910"></a>

## FNiagaraRendererNanite::~FNiagaraRendererNanite

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraRendererNanite.cpp, строка 268 · function

```
FNiagaraRendererNanite::~FNiagaraRendererNanite()
```

Передаёт управление ReleaseComponents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 268–271

```
270 Вызывает ReleaseComponents()
```

<a id="sym-403911"></a>

## FNiagaraRendererNanite::Initialize

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraRendererNanite.cpp, строка 273 · function

```
void FNiagaraRendererNanite::Initialize(const UNiagaraRendererProperties * InProperties,const FNiagaraEmitterInstance * InEmitter,const FNiagaraSystemInstanceController & InController)
```

AST · строки 273–314

```
275 Вызывает FNiagaraRenderer::Initialize(InProperties, InEmitter, InController)
277 Объявляет — const UNiagaraNaniteRendererProperties* RendererProperties = CastChecked<const UNiagaraNaniteRendererProperties>(InProperties);
279 Цикл — for ( int32 iMesh=0; iMesh < MeshDatas.Num(); ++iMesh )
281   Объявляет — const FNiagaraNaniteMeshRendererMeshProperties& MeshProperties = RendererProperties->Meshes[iMesh];
282   Объявляет — FMeshData& MeshData = MeshDatas[iMesh];
283   Записывает в MeshData.Scale значение MeshProperties.Scale
284   Записывает в MeshData.Rotation значение MeshProperties.Rotation.Quaternion()
287   Если (UStaticMesh* ResolvedMesh = MeshProperties.GetResolvedMesh(InEmitter))
289     Объявляет — TArray<UMaterialInterface*> UsedMaterials;
290     Вызывает RendererProperties->GetMeshUsedMaterials(MeshProperties, InEmitter, UsedMaterials)
291     Вызывает RendererProperties->ApplyMaterialOverrides(InEmitter, UsedMaterials)
293     Перебор — for (UMaterialInterface* UsedMaterial : UsedMaterials)
295       Вызывает MeshData.MaterialRemapTable.Add( BaseMaterials_GT.IndexOfByPredicate( [&](UMaterialInterface* LookMat) { if (LookMat == UsedMaterial) { return true; } if (UMaterialInstanceDynamic* MID = Cast<UMaterialInstanceDynamic>(LookMat)) { return UsedMaterial == MID->Parent; } return false; } ) )
```

<a id="sym-403912"></a>

## FNiagaraRendererNanite::Initialize::__anonc97274cf0102

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraRendererNanite.cpp, строка 298 · function

```
FNiagaraRendererNanite::Initialize::__anonc97274cf0102(UMaterialInterface* LookMat)
```

Лямбда AST · строки 298–308

```
297 Захват лямбды — [&]
299 Если (LookMat == UsedMaterial)
301   Возвращает true
303 Если (UMaterialInstanceDynamic* MID = Cast<UMaterialInstanceDynamic>(LookMat))
305   Возвращает UsedMaterial == MID->Parent
307 Возвращает false
```

<a id="sym-403913"></a>

## FNiagaraRendererNanite::ReleaseComponents

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraRendererNanite.cpp, строка 316 · function

```
void FNiagaraRendererNanite::ReleaseComponents()
```

AST · строки 316–363

```
319 Если (IsInGameThread())
321   Цикл — for (int32 iMesh = 0; iMesh < MeshDatas.Num(); ++iMesh)
323     Объявляет — FMeshData& MeshData = MeshDatas[iMesh];
324     Если (UNiagaraStaticMeshComponent* MeshComponent = MeshData.MeshComponent.Get())
326       Вызывает MeshComponent->DestroyComponent()
327       Записывает в MeshData.MeshComponent значение nullptr
332 Иначе
334   Объявляет — TArray<TWeakObjectPtr<UNiagaraStaticMeshComponent>, TInlineAllocator<4>> ComponentsToDestroy;
335   Вызывает ComponentsToDestroy.Reserve(MeshDatas.Num())
336   Цикл — for (int32 iMesh = 0; iMesh < MeshDatas.Num(); ++iMesh)
338     Объявляет — FMeshData& MeshData = MeshDatas[iMesh];
339     Если (UNiagaraStaticMeshComponent* MeshComponent = MeshData.MeshComponent.Get())
341       Вызывает ComponentsToDestroy.Add(MeshComponent)
342       Записывает в MeshData.MeshComponent значение nullptr
346   Если (ComponentsToDestroy.Num() > 0)
348     Вызывает AsyncTask( ENamedThreads::GameThread, [ComponentArray = MoveTemp(ComponentsToDestroy)]() { for (TWeakObjectPtr<USceneComponent> WeakComponent : ComponentArray) { if (USceneComponent* Component = WeakComponent.Get()) { Component->DestroyComponent(); } } } )
```

<a id="sym-403914"></a>

## FNiagaraRendererNanite::ReleaseComponents::__anonc97274cf0202

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraRendererNanite.cpp, строка 351 · function

```
FNiagaraRendererNanite::ReleaseComponents::__anonc97274cf0202()
```

Лямбда AST · строки 351–359

```
350 Захват лямбды — [ComponentArray = MoveTemp(ComponentsToDestroy)]
352 Перебор — for (TWeakObjectPtr<USceneComponent> WeakComponent : ComponentArray)
354   Если (USceneComponent* Component = WeakComponent.Get())
356     Вызывает Component->DestroyComponent()
```

<a id="sym-403915"></a>

## FNiagaraRendererNanite::PostSystemTick_GameThread

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraRendererNanite.cpp, строка 366 · function

```
void FNiagaraRendererNanite::PostSystemTick_GameThread(const UNiagaraRendererProperties * InProperties,const FNiagaraEmitterInstance * Emitter)
```

AST · строки 366–554

```
368 Объявляет — using namespace NiagaraRendererNaniteLocal;
371 Объявляет — const FNiagaraDataSet& DataSet = Emitter->GetParticleData();
372 Объявляет — FNiagaraDataBuffer* DataToRender = DataSet.GetCurrentData();
373 Объявляет — FNiagaraSystemInstance* SystemInstance = Emitter->GetParentSystemInstance();
374 Объявляет — USceneComponent* OwnerComponent = SystemInstance ? SystemInstance->GetAttachComponent() : nullptr;
375 Если (DataToRender == nullptr || OwnerComponent == nullptr || !IsRendererEnabled(InProperties, Emitter))
377   Вызывает ReleaseComponents()
378   Завершает вызов без значения
381 Ветка препроцессора — #if WITH_EDITORONLY_DATA
383   Если (Emitter->IsDisabledFromIsolation())
385     Вызывает ReleaseComponents()
386     Завершает вызов без значения
392 Объявляет — const UNiagaraNaniteRendererProperties* RendererProperties = CastChecked<const UNiagaraNaniteRendererProperties>(InProperties);
393 Объявляет — const int32 NumInstancesEstimate = (RendererProperties->SourceMode == ENiagaraRendererSourceDataMode::Particles) ? Emitter->GetNumParticles() : 1;
394 Если (NumInstancesEstimate == 0)
396   Вызывает ReleaseComponents()
397   Завершает вызов без значения
401 Если (RendererProperties->MaterialParameters.HasAnyBindings())
403   Вызывает ProcessMaterialParameterBindings(RendererProperties->MaterialParameters, Emitter, MakeArrayView(BaseMaterials_GT))
407 Объявляет — const bool bUseLocalSpace = Emitter->IsLocalSpace();
408 Объявляет — const bool bUpdateInstancesOnCPU = SimTarget == ENiagaraSimTarget::CPUSim || RendererProperties->SourceMode != ENiagaraRendererSourceDataMode::Particles;
410 Объявляет — const FNiagaraParameterStore& ParameterStore = Emitter->GetRendererBoundVariables();
411 Объявляет — const FNiagaraPosition DefaultPos = FVector::ZeroVector;
412 Объявляет — const FQuat4f DefaultRot = FQuat4f::Identity;
413 Объявляет — const FVector3f DefaultScale = FVector3f::OneVector;
415 Объявляет — FUpdateInstancesContext UpdateContext;
416 Записывает в UpdateContext.RendererProperties значение RendererProperties
417 Записывает в UpdateContext.NumInstancesEstimate значение NumInstancesEstimate
418 Записывает в UpdateContext.DataToRender значение DataToRender
419 Записывает в UpdateContext.ComputeInterface значение SimTarget == ENiagaraSimTarget::GPUComputeSim ? FNiagaraGpuComputeDispatchInterface::Get(SystemInstance->GetWorld()) : nullptr
420 Цикл — for (int32 i = 0; i < RendererProperties->PerInstanceDataBindings.Num(); ++i)
422   Объявляет — const FNiagaraFloatParameterComponentBinding& ComponentBinding = RendererProperties->PerInstanceDataBindings[i];
423   Объявляет — const float* ParameterData = reinterpret_cast<const float*>(ParameterStore.GetParameterData(ComponentBinding.ResolvedParameter));
424   Записывает в UpdateContext.DefaultCustomFloats[i] значение ParameterData ? ParameterData[ComponentBinding.Component] : ComponentBinding.DefaultValue
426 Записывает в UpdateContext.DefaultPosition значение ParameterStore.GetParameterValueOrDefault(RendererProperties->PositionBinding.GetParamMapBindableVariable(), DefaultPos)
427 Записывает в UpdateContext.DefaultRotation значение ParameterStore.GetParameterValueOrDefault(RendererProperties->RotationBinding.GetParamMapBindableVariable(), DefaultRot)
428 Записывает в UpdateContext.DefaultScale значение ParameterStore.GetParameterValueOrDefault(RendererProperties->ScaleBinding.GetParamMapBindableVariable(), DefaultScale)
429 Записывает в UpdateContext.DefaultPreviousPosition значение ParameterStore.GetParameterValueOrDefault(RendererProperties->PreviousPositionBinding.GetParamMapBindableVariable(), DefaultPos)
430 Записывает в UpdateContext.DefaultPreviousRotation значение ParameterStore.GetParameterValueOrDefault(RendererProperties->PreviousRotationBinding.GetParamMapBindableVariable(), DefaultRot)
431 Записывает в UpdateContext.DefaultPreviousScale значение ParameterStore.GetParameterValueOrDefault(RendererProperties->PreviousScaleBinding.GetParamMapBindableVariable(), DefaultScale)
432 Записывает в UpdateContext.DefaultRendererVis значение ParameterStore.GetParameterValueOrDefault(RendererProperties->RendererVisibilityTagBinding.GetParamMapBindableVariable(), RendererProperties->RendererVisibility)
433 Записывает в UpdateContext.MeshIndexComponentOffset значение MeshIndexComponentOffset
434 Записывает в UpdateContext.RendererVisComponentOffset значение RendererVisComponentOffset
435 Записывает в UpdateContext.SimulationLWCTile значение SystemInstance->GetLWCTile()
438 Если (bUpdateInstancesOnCPU)
440   Записывает в UpdateContext.SimulationToComponent значение bUseLocalSpace ? FTransform3f::Identity : FTransform3f(SystemInstance->GetWorldTransform().Inverse())
441   Записывает в UpdateContext.PreviousSimulationToComponent значение bUseLocalSpace ? FTransform3f::Identity : FTransform3f(SystemInstance->GetWorldTransform().Inverse())
443 Иначе
445   Записывает в UpdateContext.SimulationToComponent значение bUseLocalSpace ? FTransform3f(SystemInstance->GetWorldTransform()) : FTransform3f::Identity
446   Записывает в UpdateContext.PreviousSimulationToComponent значение bUseLocalSpace ? FTransform3f(SystemInstance->GetWorldTransform()) : FTransform3f::Identity
449 Объявляет — const TOptional<int32> DefaultMeshIndex = ParameterStore.GetParameterOptionalValue<int32>(RendererProperties->MeshIndexBinding.GetParamMapBindableVariable());
452 Объявляет — const int32 NumInstances = (RendererProperties->SourceMode == ENiagaraRendererSourceDataMode::Particles) ? Emitter->GetNumParticles()/*DataToRender->GetNumInstances()*/ : 1;
453 Цикл — for (int32 iMesh=0; iMesh < MeshDatas.Num(); ++iMesh)
455   Объявляет — FMeshData& MeshData = MeshDatas[iMesh];
456   Объявляет — UNiagaraStaticMeshComponent* MeshComponent = MeshData.MeshComponent.Get();
459   Если ( (UpdateContext.DefaultRendererVis != RendererProperties->RendererVisibility) || (DefaultMeshIndex.Get(iMesh) != iMesh) )
461     Если (MeshComponent)
463       Вызывает MeshComponent->SetStaticMesh(nullptr)
465     Переходит к следующей итерации — continue;
467   Записывает в UpdateContext.DefaultMeshIndex значение iMesh
468   Записывает в UpdateContext.MeshScale значение MeshData.Scale
469   Записывает в UpdateContext.MeshRotation значение MeshData.Rotation
475   Объявляет — UStaticMesh* ResolvedMesh = RendererProperties->Meshes[iMesh].GetResolvedMesh(Emitter);
476   Объявляет — UStaticMesh* ExistingMesh = MeshComponent ? MeshComponent->GetStaticMesh().Get() : nullptr;
477   Если (ExistingMesh != ResolvedMesh)
480     Если (ResolvedMesh == nullptr)
482       Если (MeshComponent)
484         Вызывает MeshComponent->SetStaticMesh(nullptr)
486       Переходит к следующей итерации — continue;
490     Если (MeshComponent == nullptr)
492       Записывает в MeshComponent значение NewObject<UNiagaraStaticMeshComponent>(OwnerComponent)
493       Вызывает MeshComponent->SetFlags(RF_Transient)
494       Вызывает MeshComponent->SetMobility(EComponentMobility::Movable)
495       Вызывает MeshComponent->SetStaticMesh(ResolvedMesh)
496       Вызывает MeshComponent->SetupAttachment(OwnerComponent)
497       Вызывает MeshComponent->RegisterComponentWithWorld(OwnerComponent->GetWorld())
498       Записывает в MeshComponent->bUseCpuOnlyUpdates значение SimTarget == ENiagaraSimTarget::CPUSim || RendererProperties->SourceMode != ENiagaraRendererSourceDataMode::Particles
499       Записывает в MeshComponent->NumCustomDataFloats значение RendererProperties->PerInstanceDataFloatComponents.Num()
500       Если ( UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(OwnerComponent) )
502         Записывает в MeshComponent->CastShadow значение PrimitiveComponent->CastShadow
503         Записывает в MeshComponent->bReceivesDecals значение PrimitiveComponent->bReceivesDecals
504         Записывает в MeshComponent->bRenderCustomDepth значение PrimitiveComponent->bRenderCustomDepth
505         Записывает в MeshComponent->CustomDepthStencilWriteMask значение PrimitiveComponent->CustomDepthStencilWriteMask
506         Записывает в MeshComponent->CustomDepthStencilValue значение PrimitiveComponent->CustomDepthStencilValue
507         Записывает в MeshComponent->TranslucencySortPriority значение PrimitiveComponent->TranslucencySortPriority
508         Записывает в MeshComponent->TranslucencySortDistanceOffset значение PrimitiveComponent->TranslucencySortDistanceOffset
510       Вызывает MeshComponent->Activate()
511       Вызывает MeshComponent->AddTickPrerequisiteComponent(OwnerComponent)
512       Цикл — for (int32 iMaterial = 0; iMaterial < MeshData.MaterialRemapTable.Num(); ++iMaterial)
514         Объявляет — const int32 RemapIndex = MeshData.MaterialRemapTable[iMaterial];
515         Вызывает MeshComponent->SetMaterial(iMaterial, BaseMaterials_GT.IsValidIndex(RemapIndex) ? BaseMaterials_GT[RemapIndex] : nullptr)
518       Записывает в MeshData.MeshComponent значение MeshComponent
520     Иначе
522       Вызывает MeshComponent->SetStaticMesh(ResolvedMesh)
528   Если ( MeshComponent == nullptr || MeshComponent->GetStaticMesh() == nullptr )
530     Переходит к следующей итерации — continue;
533   Если (bUpdateInstancesOnCPU)
535     Вызывает MeshComponent->UpdateInstanceCPU( UpdateContext.NumInstancesEstimate, [UpdateContext](FInstanceSceneDataBuffers::FWriteView& ProxyData) { UpdateContext.UpdateInstancesCPU(ProxyData); } )
543   Иначе
545     Вызывает MeshComponent->UpdateInstanceGPU( UpdateContext.NumInstancesEstimate, [UpdateContext](FRDGBuilder& GraphBuilder, const FGPUSceneWriteDelegateParams& GpuSceneParams) { UpdateContext.UpdateInstancesGPU(GraphBuilder, GpuSceneParams); } )
```

<a id="sym-403916"></a>

## FNiagaraRendererNanite::PostSystemTick_GameThread::__anonc97274cf0302

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraRendererNanite.cpp, строка 538 · function

```
FNiagaraRendererNanite::PostSystemTick_GameThread::__anonc97274cf0302(FInstanceSceneDataBuffers::FWriteView& ProxyData)
```

Лямбда AST · строки 538–540

```
537 Захват лямбды — [UpdateContext]
539 Вызывает UpdateContext.UpdateInstancesCPU(ProxyData)
```

<a id="sym-403917"></a>

## FNiagaraRendererNanite::PostSystemTick_GameThread::__anonc97274cf0402

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraRendererNanite.cpp, строка 548 · function

```
FNiagaraRendererNanite::PostSystemTick_GameThread::__anonc97274cf0402(FRDGBuilder& GraphBuilder, const FGPUSceneWriteDelegateParams& GpuSceneParams)
```

Лямбда AST · строки 548–550

```
547 Захват лямбды — [UpdateContext]
549 Вызывает UpdateContext.UpdateInstancesGPU(GraphBuilder, GpuSceneParams)
```

<a id="sym-403918"></a>

## FNiagaraRendererNanite::OnSystemComplete_GameThread

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraRendererNanite.cpp, строка 556 · function

```
void FNiagaraRendererNanite::OnSystemComplete_GameThread(const UNiagaraRendererProperties * InProperties,const FNiagaraEmitterInstance * Emitter)
```

Передаёт управление ReleaseComponents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 556–559

```
558 Вызывает ReleaseComponents()
```

<a id="sym-403919"></a>

## FNiagaraRendererNanite::GetMaxCustomFloats

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraRendererNanite.cpp, строка 561 · function

```
int32 FNiagaraRendererNanite::GetMaxCustomFloats()
```

AST · строки 561–564

```
563 Возвращает FNiagaraNaniteGPUSceneCS::MaxCustomFloats
```

<a id="sym-403920"></a>

## FNiagaraRendererNanite::FNiagaraRendererNanite

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraRendererNanite.h, строка 22 · prototype

```
FNiagaraRendererNanite::FNiagaraRendererNanite(ERHIFeatureLevel::Type FeatureLevel,const UNiagaraRendererProperties * InProps,const FNiagaraEmitterInstance * Emitter)
```

[Разбор связанной реализации](symbols-0404.md#sym-403909)

<a id="sym-403921"></a>

## FNiagaraRendererNanite::~FNiagaraRendererNanite

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraRendererNanite.h, строка 23 · prototype

```
FNiagaraRendererNanite::~FNiagaraRendererNanite()
```

[Разбор связанной реализации](symbols-0404.md#sym-403910)

<a id="sym-403922"></a>

## FNiagaraRendererNanite::Initialize

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraRendererNanite.h, строка 25 · prototype

```
void FNiagaraRendererNanite::Initialize(const UNiagaraRendererProperties * InProperties,const FNiagaraEmitterInstance * InEmitter,const FNiagaraSystemInstanceController & InController)
```

[Разбор связанной реализации](symbols-0404.md#sym-403911)

<a id="sym-403923"></a>

## FNiagaraRendererNanite::ReleaseComponents

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraRendererNanite.h, строка 27 · prototype

```
void FNiagaraRendererNanite::ReleaseComponents()
```

[Разбор связанной реализации](symbols-0404.md#sym-403913)

<a id="sym-403924"></a>

## FNiagaraRendererNanite::PostSystemTick_GameThread

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraRendererNanite.h, строка 30 · prototype

```
void FNiagaraRendererNanite::PostSystemTick_GameThread(const UNiagaraRendererProperties * InProperties,const FNiagaraEmitterInstance * Emitter)
```

[Разбор связанной реализации](symbols-0404.md#sym-403915)

Комментарий исходника

```
FNiagaraRenderer interface BEGIN
```

<a id="sym-403925"></a>

## FNiagaraRendererNanite::OnSystemComplete_GameThread

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraRendererNanite.h, строка 31 · prototype

```
void FNiagaraRendererNanite::OnSystemComplete_GameThread(const UNiagaraRendererProperties * InProperties,const FNiagaraEmitterInstance * Emitter)
```

[Разбор связанной реализации](symbols-0404.md#sym-403918)

<a id="sym-403926"></a>

## FNiagaraRendererNanite::GetMaxCustomFloats

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraRendererNanite.h, строка 34 · prototype

```
int32 FNiagaraRendererNanite::GetMaxCustomFloats()
```

[Разбор связанной реализации](symbols-0404.md#sym-403919)

<a id="sym-403927"></a>

## NiagaraStaticMeshComponentPrivate::FNaniteSceneProxy::FNaniteSceneProxy

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.cpp, строка 15 · function

```
NiagaraStaticMeshComponentPrivate::FNaniteSceneProxy::FNaniteSceneProxy(Nanite::FMaterialAudit & InNaniteMaterials,const FInstancedStaticMeshSceneProxyDesc & InDesc)
```

AST · строки 15–19

```
16 Инициализирует — : Nanite::FSceneProxy(InNaniteMaterials, InDesc)
18 Записывает в bAlwaysHasVelocity значение true
```

<a id="sym-403928"></a>

## NiagaraStaticMeshComponentPrivate::FMeshSceneProxy::FMeshSceneProxy

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.cpp, строка 25 · function

```
NiagaraStaticMeshComponentPrivate::FMeshSceneProxy::FMeshSceneProxy(const FInstancedStaticMeshSceneProxyDesc & InDesc,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 25–29

```
26 Инициализирует — : FInstancedStaticMeshSceneProxy(InDesc, InFeatureLevel)
28 Записывает в bAlwaysHasVelocity значение true
```

<a id="sym-403929"></a>

## UNiagaraStaticMeshComponent::UNiagaraStaticMeshComponent

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.cpp, строка 33 · function

```
UNiagaraStaticMeshComponent::UNiagaraStaticMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 33–51

```
34 Инициализирует — : Super(ObjectInitializer)
37 Записывает в bAffectDynamicIndirectLighting значение false
38 Записывает в bAffectDistanceFieldLighting значение false
40 Записывает в BodyInstance.bSimulatePhysics значение false
41 Вызывает SetGenerateOverlapEvents(false)
43 Записывает в bEnableVertexColorMeshPainting значение false
45 Записывает в bNavigationRelevant значение false
46 Записывает в bCanEverAffectNavigation значение false
48 Записывает в bEnableAutoLODGeneration значение false
50 Записывает в Mobility значение EComponentMobility::Movable
```

<a id="sym-403930"></a>

## UNiagaraStaticMeshComponent::OnComponentDestroyed

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.cpp, строка 53 · function

```
void UNiagaraStaticMeshComponent::OnComponentDestroyed(bool)
```

Передаёт управление PendingCpuUpdateFunction.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 53–57

```
55 Вызывает PendingCpuUpdateFunction.Reset()
```

<a id="sym-403931"></a>

## UNiagaraStaticMeshComponent::CreateSceneProxy

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.cpp, строка 59 · function

```
FPrimitiveSceneProxy * UNiagaraStaticMeshComponent::CreateSceneProxy()
```

AST · строки 59–66

```
61 Если (NumInstances <= 0)
63   Возвращает nullptr
65 Возвращает Super::CreateSceneProxy()
```

<a id="sym-403932"></a>

## UNiagaraStaticMeshComponent::GetRenderMatrix

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.cpp, строка 68 · function

```
FMatrix UNiagaraStaticMeshComponent::GetRenderMatrix() const
```

AST · строки 68–71

```
70 Возвращает GetComponentTransform().ToMatrixWithScale()
```

<a id="sym-403933"></a>

## UNiagaraStaticMeshComponent::CalcBounds

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.cpp, строка 73 · function

```
FBoxSphereBounds UNiagaraStaticMeshComponent::CalcBounds(const FTransform & BoundTransform) const
```

AST · строки 73–85

```
76 Если (USceneComponent* OuterComponent = GetTypedOuter<USceneComponent>())
78   Возвращает OuterComponent->Bounds
82 Объявляет — const float DefaultBoundsExtent = 10.0f;
83 Объявляет — const FBox LocalBounds = FBox(-FVector::OneVector * DefaultBoundsExtent, FVector::OneVector * DefaultBoundsExtent);
84 Возвращает LocalBounds.TransformBy(BoundTransform)
```

<a id="sym-403934"></a>

## UNiagaraStaticMeshComponent::GetStreamingBounds

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.cpp, строка 88 · function

```
FBox UNiagaraStaticMeshComponent::GetStreamingBounds() const
```

Возвращает результат FBox::BuildAABB с аргументами Bounds.Origin, Bounds.BoxExtent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает FBox::BuildAABB(Bounds.Origin, Bounds.BoxExtent)
```

<a id="sym-403935"></a>

## UNiagaraStaticMeshComponent::BuildTextureStreamingDataImpl

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.cpp, строка 94 · function

```
bool UNiagaraStaticMeshComponent::BuildTextureStreamingDataImpl(ETextureStreamingBuildType BuildType,EMaterialQualityLevel::Type QualityLevel,ERHIFeatureLevel::Type FeatureLevel,TSet<FGuid> & DependentResources,bool & bOutSupportsBuildTextureStreamingData)
```

AST · строки 94–103

```
96 Ветка препроцессора — #if WITH_EDITORONLY_DATA // Only rebuild the data in editor
97   Если (NumInstances > 0)
99     Возвращает Super::BuildTextureStreamingDataImpl(BuildType, QualityLevel, FeatureLevel, DependentResources, bOutSupportsBuildTextureStreamingData)
102 Возвращает true
```

<a id="sym-403936"></a>

## UNiagaraStaticMeshComponent::GetStreamingRenderAssetInfo

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.cpp, строка 105 · function

```
void UNiagaraStaticMeshComponent::GetStreamingRenderAssetInfo(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

AST · строки 105–112

```
108 Если (NumInstances > 0 || Bounds.SphereRadius > 0)
110   Возвращает Super::GetStreamingRenderAssetInfo(LevelContext, OutStreamingRenderAssets)
```

<a id="sym-403937"></a>

## UNiagaraStaticMeshComponent::GetMaterialStreamingData

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.cpp, строка 114 · function

```
bool UNiagaraStaticMeshComponent::GetMaterialStreamingData(int32 MaterialIndex,FPrimitiveMaterialInfo & MaterialData) const
```

AST · строки 114–124

```
117 Если (GetStaticMesh())
119   Записывает в MaterialData.Material значение GetMaterial(MaterialIndex)
120   Записывает в MaterialData.UVChannelData значение GetStaticMesh()->GetUVChannelData(MaterialIndex)
121   Записывает в MaterialData.PackedRelativeBox значение PackedRelativeBox_Identity
123 Возвращает MaterialData.IsValid()
```

<a id="sym-403938"></a>

## UNiagaraStaticMeshComponent::CreateStaticMeshSceneProxy

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.cpp, строка 126 · function

```
FPrimitiveSceneProxy * UNiagaraStaticMeshComponent::CreateStaticMeshSceneProxy(Nanite::FMaterialAudit & NaniteMaterials,bool bCreateNanite)
```

AST · строки 126–157

```
128 Вызывает LLM_SCOPE(ELLMTag::InstancedMesh)
130 Если (!ensure(GetWorld()) || !ensure(GetWorld()->Scene))
132   Возвращает nullptr
135 Если (!UseGPUScene(GetWorld()->Scene->GetShaderPlatform()))
137   Возвращает nullptr
140 Если (CheckPSOPrecachingAndBoostPriority() && GetPSOPrecacheProxyCreationStrategy() == EPSOPrecacheProxyCreationStrategy::DelayUntilPSOPrecached)
142   Возвращает nullptr
145 Объявляет — FInstancedStaticMeshSceneProxyDesc Desc;
146 Вызывает GetSceneProxyDesc(Desc)
148 Если (bCreateNanite)
150   Возвращает ::new NiagaraStaticMeshComponentPrivate::FNaniteSceneProxy(NaniteMaterials, Desc)
152 Иначе
155   Возвращает ::new NiagaraStaticMeshComponentPrivate::FMeshSceneProxy(Desc, GetWorld()->GetFeatureLevel())
```

<a id="sym-403939"></a>

## UNiagaraStaticMeshComponent::GetSceneProxyDesc

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.cpp, строка 159 · function

```
void UNiagaraStaticMeshComponent::GetSceneProxyDesc(FInstancedStaticMeshSceneProxyDesc & OutSceneProxyDesc) const
```

AST · строки 159–199

```
161 Объявляет — FInstanceSceneDataBuffers InstanceSceneDataBuffers(bUseCpuOnlyUpdates == false);
163 Объявляет — FInstanceSceneDataBuffers::FAccessTag AccessTag(PointerHash(this));
164 Объявляет — FInstanceSceneDataBuffers::FWriteView ProxyData = InstanceSceneDataBuffers.BeginWriteAccess(AccessTag);
166 Вызывает InstanceSceneDataBuffers.SetPrimitiveLocalToWorld(GetRenderMatrix(), AccessTag)
168 Записывает в ProxyData.NumCustomDataFloats значение NumCustomDataFloats
169 Вызывает ProxyData.InstanceLocalBounds.SetNum(1)
170 Записывает в ProxyData.InstanceLocalBounds[0] значение GetStaticMesh()->GetBounds()
172 Записывает в ProxyData.Flags.bHasPerInstanceCustomData значение ProxyData.NumCustomDataFloats > 0
173 Записывает в ProxyData.Flags.bHasPerInstanceDynamicData значение true
175 Если (bUseCpuOnlyUpdates)
177   Если (PendingCpuUpdateFunction.IsSet())
179     Вызывает PendingCpuUpdateFunction(ProxyData)
181   Иначе
183     Вызывает ProxyData.InstanceToPrimitiveRelative.Empty()
184     Вызывает ProxyData.PrevInstanceToPrimitiveRelative.Empty()
187 Иначе
189   Записывает в ProxyData.NumInstancesGPUOnly значение NumInstances
192 Вызывает InstanceSceneDataBuffers.EndWriteAccess(AccessTag)
193 Вызывает InstanceSceneDataBuffers.ValidateData()
196 Вызывает OutSceneProxyDesc.InitializeFromStaticMeshComponent(this)
197 Записывает в OutSceneProxyDesc.InstanceDataSceneProxy значение MakeShared<FInstanceDataSceneProxy, ESPMode::ThreadSafe>(MoveTemp(InstanceSceneDataBuffers))
198 Записывает в OutSceneProxyDesc.bUseGpuLodSelection значение true
```

<a id="sym-403940"></a>

## UNiagaraStaticMeshComponent::UpdateInstanceCPU

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.cpp, строка 201 · function

```
void UNiagaraStaticMeshComponent::UpdateInstanceCPU(int32 NumRequiredInstances,FCpuInstanceUpdateFunction UpdateFunction)
```

AST · строки 201–208

```
203 Вызывает check(bUseCpuOnlyUpdates == true)
205 Записывает в NumInstances значение NumRequiredInstances
206 Записывает в PendingCpuUpdateFunction значение MoveTemp(UpdateFunction)
207 Вызывает MarkRenderStateDirty()
```

<a id="sym-403941"></a>

## UNiagaraStaticMeshComponent::UpdateInstanceGPU

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.cpp, строка 210 · function

```
void UNiagaraStaticMeshComponent::UpdateInstanceGPU(int32 NumRequiredInstances,FGpuInstanceUpdateFunction UpdateFunction)
```

AST · строки 210–241

```
212 Вызывает check(bUseCpuOnlyUpdates == false)
215 Если (NumInstances < NumRequiredInstances)
217   Записывает в NumInstances значение NumRequiredInstances
218   Вызывает RecreateRenderState_Concurrent()
221 Записывает в NumInstances значение NumRequiredInstances
223 Объявляет — UWorld* World = GetWorld();
224 Если (World && World->Scene)
226   Объявляет — FPrimitiveSceneDesc PrimitiveSceneDesc;
227   Записывает в PrimitiveSceneDesc.SceneProxy значение GetSceneProxy()
228   Если (PrimitiveSceneDesc.SceneProxy)
230     Вызывает World->Scene->UpdatePrimitiveInstancesFromCompute( &PrimitiveSceneDesc, FGPUSceneWriteDelegate::CreateLambda( [UpdateFunction_RT=MoveTemp(UpdateFunction)](FRDGBuilder& GraphBuilder, const FGPUSceneWriteDelegateParams& GpuSceneParams) { UpdateFunction_RT(GraphBuilder, GpuSceneParams); } ) )
```

<a id="sym-403942"></a>

## UNiagaraStaticMeshComponent::UpdateInstanceGPU::__anon8b19b7410102

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.cpp, строка 234 · function

```
UNiagaraStaticMeshComponent::UpdateInstanceGPU::__anon8b19b7410102(FRDGBuilder& GraphBuilder, const FGPUSceneWriteDelegateParams& GpuSceneParams)
```

Лямбда AST · строки 234–236

```
233 Захват лямбды — [UpdateFunction_RT=MoveTemp(UpdateFunction)]
235 Вызывает UpdateFunction_RT(GraphBuilder, GpuSceneParams)
```

<a id="sym-403943"></a>

## UNiagaraStaticMeshComponent::OnComponentDestroyed

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.h, строка 25 · prototype

```
void UNiagaraStaticMeshComponent::OnComponentDestroyed(bool)
```

[Разбор связанной реализации](symbols-0404.md#sym-403930)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-403944"></a>

## UNiagaraStaticMeshComponent::ShouldCreatePhysicsState

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.h, строка 29 · function

```
bool UNiagaraStaticMeshComponent::ShouldCreatePhysicsState() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-403945"></a>

## UNiagaraStaticMeshComponent::IsHLODRelevant

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.h, строка 30 · function

```
bool UNiagaraStaticMeshComponent::IsHLODRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-403946"></a>

## UNiagaraStaticMeshComponent::CreateSceneProxy

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.h, строка 34 · prototype

```
FPrimitiveSceneProxy * UNiagaraStaticMeshComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0404.md#sym-403931)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface
```

<a id="sym-403947"></a>

## UNiagaraStaticMeshComponent::GetRenderMatrix

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.h, строка 35 · prototype

```
FMatrix UNiagaraStaticMeshComponent::GetRenderMatrix() const
```

[Разбор связанной реализации](symbols-0404.md#sym-403932)

<a id="sym-403948"></a>

## UNiagaraStaticMeshComponent::CalcBounds

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.h, строка 36 · prototype

```
FBoxSphereBounds UNiagaraStaticMeshComponent::CalcBounds(const FTransform & BoundTransform) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403933)

<a id="sym-403949"></a>

## UNiagaraStaticMeshComponent::SupportsStaticLighting

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.h, строка 37 · function

```
bool UNiagaraStaticMeshComponent::SupportsStaticLighting() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-403950"></a>

## UNiagaraStaticMeshComponent::GetStreamingBounds

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.h, строка 39 · prototype

```
FBox UNiagaraStaticMeshComponent::GetStreamingBounds() const
```

[Разбор связанной реализации](symbols-0404.md#sym-403934)

<a id="sym-403951"></a>

## UNiagaraStaticMeshComponent::BuildTextureStreamingDataImpl

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.h, строка 41 · prototype

```
bool UNiagaraStaticMeshComponent::BuildTextureStreamingDataImpl(ETextureStreamingBuildType BuildType,EMaterialQualityLevel::Type QualityLevel,ERHIFeatureLevel::Type FeatureLevel,TSet<FGuid> & DependentResources,bool & bOutSupportsBuildTextureStreamingData)
```

[Разбор связанной реализации](symbols-0404.md#sym-403935)

<a id="sym-403952"></a>

## UNiagaraStaticMeshComponent::GetStreamingRenderAssetInfo

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.h, строка 42 · prototype

```
void UNiagaraStaticMeshComponent::GetStreamingRenderAssetInfo(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403936)

<a id="sym-403953"></a>

## UNiagaraStaticMeshComponent::IsNavigationRelevant

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.h, строка 46 · function

```
bool UNiagaraStaticMeshComponent::IsNavigationRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-403954"></a>

## UNiagaraStaticMeshComponent::GetMaterialStreamingData

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.h, строка 50 · prototype

```
bool UNiagaraStaticMeshComponent::GetMaterialStreamingData(int32 MaterialIndex,FPrimitiveMaterialInfo & MaterialData) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403937)

Комментарий исходника

```
~ Begin UStaticMeshComponentInterface
```

<a id="sym-403955"></a>

## UNiagaraStaticMeshComponent::CreateStaticMeshSceneProxy

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.h, строка 51 · prototype

```
FPrimitiveSceneProxy * UNiagaraStaticMeshComponent::CreateStaticMeshSceneProxy(Nanite::FMaterialAudit & NaniteMaterials,bool bCreateNanite)
```

[Разбор связанной реализации](symbols-0404.md#sym-403938)

<a id="sym-403956"></a>

## UNiagaraStaticMeshComponent::GetSceneProxyDesc

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.h, строка 54 · prototype

```
void UNiagaraStaticMeshComponent::GetSceneProxyDesc(FInstancedStaticMeshSceneProxyDesc & OutSceneProxyDesc) const
```

[Разбор связанной реализации](symbols-0404.md#sym-403939)

<a id="sym-403957"></a>

## UNiagaraStaticMeshComponent::UpdateInstanceCPU

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.h, строка 57 · prototype

```
void UNiagaraStaticMeshComponent::UpdateInstanceCPU(int32 NumRequiredInstances,FCpuInstanceUpdateFunction UpdateFunction)
```

[Разбор связанной реализации](symbols-0404.md#sym-403940)

<a id="sym-403958"></a>

## UNiagaraStaticMeshComponent::UpdateInstanceGPU

Plugins/FX/NiagaraNanite/Source/NiagaraNanite/Private/Renderer/NiagaraStaticMeshComponent.h, строка 58 · prototype

```
void UNiagaraStaticMeshComponent::UpdateInstanceGPU(int32 NumRequiredInstances,FGpuInstanceUpdateFunction UpdateFunction)
```

[Разбор связанной реализации](symbols-0404.md#sym-403941)

<a id="sym-403959"></a>

## NiagaraFloatParameterComponentBindingCustomizationPrivate::FFloatAdapter::FFloatAdapter

Plugins/FX/NiagaraNanite/Source/NiagaraNaniteEditor/Private/Customizations/NiagaraParameterComponentBindingCustomization.cpp, строка 13 · function

```
NiagaraFloatParameterComponentBindingCustomizationPrivate::FFloatAdapter::FFloatAdapter(uint8 * ObjectAddress)
```

AST · строки 13–17

```
15 Вызывает check(ObjectAddress != nullptr)
16 Записывает в ParameterBinding значение reinterpret_cast<FNiagaraFloatParameterComponentBinding*>(ObjectAddress)
```

<a id="sym-403960"></a>

## NiagaraFloatParameterComponentBindingCustomizationPrivate::FFloatAdapter::IsSetToParameter

Plugins/FX/NiagaraNanite/Source/NiagaraNaniteEditor/Private/Customizations/NiagaraParameterComponentBindingCustomization.cpp, строка 19 · function

```
bool NiagaraFloatParameterComponentBindingCustomizationPrivate::FFloatAdapter::IsSetToParameter() const
```

Возвращает результат ParameterBinding->ResolvedParameter.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает ParameterBinding->ResolvedParameter.IsValid()
```

<a id="sym-403961"></a>

## NiagaraFloatParameterComponentBindingCustomizationPrivate::FFloatAdapter::AllowConstantValue

Plugins/FX/NiagaraNanite/Source/NiagaraNaniteEditor/Private/Customizations/NiagaraParameterComponentBindingCustomization.cpp, строка 24 · function

```
bool NiagaraFloatParameterComponentBindingCustomizationPrivate::FFloatAdapter::AllowConstantValue() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–27

```
26 Возвращает true
```

<a id="sym-403962"></a>

## NiagaraFloatParameterComponentBindingCustomizationPrivate::FFloatAdapter::GetConstantTypeDef

Plugins/FX/NiagaraNanite/Source/NiagaraNaniteEditor/Private/Customizations/NiagaraParameterComponentBindingCustomization.cpp, строка 29 · function

```
FNiagaraTypeDefinition NiagaraFloatParameterComponentBindingCustomizationPrivate::FFloatAdapter::GetConstantTypeDef() const
```

Возвращает результат ParameterBinding->GetTypeDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает ParameterBinding->GetTypeDef()
```

<a id="sym-403963"></a>

## NiagaraFloatParameterComponentBindingCustomizationPrivate::FFloatAdapter::GetConstantValue

Plugins/FX/NiagaraNanite/Source/NiagaraNaniteEditor/Private/Customizations/NiagaraParameterComponentBindingCustomization.cpp, строка 34 · function

```
TConstArrayView<uint8> NiagaraFloatParameterComponentBindingCustomizationPrivate::FFloatAdapter::GetConstantValue() const
```

AST · строки 34–37

```
36 Возвращает MakeArrayView(reinterpret_cast<uint8*>(&ParameterBinding->DefaultValue), sizeof(ParameterBinding->DefaultValue))
```

<a id="sym-403964"></a>

## NiagaraFloatParameterComponentBindingCustomizationPrivate::FFloatAdapter::SetConstantValue

Plugins/FX/NiagaraNanite/Source/NiagaraNaniteEditor/Private/Customizations/NiagaraParameterComponentBindingCustomization.cpp, строка 39 · function

```
void NiagaraFloatParameterComponentBindingCustomizationPrivate::FFloatAdapter::SetConstantValue(TConstArrayView<uint8> Memory) const
```

AST · строки 39–42

```
41 Вызывает FMemory::Memcpy(&ParameterBinding->DefaultValue, Memory.GetData(), sizeof(ParameterBinding->DefaultValue))
```

<a id="sym-403965"></a>

## NiagaraFloatParameterComponentBindingCustomizationPrivate::FFloatAdapter::GetBoundParameter

Plugins/FX/NiagaraNanite/Source/NiagaraNaniteEditor/Private/Customizations/NiagaraParameterComponentBindingCustomization.cpp, строка 44 · function

```
const FNiagaraVariableBase & NiagaraFloatParameterComponentBindingCustomizationPrivate::FFloatAdapter::GetBoundParameter() const
```

Границы Ctags · строки 44–47

```
46 Возвращает ParameterBinding->DisplayParameter
```

<a id="sym-403966"></a>

## NiagaraFloatParameterComponentBindingCustomizationPrivate::FFloatAdapter::SetBoundParameter

Plugins/FX/NiagaraNanite/Source/NiagaraNaniteEditor/Private/Customizations/NiagaraParameterComponentBindingCustomization.cpp, строка 49 · function

```
void NiagaraFloatParameterComponentBindingCustomizationPrivate::FFloatAdapter::SetBoundParameter(const FInstancedStruct & Parameter)
```

AST · строки 49–65

```
51 Если (Parameter.IsValid())
53   Объявляет — const FNiagaraFloatParameterComponentBinding& BindingData = Parameter.Get<FNiagaraFloatParameterComponentBinding>();
54   Записывает в ParameterBinding->AliasedParameter значение BindingData.AliasedParameter
55   Записывает в ParameterBinding->ResolvedParameter значение BindingData.ResolvedParameter
56   Записывает в ParameterBinding->DisplayParameter значение BindingData.DisplayParameter
57   Записывает в ParameterBinding->Component значение BindingData.Component
59 Иначе
61   Записывает в ParameterBinding->AliasedParameter значение FNiagaraVariableBase()
62   Записывает в ParameterBinding->ResolvedParameter значение FNiagaraVariableBase()
63   Записывает в ParameterBinding->DisplayParameter значение FNiagaraVariableBase()
```

<a id="sym-403967"></a>

## NiagaraFloatParameterComponentBindingCustomizationPrivate::FFloatAdapter::IsSetToDefault

Plugins/FX/NiagaraNanite/Source/NiagaraNaniteEditor/Private/Customizations/NiagaraParameterComponentBindingCustomization.cpp, строка 67 · function

```
bool NiagaraFloatParameterComponentBindingCustomizationPrivate::FFloatAdapter::IsSetToDefault() const
```

AST · строки 67–75

```
69 Объявляет — FNiagaraFloatParameterComponentBinding DefaultValue;
70 Возвращает ParameterBinding->ResolvedParameter == DefaultValue.ResolvedParameter && ParameterBinding->AliasedParameter == DefaultValue.AliasedParameter && ParameterBinding->DisplayParameter == DefaultValue.DisplayParameter && ParameterBinding->DefaultValue == DefaultValue.DefaultValue
```

<a id="sym-403968"></a>

## NiagaraFloatParameterComponentBindingCustomizationPrivate::FFloatAdapter::SetToDefault

Plugins/FX/NiagaraNanite/Source/NiagaraNaniteEditor/Private/Customizations/NiagaraParameterComponentBindingCustomization.cpp, строка 77 · function

```
void NiagaraFloatParameterComponentBindingCustomizationPrivate::FFloatAdapter::SetToDefault()
```

AST · строки 77–84

```
79 Объявляет — FNiagaraFloatParameterComponentBinding DefaultValue;
80 Записывает в ParameterBinding->ResolvedParameter значение DefaultValue.ResolvedParameter
81 Записывает в ParameterBinding->AliasedParameter значение DefaultValue.AliasedParameter
82 Записывает в ParameterBinding->DisplayParameter значение DefaultValue.DisplayParameter
83 Записывает в ParameterBinding->DefaultValue значение DefaultValue.DefaultValue
```

<a id="sym-403969"></a>

## NiagaraFloatParameterComponentBindingCustomizationPrivate::FFloatAdapter::CollectBindings

Plugins/FX/NiagaraNanite/Source/NiagaraNaniteEditor/Private/Customizations/NiagaraParameterComponentBindingCustomization.cpp, строка 86 · function

```
void NiagaraFloatParameterComponentBindingCustomizationPrivate::FFloatAdapter::CollectBindings(const FNiagaraVariableBase & AliasedVariable,const FNiagaraVariableBase & ResolvedVariable,TArray<TPair<FName,FInstancedStruct>> & OutBindings) const
```

AST · строки 86–135

```
88 Объявляет — const FNiagaraTypeDefinition TypeDef = AliasedVariable.GetType();
90 Объявляет — int32 NumFloats = 0;
91 Объявляет — const TCHAR* ComponentNames = nullptr;
92 Если (TypeDef == FNiagaraTypeDefinition::GetFloatDef())
94   Записывает в NumFloats значение 1
96 Иначе
96   Если (TypeDef == FNiagaraTypeDefinition::GetVec2Def())
98     Записывает в NumFloats значение 2
99     Записывает в ComponentNames значение TEXT("XY")
101   Иначе
101     Если (TypeDef == FNiagaraTypeDefinition::GetVec3Def() || TypeDef == FNiagaraTypeDefinition::GetPositionDef())
103       Записывает в NumFloats значение 3
104       Записывает в ComponentNames значение TEXT("XYZ")
106     Иначе
106       Если (TypeDef == FNiagaraTypeDefinition::GetVec4Def() || TypeDef == FNiagaraTypeDefinition::GetQuatDef())
108         Записывает в NumFloats значение 4
109         Записывает в ComponentNames значение TEXT("XYZW")
111       Иначе
111         Если (TypeDef == FNiagaraTypeDefinition::GetColorDef())
113           Записывает в NumFloats значение 4
114           Записывает в ComponentNames значение TEXT("RGBA")
117 Цикл — for (int32 i = 0; i < NumFloats; ++i)
119   Объявляет — TPair<FName, FInstancedStruct>& BindingData = OutBindings.AddDefaulted_GetRef();
120   Записывает в BindingData.Key значение AliasedVariable.GetName()
121   Если (ComponentNames != nullptr)
123     Объявляет — FNameBuilder NameBuilder(BindingData.Key);
124     Вызывает NameBuilder.AppendChar('.')
125     Вызывает NameBuilder.AppendChar(ComponentNames[i])
126     Записывает в BindingData.Key значение FName(NameBuilder.ToString())
129   Объявляет — FNiagaraFloatParameterComponentBinding& Binding = BindingData.Value.InitializeAs<FNiagaraFloatParameterComponentBinding>();
130   Записывает в Binding.AliasedParameter значение AliasedVariable
131   Записывает в Binding.ResolvedParameter значение ResolvedVariable
132   Записывает в Binding.DisplayParameter значение FNiagaraVariableBase(AliasedVariable.GetType(), BindingData.Key)
133   Записывает в Binding.Component значение i
```

<a id="sym-403970"></a>

## NiagaraFloatParameterComponentBindingCustomizationPrivate::FFloatAdapter::GetAllowedTypeDefinitions

Plugins/FX/NiagaraNanite/Source/NiagaraNaniteEditor/Private/Customizations/NiagaraParameterComponentBindingCustomization.cpp, строка 137 · function

```
TConstArrayView<FNiagaraTypeDefinition> NiagaraFloatParameterComponentBindingCustomizationPrivate::FFloatAdapter::GetAllowedTypeDefinitions() const
```

AST · строки 137–150

```
139 Объявляет — static const FNiagaraTypeDefinition AllowedTypes[] = { FNiagaraTypeDefinition::GetFloatDef(), FNiagaraTypeDefinition::GetVec2Def(), FNiagaraTypeDefinition::GetVec3Def(), FNiagaraTypeDefinition::GetVec4Def(), FNiagaraTypeDefinition::GetQuatDef(), FNiagaraTypeDefinition::GetColorDef(), FNiagaraTypeDefinition::GetPositionDef(), };
149 Возвращает MakeArrayView(AllowedTypes)
```

<a id="sym-403971"></a>

## NiagaraFloatParameterComponentBindingCustomizationPrivate::CreateFloatAdapter

Plugins/FX/NiagaraNanite/Source/NiagaraNaniteEditor/Private/Customizations/NiagaraParameterComponentBindingCustomization.cpp, строка 155 · function

```
TUniquePtr<FNiagaraParameterBindingAdapter> NiagaraFloatParameterComponentBindingCustomizationPrivate::CreateFloatAdapter(uint8 * ObjectAddress)
```

AST · строки 155–158

```
157 Возвращает MakeUnique<FFloatAdapter>(ObjectAddress)
```

<a id="sym-403972"></a>

## FNiagaraFloatParameterComponentBindingCustomization::MakeInstance

Plugins/FX/NiagaraNanite/Source/NiagaraNaniteEditor/Private/Customizations/NiagaraParameterComponentBindingCustomization.cpp, строка 161 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraFloatParameterComponentBindingCustomization::MakeInstance()
```

AST · строки 161–164

```
163 Возвращает MakeShared<FNiagaraParameterBindingAdapterCustomization>(&NiagaraFloatParameterComponentBindingCustomizationPrivate::CreateFloatAdapter)
```

<a id="sym-403973"></a>

## FNiagaraFloatParameterComponentBindingCustomization::MakeInstance

Plugins/FX/NiagaraNanite/Source/NiagaraNaniteEditor/Private/Customizations/NiagaraParameterComponentBindingCustomization.h, строка 9 · prototype

```
TSharedRef<IPropertyTypeCustomization> FNiagaraFloatParameterComponentBindingCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0404.md#sym-403972)

<a id="sym-403974"></a>

## FNiagaraNaniteEditorModule::StartupModule

Plugins/FX/NiagaraNanite/Source/NiagaraNaniteEditor/Private/NiagaraNaniteEditorModule.cpp, строка 15 · function

```
void FNiagaraNaniteEditorModule::StartupModule()
```

AST · строки 15–47

```
17 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FNiagaraEditorModule::Get();
18 Вызывает NiagaraEditorModule.RegisterRendererCreationInfo( FNiagaraRendererCreationInfo( UNiagaraNaniteRendererProperties::StaticClass()->GetDisplayNameText(), FText::FromString(UNiagaraNaniteRendererProperties::StaticClass()->GetDescription()), UNiagaraNaniteRendererProperties::StaticClass()->GetClassPathName(), FNiagaraRendererCreationInfo::FRendererFactory::CreateLambda( [](UObject* OuterEmitter) { UNiagaraNaniteRendererProperties* NewRenderer = NewObject<UNiagaraNaniteRendererProperties>(OuterEmitter, NAME_None, RF_Transactional); // we have an empty entry in the constructor. Due to CDO default value propagation being unwanted, we have to keep it in there if (ensure(NewRenderer->Meshes.Num() == 0)) { const UNiagaraEditorSettings* NiagaraEditorSettings = GetDefault<UNiagaraEditorSettings>(); NewRenderer->Meshes.AddDefaulted(); NewRenderer->Meshes[0].Mesh = Cast<UStaticMesh>(NiagaraEditorSettings->DefaultMeshRendererMesh.TryLoad()); } return NewRenderer; } ) ) )
41 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
42 Записывает в NiagaraFloatParameterComponentBindingName значение FNiagaraFloatParameterComponentBinding::StaticStruct()->GetFName()
43 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( NiagaraFloatParameterComponentBindingName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNiagaraFloatParameterComponentBindingCustomization::MakeInstance) )
```

<a id="sym-403975"></a>

## FNiagaraNaniteEditorModule::StartupModule::__anon15f3e3460102

Plugins/FX/NiagaraNanite/Source/NiagaraNaniteEditor/Private/NiagaraNaniteEditorModule.cpp, строка 25 · function

```
FNiagaraNaniteEditorModule::StartupModule::__anon15f3e3460102(UObject* OuterEmitter)
```

Лямбда AST · строки 25–35

```
24 Захват лямбды — []
26 Объявляет — UNiagaraNaniteRendererProperties* NewRenderer = NewObject<UNiagaraNaniteRendererProperties>(OuterEmitter, NAME_None, RF_Transactional);
28 Если (ensure(NewRenderer->Meshes.Num() == 0))
30   Объявляет — const UNiagaraEditorSettings* NiagaraEditorSettings = GetDefault<UNiagaraEditorSettings>();
31   Вызывает NewRenderer->Meshes.AddDefaulted()
32   Записывает в NewRenderer->Meshes[0].Mesh значение Cast<UStaticMesh>(NiagaraEditorSettings->DefaultMeshRendererMesh.TryLoad())
34 Возвращает NewRenderer
```

<a id="sym-403976"></a>

## FNiagaraNaniteEditorModule::ShutdownModule

Plugins/FX/NiagaraNanite/Source/NiagaraNaniteEditor/Private/NiagaraNaniteEditorModule.cpp, строка 49 · function

```
void FNiagaraNaniteEditorModule::ShutdownModule()
```

AST · строки 49–55

```
51 Если (FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
53   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(NiagaraFloatParameterComponentBindingName)
```

<a id="sym-403977"></a>

## FNiagaraNaniteEditorModule::StartupModule

Plugins/FX/NiagaraNanite/Source/NiagaraNaniteEditor/Private/NiagaraNaniteEditorModule.h, строка 13 · prototype

```
void FNiagaraNaniteEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0404.md#sym-403974)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-403978"></a>

## FNiagaraNaniteEditorModule::ShutdownModule

Plugins/FX/NiagaraNanite/Source/NiagaraNaniteEditor/Private/NiagaraNaniteEditorModule.h, строка 14 · prototype

```
void FNiagaraNaniteEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0404.md#sym-403976)

<a id="sym-403979"></a>

## FNiagaraNaniteGPUSceneCS::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/FX/NiagaraNanite/Source/NiagaraNaniteShader/Internal/NiagaraNaniteShaders.h, строка 13 · prototype

```
FNiagaraNaniteGPUSceneCS::DECLARE_EXPORTED_GLOBAL_SHADER(FNiagaraNaniteGPUSceneCS,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-403980"></a>

## FNiagaraNaniteGPUSceneCS::SHADER_USE_PARAMETER_STRUCT

Plugins/FX/NiagaraNanite/Source/NiagaraNaniteShader/Internal/NiagaraNaniteShaders.h, строка 14 · prototype

```
FNiagaraNaniteGPUSceneCS::SHADER_USE_PARAMETER_STRUCT(FNiagaraNaniteGPUSceneCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-403981"></a>

## FNiagaraNaniteGPUSceneCS::ModifyCompilationEnvironment

Plugins/FX/NiagaraNanite/Source/NiagaraNaniteShader/Internal/NiagaraNaniteShaders.h, строка 20 · prototype

```
void FNiagaraNaniteGPUSceneCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0404.md#sym-403987)

<a id="sym-403982"></a>

## IMPLEMENT_MODULE

Plugins/FX/NiagaraNanite/Source/NiagaraNaniteShader/Private/NiagaraNaniteShaderModule.cpp, строка 9 · prototype

```
IMPLEMENT_MODULE(INiagaraNaniteShaderModule,NiagaraNaniteShader)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-403983"></a>

## INiagaraNaniteShaderModule::StartupModule

Plugins/FX/NiagaraNanite/Source/NiagaraNaniteShader/Private/NiagaraNaniteShaderModule.cpp, строка 11 · function

```
void INiagaraNaniteShaderModule::StartupModule()
```

AST · строки 11–16

```
14 Объявляет — FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("NiagaraNanite"))->GetBaseDir(), TEXT("Shaders"));
15 Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/FX/NiagaraNanite"), PluginShaderDir)
```

<a id="sym-403984"></a>

## INiagaraNaniteShaderModule::ShutdownModule

Plugins/FX/NiagaraNanite/Source/NiagaraNaniteShader/Private/NiagaraNaniteShaderModule.cpp, строка 18 · function

```
void INiagaraNaniteShaderModule::ShutdownModule()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-403985"></a>

## INiagaraNaniteShaderModule::StartupModule

Plugins/FX/NiagaraNanite/Source/NiagaraNaniteShader/Private/NiagaraNaniteShaderModule.h, строка 11 · prototype

```
void INiagaraNaniteShaderModule::StartupModule()
```

[Разбор связанной реализации](symbols-0404.md#sym-403983)

<a id="sym-403986"></a>

## INiagaraNaniteShaderModule::ShutdownModule

Plugins/FX/NiagaraNanite/Source/NiagaraNaniteShader/Private/NiagaraNaniteShaderModule.h, строка 12 · prototype

```
void INiagaraNaniteShaderModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0404.md#sym-403984)

<a id="sym-403987"></a>

## FNiagaraNaniteGPUSceneCS::ModifyCompilationEnvironment

Plugins/FX/NiagaraNanite/Source/NiagaraNaniteShader/Private/NiagaraNaniteShaders.cpp, строка 5 · function

```
void FNiagaraNaniteGPUSceneCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 5–12

```
7 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
9 Вызывает OutEnvironment.SetDefine(TEXT("VF_SUPPORTS_PRIMITIVE_SCENE_DATA"), 1)
10 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), ThreadGroupSize)
11 Вызывает OutEnvironment.SetDefine(TEXT("MAX_CUSTOM_FLOAT4S"), MaxCustomFloat4s)
```

<a id="sym-403988"></a>

## FNiagaraPreviewContentModule::StartupModule

Plugins/FX/NiagaraPreviewContent/Source/NiagaraPreviewContent/Private/NiagaraPreviewContent.cpp, строка 7 · function

```
void FNiagaraPreviewContentModule::StartupModule()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-403989"></a>

## FNiagaraPreviewContentModule::ShutdownModule

Plugins/FX/NiagaraPreviewContent/Source/NiagaraPreviewContent/Private/NiagaraPreviewContent.cpp, строка 12 · function

```
void FNiagaraPreviewContentModule::ShutdownModule()
```

AST · строки 12–16

```
13 Пустое тело функции.
```

<a id="sym-403990"></a>

## FNiagaraPreviewContentModule::StartupModule

Plugins/FX/NiagaraPreviewContent/Source/NiagaraPreviewContent/Public/NiagaraPreviewContent.h, строка 12 · prototype

```
void FNiagaraPreviewContentModule::StartupModule()
```

[Разбор связанной реализации](symbols-0404.md#sym-403988)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-403991"></a>

## FNiagaraPreviewContentModule::ShutdownModule

Plugins/FX/NiagaraPreviewContent/Source/NiagaraPreviewContent/Public/NiagaraPreviewContent.h, строка 13 · prototype

```
void FNiagaraPreviewContentModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0404.md#sym-403989)

<a id="sym-403992"></a>

## IMPLEMENT_MODULE

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/NiagaraSimCachingPlugin.cpp, строка 7 · function

```
IMPLEMENT_MODULE(INiagaraSimCachingPlugin,NiagaraSimCaching)
```

Границы Ctags · строки 7–13

```
12 Пустое тело функции.
```

<a id="sym-403993"></a>

## INiagaraSimCachingPlugin::ShutdownModule

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/NiagaraSimCachingPlugin.cpp, строка 15 · function

```
void INiagaraSimCachingPlugin::ShutdownModule()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-403994"></a>

## FMovieSceneNiagaraCacheParams::FMovieSceneNiagaraCacheParams

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheSection.cpp, строка 7 · function

```
FMovieSceneNiagaraCacheParams::FMovieSceneNiagaraCacheParams()
```

AST · строки 7–10

```
7 Инициализирует — : FMovieSceneBaseCacheParams()
9 Записывает в SimCache значение nullptr
```

<a id="sym-403995"></a>

## FMovieSceneNiagaraCacheParams::GetSequenceLength

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheSection.cpp, строка 12 · function

```
float FMovieSceneNiagaraCacheParams::GetSequenceLength() const
```

AST · строки 12–19

```
14 Если (SimCache)
16   Возвращает SimCache->GetDurationSeconds()
18 Возвращает 0.f
```

<a id="sym-403996"></a>

## UMovieSceneNiagaraCacheSection::UMovieSceneNiagaraCacheSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheSection.cpp, строка 21 · function

```
UMovieSceneNiagaraCacheSection::UMovieSceneNiagaraCacheSection()
```

Выполняет присваивание EvalOptions.CompletionMode из EMovieSceneCompletionMode::RestoreState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–24

```
23 Записывает в EvalOptions.CompletionMode значение EMovieSceneCompletionMode::RestoreState
```

<a id="sym-403997"></a>

## UMovieSceneNiagaraCacheSection::PostEditChangeProperty

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheSection.cpp, строка 27 · function

```
void UMovieSceneNiagaraCacheSection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 27–49

```
31 Объявляет — const bool bMatchesParamsMember = !PropertyChangedEvent.MemberProperty || PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UMovieSceneNiagaraCacheSection, Params);
34 Если (bMatchesParamsMember && (!PropertyChangedEvent.Property || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FMovieSceneNiagaraCacheParams, SimCache)))
37   Если (TOptional<TRange<FFrameNumber>> AutoSizeRange = GetAutoSizeRange(); AutoSizeRange.IsSet())
39     Вызывает SetRange(AutoSizeRange.GetValue())
41   Записывает в bCacheOutOfDate значение false
44 Если (bMatchesParamsMember && (!PropertyChangedEvent.Property || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FMovieSceneNiagaraCacheParams, CacheParameters)))
47   Записывает в bCacheOutOfDate значение true
```

<a id="sym-403998"></a>

## UMovieSceneNiagaraCacheSection::UMovieSceneNiagaraCacheSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheSection.cpp, строка 52 · function

```
UMovieSceneNiagaraCacheSection::UMovieSceneNiagaraCacheSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 52–59

```
53 Инициализирует — : Super(ObjectInitializer)
55 Записывает в ParamsPtr значение &Params
56 Ветка препроцессора — #if WITH_EDITOR
57   Вызывает InitializePlayRate()
```

<a id="sym-403999"></a>

## FPreAnimatedNiagaraCacheTokenProducer::CacheExistingState

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTemplate.cpp, строка 23 · function

```
IMovieScenePreAnimatedTokenPtr FPreAnimatedNiagaraCacheTokenProducer::CacheExistingState(UObject & Object) const
```

AST · строки 23–43

```
25 Операция — struct FToken : IMovieScenePreAnimatedToken { explicit FToken(const UNiagaraComponent* InNiagaraComponent) { AgeMode = InNiagaraComponent->GetAgeUpdateMode(); } virtual void RestoreState(UObject& ObjectToRestore, const UE::MovieScene::FRestoreStateParams& Params) override { UNiagaraComponent* NiagaraComponent = CastChecked<UNiagaraComponent>(&ObjectToRestore); NiagaraComponent->SetAgeUpdateMode(AgeMode); NiagaraComponent->SetSimCache(nullptr); } ENiagaraAgeUpdateMode AgeMode; }
42 Возвращает FToken(CastChecked<UNiagaraComponent>(&Object))
```

<a id="sym-404000"></a>

## FPreAnimatedNiagaraCacheTokenProducer::CacheExistingState::FToken::FToken

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTemplate.cpp, строка 27 · function

```
FPreAnimatedNiagaraCacheTokenProducer::CacheExistingState::FToken::FToken(const UNiagaraComponent * InNiagaraComponent)
```

AST · строки 27–30

```
29 Записывает в AgeMode значение InNiagaraComponent->GetAgeUpdateMode()
```

