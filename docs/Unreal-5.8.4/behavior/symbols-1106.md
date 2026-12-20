# Записи 1105001–1106000

[По модулям](README.md) · [Предыдущий том](symbols-1105.md) · [Следующий том](symbols-1107.md)

<a id="sym-1105001"></a>

## FShaderCookerStats::~FShaderCookerStats

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.cpp, строка 332 · function

```
FShaderCookerStats::~FShaderCookerStats()
```

AST · строки 332–335

```
333 Пустое тело функции.
```

<a id="sym-1105002"></a>

## FShaderCookerStatsPage::GetCustomWidget

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.cpp, строка 337 · function

```
TSharedPtr<SWidget> FShaderCookerStatsPage::GetCustomWidget(TWeakPtr<IStatsViewer> InParentStatsViewer)
```

AST · строки 337–360

```
339 Если (!CustomWidget.IsValid())
341   Операция — SAssignNew(CustomWidget, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f) .HAlign(HAlign_Fill) [ SAssignNew(PlatformComboButton, SComboButton) .ContentPadding(3.f) .OnGetMenuContent(this, &FShaderCookerStatsPage::OnGetPlatformButtonMenuContent, InParentStatsViewer) .ButtonContent() [ SNew(STextBlock) .Text(this, &FShaderCookerStatsPage::OnGetPlatformMenuLabel) .ToolTipText(LOCTEXT("Platform_ToolTip", "Platform")) ] ]
359 Возвращает CustomWidget
```

<a id="sym-1105003"></a>

## FShaderCookerStatsPage::OnGetPlatformButtonMenuContent

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.cpp, строка 362 · function

```
TSharedRef<SWidget> FShaderCookerStatsPage::OnGetPlatformButtonMenuContent(TWeakPtr<IStatsViewer> InParentStatsViewer) const
```

AST · строки 362–385

```
364 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
365 Объявляет — FShaderCookerStats& Stats = FShaderCookerStats::Get();
366 Цикл — for (int32 Index = 0; Index < (int32)Stats.NumSets(); ++Index)
368   Объявляет — FString Name = Stats.GetStatSetName(Index);
369   Объявляет — FText MenuText = FText::FromString(Name);
371   Вызывает MenuBuilder.AddMenuEntry( MenuText, MenuText, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(const_cast<FShaderCookerStatsPage*>(this), &FShaderCookerStatsPage::OnPlatformClicked, InParentStatsViewer, Index), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FShaderCookerStatsPage::IsPlatformSetSelected, Index) ), NAME_None, EUserInterfaceActionType::RadioButton )
384 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1105004"></a>

## FShaderCookerStatsPage::OnPlatformClicked

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.cpp, строка 387 · function

```
void FShaderCookerStatsPage::OnPlatformClicked(TWeakPtr<IStatsViewer> InParentStatsViewer,int32 Index)
```

AST · строки 387–395

```
389 Объявляет — bool bChanged = SelectedPlatform != Index;
390 Записывает в SelectedPlatform значение Index
391 Если (bChanged)
393   Вызывает InParentStatsViewer.Pin()->Refresh()
```

<a id="sym-1105005"></a>

## FShaderCookerStatsPage::IsPlatformSetSelected

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.cpp, строка 397 · function

```
bool FShaderCookerStatsPage::IsPlatformSetSelected(int32 Index) const
```

Результат определяет оператор == для левого операнда SelectedPlatform и правого операнда Index.

AST · строки 397–400

```
399 Возвращает SelectedPlatform == Index
```

<a id="sym-1105006"></a>

## FShaderCookerStatsPage::OnGetPlatformMenuLabel

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.cpp, строка 402 · function

```
FText FShaderCookerStatsPage::OnGetPlatformMenuLabel() const
```

AST · строки 402–407

```
404 Объявляет — FString ActiveSetName = FShaderCookerStats::Get().GetStatSetName(SelectedPlatform);
405 Объявляет — FText Text = FText::FromString(ActiveSetName);
406 Возвращает Text
```

<a id="sym-1105007"></a>

## FShaderCookerStatsPage::Generate

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.cpp, строка 409 · function

```
void FShaderCookerStatsPage::Generate(TArray<TWeakObjectPtr<UObject>> & OutObjects) const
```

AST · строки 409–426

```
411 Объявляет — FShaderCookerStats& Stats = FShaderCookerStats::Get();
412 Если ((uint32)SelectedPlatform < Stats.NumSets())
414   Объявляет — const TArray<TWeakObjectPtr<UShaderCookerStats>>& CookStats = Stats.GetShaderCookerStats(SelectedPlatform);
415   Перебор — for(const TWeakObjectPtr<UShaderCookerStats>& Stat : CookStats)
417     Если (Stat.IsValid())
419       Если (0 == ObjectSetIndex || ObjectSetIndex == Stat->CategoryIndex)
421         Вызывает OutObjects.Add(Stat)
```

<a id="sym-1105008"></a>

## FShaderCookerStatsPage::GenerateTotals

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.cpp, строка 428 · function

```
void FShaderCookerStatsPage::GenerateTotals(const TArray<TWeakObjectPtr<UObject>> & InObjects,TMap<FString,FText> & OutTotals) const
```

AST · строки 428–448

```
430 Если (InObjects.Num())
432   Объявляет — UShaderCookerStats* TotalEntry = NewObject<UShaderCookerStats>();
434   Цикл — for( auto It = InObjects.CreateConstIterator(); It; ++It )
436     Объявляет — UShaderCookerStats* StatsEntry = Cast<UShaderCookerStats>( It->Get() );
437     Обновляет TotalEntry->Compiled операцией += с StatsEntry->Compiled
438     Обновляет TotalEntry->Cooked операцией += с StatsEntry->Cooked
439     Обновляет TotalEntry->Permutations операцией += с StatsEntry->Permutations
440     Обновляет TotalEntry->CompileTime операцией += с StatsEntry->CompileTime
443   Вызывает OutTotals.Add( TEXT("Compiled"), FText::AsNumber( TotalEntry->Compiled) )
444   Вызывает OutTotals.Add( TEXT("Cooked"), FText::AsNumber( TotalEntry->Cooked) )
445   Вызывает OutTotals.Add( TEXT("CompileTime"), FText::AsNumber( TotalEntry->CompileTime ))
446   Вызывает OutTotals.Add( TEXT("Permutations"), FText::AsNumber( TotalEntry->Permutations) )
```

<a id="sym-1105009"></a>

## FShaderCookerStatsPage::OnShow

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.cpp, строка 449 · function

```
void FShaderCookerStatsPage::OnShow(TWeakPtr<IStatsViewer> InParentStatsViewer)
```

AST · строки 449–451

```
450 Пустое тело функции.
```

<a id="sym-1105010"></a>

## FShaderCookerStatsPage::OnHide

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.cpp, строка 453 · function

```
void FShaderCookerStatsPage::OnHide()
```

AST · строки 453–455

```
454 Пустое тело функции.
```

<a id="sym-1105011"></a>

## FShaderCookerStatsPage::GetObjectSetCount

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.cpp, строка 457 · function

```
int32 FShaderCookerStatsPage::GetObjectSetCount() const
```

AST · строки 457–460

```
459 Возвращает FShaderCookerStats::Get().NumCategories()
```

<a id="sym-1105012"></a>

## FShaderCookerStatsPage::GetObjectSetName

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.cpp, строка 461 · function

```
FString FShaderCookerStatsPage::GetObjectSetName(int32 InObjectSetIndex) const
```

AST · строки 461–464

```
463 Возвращает FShaderCookerStats::Get().GetCategoryName(InObjectSetIndex)
```

<a id="sym-1105013"></a>

## FShaderCookerStatsPage::GetObjectSetToolTip

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.cpp, строка 465 · function

```
FString FShaderCookerStatsPage::GetObjectSetToolTip(int32 InObjectSetIndex) const
```

Возвращает результат GetObjectSetName с аргументами InObjectSetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 465–468

```
467 Возвращает GetObjectSetName(InObjectSetIndex)
```

<a id="sym-1105014"></a>

## FShaderCookerStatsPage::Get

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.h, строка 20 · prototype

```
FShaderCookerStatsPage & FShaderCookerStatsPage::Get()
```

[Разбор связанной реализации](symbols-1105.md#sym-1104985)

Комментарий исходника

```
Singleton accessor
```

<a id="sym-1105015"></a>

## FShaderCookerStatsPage::Generate

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.h, строка 23 · prototype

```
void FShaderCookerStatsPage::Generate(TArray<TWeakObjectPtr<UObject>> & OutObjects) const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105007)

Комментарий исходника

```
Begin IStatsPage interface
```

<a id="sym-1105016"></a>

## FShaderCookerStatsPage::GenerateTotals

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.h, строка 24 · prototype

```
void FShaderCookerStatsPage::GenerateTotals(const TArray<TWeakObjectPtr<UObject>> & InObjects,TMap<FString,FText> & OutTotals) const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105008)

<a id="sym-1105017"></a>

## FShaderCookerStatsPage::GetCustomWidget

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.h, строка 25 · prototype

```
TSharedPtr<SWidget> FShaderCookerStatsPage::GetCustomWidget(TWeakPtr<class IStatsViewer> InParentStatsViewer)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105002)

<a id="sym-1105018"></a>

## FShaderCookerStatsPage::OnShow

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.h, строка 26 · prototype

```
void FShaderCookerStatsPage::OnShow(TWeakPtr<class IStatsViewer> InParentStatsViewer)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105009)

<a id="sym-1105019"></a>

## FShaderCookerStatsPage::OnHide

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.h, строка 27 · prototype

```
void FShaderCookerStatsPage::OnHide()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105010)

<a id="sym-1105020"></a>

## FShaderCookerStatsPage::GetObjectSetCount

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.h, строка 28 · prototype

```
int32 FShaderCookerStatsPage::GetObjectSetCount() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105011)

<a id="sym-1105021"></a>

## FShaderCookerStatsPage::GetObjectSetName

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.h, строка 29 · prototype

```
FString FShaderCookerStatsPage::GetObjectSetName(int32 InObjectSetIndex) const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105012)

<a id="sym-1105022"></a>

## FShaderCookerStatsPage::GetObjectSetToolTip

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.h, строка 30 · prototype

```
FString FShaderCookerStatsPage::GetObjectSetToolTip(int32 InObjectSetIndex) const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105013)

<a id="sym-1105023"></a>

## FShaderCookerStatsPage::~FShaderCookerStatsPage

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.h, строка 34 · prototype

```
FShaderCookerStatsPage::~FShaderCookerStatsPage()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1105024"></a>

## FShaderCookerStatsPage::OnGetPlatformMenuLabel

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.h, строка 38 · prototype

```
FText FShaderCookerStatsPage::OnGetPlatformMenuLabel() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105006)

Комментарий исходника

```
Generate label for the displayed objects combobox
```

<a id="sym-1105025"></a>

## FShaderCookerStatsPage::OnPlatformClicked

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.h, строка 39 · prototype

```
void FShaderCookerStatsPage::OnPlatformClicked(TWeakPtr<IStatsViewer> InParentStatsViewer,int32 Index)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105004)

<a id="sym-1105026"></a>

## FShaderCookerStatsPage::IsPlatformSetSelected

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.h, строка 40 · prototype

```
bool FShaderCookerStatsPage::IsPlatformSetSelected(int32 Index) const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105005)

<a id="sym-1105027"></a>

## FShaderCookerStatsPage::OnGetPlatformButtonMenuContent

Source/Editor/StatsViewer/Private/StatsPages/ShaderCookerStatsPage.h, строка 41 · prototype

```
TSharedRef<SWidget> FShaderCookerStatsPage::OnGetPlatformButtonMenuContent(TWeakPtr<class IStatsViewer> InParentStatsViewer) const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105003)

<a id="sym-1105028"></a>

## FStaticMeshLightingInfoStatsPage::Get

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.cpp, строка 31 · function

```
FStaticMeshLightingInfoStatsPage & FStaticMeshLightingInfoStatsPage::Get()
```

Границы Ctags · строки 31–39

```
33 Объявляет — static FStaticMeshLightingInfoStatsPage* Instance = NULL;
34 Если ( Instance == NULL )
36   Записывает в Instance значение new FStaticMeshLightingInfoStatsPage
38 Возвращает *Instance
```

<a id="sym-1105029"></a>

## StaticMeshLightingInfoStatsGenerator::StaticMeshLightingInfoStatsGenerator

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.cpp, строка 44 · function

```
StaticMeshLightingInfoStatsGenerator::StaticMeshLightingInfoStatsGenerator(UWorld * InWorld)
```

AST · строки 44–47

```
46 Записывает в World значение InWorld != nullptr ? InWorld : GWorld
```

<a id="sym-1105030"></a>

## StaticMeshLightingInfoStatsGenerator::AddRequiredLevels

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.cpp, строка 54 · function

```
void StaticMeshLightingInfoStatsGenerator::AddRequiredLevels(EStaticMeshLightingInfoObjectSets InObjectSet,UWorld * InWorld,TArray<ULevel * > & OutLevels)
```

AST · строки 54–106

```
56 Выбор ветви — switch (InObjectSet)
58   Ветка StaticMeshLightingInfoObjectSets_CurrentLevel
60     Вызывает check(InWorld)
61     Вызывает OutLevels.AddUnique(InWorld->GetCurrentLevel())
63     Выходит из ближайшего цикла или switch — break;
64   Ветка StaticMeshLightingInfoObjectSets_SelectedLevels
66     Объявляет — TArray<TObjectPtr<class ULevel>>& SelectedLevels = InWorld->GetSelectedLevels();
67     Цикл — for(auto It = SelectedLevels.CreateIterator(); It; ++It)
69       Объявляет — ULevel* Level = *It;
70       Если (Level)
72         Вызывает OutLevels.AddUnique(Level)
76     Если (OutLevels.Num() == 0)
79       Вызывает check(InWorld)
80       Вызывает OutLevels.AddUnique(InWorld->GetCurrentLevel())
83     Выходит из ближайшего цикла или switch — break;
84   Ветка StaticMeshLightingInfoObjectSets_AllLevels
86     Если (InWorld != NULL)
89       Вызывает OutLevels.AddUnique(InWorld->PersistentLevel)
92       Перебор — for (ULevelStreaming* StreamingLevel : InWorld->GetStreamingLevels())
94         Если (StreamingLevel)
96           Если (ULevel* Level = StreamingLevel->GetLoadedLevel())
98             Вызывает OutLevels.AddUnique( Level )
104     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1105031"></a>

## StaticMeshLightingInfoStatsGenerator::AddItem

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.cpp, строка 109 · function

```
void StaticMeshLightingInfoStatsGenerator::AddItem(UStaticMeshComponent * InComponent,AActor * InActor,TArray<TWeakObjectPtr<UObject>> & OutObjects)
```

AST · строки 109–192

```
111 Объявляет — int32 TextureLightMapMemoryUsage;
112 Объявляет — int32 TextureShadowMapMemoryUsage;
113 Объявляет — int32 VertexLightMapMemoryUsage;
114 Объявляет — int32 VertexShadowMapMemoryUsage;
115 Объявляет — int32 StaticLightingResolution;
116 Объявляет — bool bTextureMapping;
117 Объявляет — bool bHasLightmapTexCoords;
119 Если (InComponent != NULL && InComponent->GetEstimatedLightAndShadowMapMemoryUsage( TextureLightMapMemoryUsage, TextureShadowMapMemoryUsage, VertexLightMapMemoryUsage, VertexShadowMapMemoryUsage, StaticLightingResolution, bTextureMapping, bHasLightmapTexCoords) )
128   Объявляет — UStaticMeshLightingInfo* Entry = NewObject<UStaticMeshLightingInfo>();
129   Вызывает Entry->AddToRoot()
130   Вызывает OutObjects.Add(Entry)
132   Записывает в Entry->StaticMeshActor значение InActor
133   Записывает в Entry->StaticMeshComponent значение InComponent
134   Записывает в Entry->StaticMesh значение InComponent->GetStaticMesh()
138   Если (InComponent->LODData.Num())
140     Объявляет — const FMeshMapBuildData* MeshMapBuildData = InComponent->GetMeshMapBuildData(InComponent->LODData[0]);
141     Если (MeshMapBuildData && MeshMapBuildData->LightMap)
143       Объявляет — TArray<UTexture2D*> Textures;
144       Объявляет — FLightMap2D* LightMap2D = MeshMapBuildData->LightMap->GetLightMap2D();
145       Если (LightMap2D)
147         Вызывает LightMap2D->GetReferencedTextures(Textures)
149       Перебор — for (UTexture2D* Texture : Textures)
151         Вызывает Entry->LightmapTextureNames.Add(Texture->GetName())
156   Записывает в Entry->TextureLightMapMemoryUsage значение (float)TextureLightMapMemoryUsage / 1024.0f
157   Записывает в Entry->TextureShadowMapMemoryUsage значение (float)TextureShadowMapMemoryUsage / 1024.0f
158   Записывает в Entry->VertexLightMapMemoryUsage значение (float)VertexLightMapMemoryUsage / 1024.0f
159   Записывает в Entry->VertexShadowMapMemoryUsage значение (float)VertexShadowMapMemoryUsage / 1024.0f
160   Записывает в Entry->StaticLightingResolution значение StaticLightingResolution
161   Записывает в Entry->bTextureMapping значение bTextureMapping
162   Записывает в Entry->bHasLightmapTexCoords значение bHasLightmapTexCoords
164   Вызывает Entry->UpdateNames()
167   Объявляет — TArray<ULightComponent*> LightMapRelevantLights;
168   Объявляет — TArray<ULightComponent*> ShadowMapRelevantLights;
169   Цикл — for (int32 LightIndex = 0; LightIndex < AllLights.Num(); LightIndex++)
171     Объявляет — ULightComponent* Light = AllLights[LightIndex];
173     Если (Light->GetVisibleFlag() && Light->AffectsPrimitive(InComponent))
176       Объявляет — const bool bHasStaticLighting = Light->HasStaticLighting();
177       Если (bHasStaticLighting)
179         Вызывает LightMapRelevantLights.Add(Light)
182       Иначе
182         Если (Light->CastShadows && Light->CastStaticShadows)
184           Вызывает ShadowMapRelevantLights.Add(Light)
189   Записывает в Entry->LightMapLightCount значение LightMapRelevantLights.Num()
190   Записывает в Entry->ShadowMapLightCount значение ShadowMapRelevantLights.Num()
```

<a id="sym-1105032"></a>

## StaticMeshLightingInfoStatsGenerator::Generate

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.cpp, строка 195 · function

```
void StaticMeshLightingInfoStatsGenerator::Generate(EStaticMeshLightingInfoObjectSets InObjectSet,TArray<TWeakObjectPtr<UObject>> & OutObjects)
```

AST · строки 195–236

```
198 Объявляет — TArray<ULevel*> Levels;
201 Цикл — for (TObjectIterator<ULightComponent> LightIt; LightIt; ++LightIt)
203   Объявляет — ULightComponent* const Light = *LightIt;
205   Объявляет — const bool bLightIsInWorld = Light->GetOwner() && !Light->GetOwner()->HasAnyFlags(RF_ClassDefaultObject) && World->ContainsActor(Light->GetOwner());
206   Если (bLightIsInWorld)
208     Если (Light->HasStaticLighting() || Light->HasStaticShadowing())
211       Вызывает AllLights.Add(Light)
215     Вызывает AddRequiredLevels( InObjectSet, World, Levels )
219 Если (Levels.Num() > 0)
222   Цикл — for (TObjectIterator<UStaticMeshComponent> SMCIt; SMCIt; ++SMCIt)
224     Объявляет — AActor* Owner = (*SMCIt)->GetOwner();
225     Если (Owner && !Owner->HasAnyFlags(RF_ClassDefaultObject) )
227       Объявляет — int32 Dummy;
228       Объявляет — ULevel* CheckLevel = Owner->GetLevel();
229       Если ((CheckLevel != NULL) && (Levels.Find(CheckLevel, Dummy)))
231         Вызывает AddItem(*SMCIt, Owner, OutObjects)
```

<a id="sym-1105033"></a>

## FStaticMeshLightingInfoStatsPage::Generate

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.cpp, строка 239 · function

```
void FStaticMeshLightingInfoStatsPage::Generate(TArray<TWeakObjectPtr<UObject>> & OutObjects) const
```

AST · строки 239–243

```
241 Объявляет — StaticMeshLightingInfoStatsGenerator Generator( GetWorld() );
242 Вызывает Generator.Generate((EStaticMeshLightingInfoObjectSets)ObjectSetIndex, OutObjects)
```

<a id="sym-1105034"></a>

## FStaticMeshLightingInfoStatsPage::GenerateTotals

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.cpp, строка 245 · function

```
void FStaticMeshLightingInfoStatsPage::GenerateTotals(const TArray<TWeakObjectPtr<UObject>> & InObjects,TMap<FString,FText> & OutTotals) const
```

AST · строки 245–270

```
247 Если (InObjects.Num())
249   Объявляет — UStaticMeshLightingInfo* TotalEntry = NewObject<UStaticMeshLightingInfo>();
251   Цикл — for( auto It = InObjects.CreateConstIterator(); It; ++It )
253     Объявляет — UStaticMeshLightingInfo* StatsEntry = Cast<UStaticMeshLightingInfo>( It->Get() );
255     Обновляет TotalEntry->LightMapLightCount операцией += с StatsEntry->LightMapLightCount
256     Обновляет TotalEntry->TextureLightMapMemoryUsage операцией += с StatsEntry->TextureLightMapMemoryUsage
257     Обновляет TotalEntry->VertexLightMapMemoryUsage операцией += с StatsEntry->VertexLightMapMemoryUsage
258     Обновляет TotalEntry->ShadowMapLightCount операцией += с StatsEntry->ShadowMapLightCount
259     Обновляет TotalEntry->TextureShadowMapMemoryUsage операцией += с StatsEntry->TextureShadowMapMemoryUsage
260     Обновляет TotalEntry->VertexShadowMapMemoryUsage операцией += с StatsEntry->VertexShadowMapMemoryUsage
263   Вызывает OutTotals.Add( TEXT("LightMapLightCount"), FText::AsNumber( TotalEntry->LightMapLightCount ) )
264   Вызывает OutTotals.Add( TEXT("TextureLightMapMemoryUsage"), FText::AsNumber( TotalEntry->TextureLightMapMemoryUsage ) )
265   Вызывает OutTotals.Add( TEXT("VertexLightMapMemoryUsage"), FText::AsNumber( TotalEntry->VertexLightMapMemoryUsage ) )
266   Вызывает OutTotals.Add( TEXT("ShadowMapLightCount"), FText::AsNumber( TotalEntry->ShadowMapLightCount ) )
267   Вызывает OutTotals.Add( TEXT("TextureShadowMapMemoryUsage"), FText::AsNumber( TotalEntry->TextureShadowMapMemoryUsage ) )
268   Вызывает OutTotals.Add( TEXT("VertexShadowMapMemoryUsage"), FText::AsNumber( TotalEntry->VertexShadowMapMemoryUsage ) )
```

<a id="sym-1105035"></a>

## FStaticMeshLightingInfoStatsPage::GetCustomWidget

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.cpp, строка 272 · function

```
TSharedPtr<SWidget> FStaticMeshLightingInfoStatsPage::GetCustomWidget(TWeakPtr<IStatsViewer> InParentStatsViewer)
```

AST · строки 272–310

```
274 Если ( !CustomWidget.IsValid() )
276   Операция — SAssignNew(CustomWidget, SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f) .HAlign(HAlign_Fill) [ SAssignNew(SwapComboButton, SComboButton) .ContentPadding(3.f) .OnGetMenuContent( this, &FStaticMeshLightingInfoStatsPage::OnGetSwapComboButtonMenuContent, InParentStatsViewer ) .ButtonContent() [ SNew(STextBlock) .Text(LOCTEXT("Swap", "Swap")) .ToolTipText(LOCTEXT("SwapObjectToolTip", "Swap selected objects between Vertex and Texture lighting")) ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f) .HAlign(HAlign_Fill) [ SAssignNew(SetToComboButton, SComboButton) .ContentPadding(3.f) .OnGetMenuContent( this, &FStaticMeshLightingInfoStatsPage::OnGetSetToComboButtonMenuContent, InParentStatsViewer ) .ButtonContent() [ SNew(STextBlock) .Text(LOCTEXT("SetTo", "SetTo")) .ToolTipText(LOCTEXT("SetToToolTip", "Set selected objects to either Vertex or Texture lighting")) ] ]
309 Возвращает CustomWidget
```

<a id="sym-1105036"></a>

## FStaticMeshLightingInfoStatsPage::SwapMappingMethodOnSelectedComponents

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.cpp, строка 312 · function

```
void FStaticMeshLightingInfoStatsPage::SwapMappingMethodOnSelectedComponents(TWeakPtr<IStatsViewer> InParentStatsViewer,int32 InStaticLightingResolution) const
```

AST · строки 312–358

```
314 Если (InParentStatsViewer.IsValid())
316   Объявляет — const FScopedBusyCursor BusyCursor;
319   Объявляет — TArray<UStaticMeshLightingInfo*> SelectedObjects;
320   Объявляет — TSharedPtr<IPropertyTable> PropertyTable = InParentStatsViewer.Pin()->GetPropertyTable();
321   Объявляет — const TSet< TSharedRef<IPropertyTableRow> >& Rows = PropertyTable->GetSelectedRows();
322   Цикл — for(auto RowIt = Rows.CreateConstIterator(); RowIt; ++RowIt)
324     Объявляет — TSharedRef<IPropertyTableRow> Row = *RowIt;
325     Объявляет — UStaticMeshLightingInfo* Entry = Cast<UStaticMeshLightingInfo>( Row->GetDataSource()->AsUObject().Get() );
326     Вызывает SelectedObjects.Add(Entry)
329   Если (SelectedObjects.Num() > 0)
331     Объявляет — const FScopedTransaction Transaction( LOCTEXT("StaticMeshLightingInfoSwap", "DlgStaticMeshLightingInfo:Swap") );
333     Объявляет — bool bNeedsRefresh = false;
334     Цикл — for (int32 CompIdx = 0; CompIdx < SelectedObjects.Num(); CompIdx++)
336       Объявляет — UStaticMeshLightingInfo* Entry = SelectedObjects[CompIdx];
337       Если (Entry->StaticMeshActor.IsValid())
339         Вызывает Entry->StaticMeshActor->Modify()
341       Если ( Entry->StaticMeshComponent.IsValid())
343         Вызывает Entry->StaticMeshComponent->Modify()
344         Вызывает Entry->StaticMeshComponent->SetStaticLightingMapping(!(Entry->bTextureMapping), InStaticLightingResolution)
345         Вызывает Entry->StaticMeshComponent->InvalidateLightingCache()
346         Вызывает Entry->StaticMeshComponent->ReregisterComponent()
349       Записывает в bNeedsRefresh значение true
352     Если (bNeedsRefresh)
354       Вызывает InParentStatsViewer.Pin()->Refresh()
```

<a id="sym-1105037"></a>

## FStaticMeshLightingInfoStatsPage::OnSwapClicked

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.cpp, строка 360 · function

```
void FStaticMeshLightingInfoStatsPage::OnSwapClicked(TWeakPtr<IStatsViewer> InParentStatsViewer,ESwapOptions::Type InSwapOption) const
```

AST · строки 360–375

```
362 Выбор ветви — switch (InSwapOption)
364   Ветка ESwapOptions::Swap
366     Вызывает SwapMappingMethodOnSelectedComponents(InParentStatsViewer, 0)
368     Выходит из ближайшего цикла или switch — break;
369   Ветка ESwapOptions::SwapAskRes
371     Вызывает GetUserSetStaticLightmapResolution(InParentStatsViewer, true)
373     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1105038"></a>

## FStaticMeshLightingInfoStatsPage::OnGetSwapComboButtonMenuContent

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.cpp, строка 377 · function

```
TSharedRef<SWidget> FStaticMeshLightingInfoStatsPage::OnGetSwapComboButtonMenuContent(TWeakPtr<IStatsViewer> InParentStatsViewer) const
```

AST · строки 377–394

```
379 Объявляет — FMenuBuilder MenuBuilder( true, NULL );
381 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Swap", "Swap"), LOCTEXT("SwapToolTip", "Swap between Vertex and Texture"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &FStaticMeshLightingInfoStatsPage::OnSwapClicked, InParentStatsViewer, ESwapOptions::Swap ) ) )
387 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SwapAskRes", "Swap(Res)..."), LOCTEXT("SwapAskResToolTip", "Swap between Vertex and Texture, prompt for Resolution"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &FStaticMeshLightingInfoStatsPage::OnSwapClicked, InParentStatsViewer, ESwapOptions::Swap ) ) )
393 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1105039"></a>

## FStaticMeshLightingInfoStatsPage::SetMappingMethodOnSelectedComponents

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.cpp, строка 396 · function

```
void FStaticMeshLightingInfoStatsPage::SetMappingMethodOnSelectedComponents(TWeakPtr<IStatsViewer> InParentStatsViewer,bool bInTextureMapping,int32 InStaticLightingResolution) const
```

AST · строки 396–442

```
398 Если (InParentStatsViewer.IsValid())
400   Объявляет — const FScopedBusyCursor BusyCursor;
403   Объявляет — TArray<UStaticMeshLightingInfo*> SelectedObjects;
404   Объявляет — TSharedPtr<IPropertyTable> PropertyTable = InParentStatsViewer.Pin()->GetPropertyTable();
405   Объявляет — const TSet< TSharedRef<IPropertyTableRow> >& Rows = PropertyTable->GetSelectedRows();
406   Цикл — for(auto RowIt = Rows.CreateConstIterator(); RowIt; ++RowIt)
408     Объявляет — TSharedRef<IPropertyTableRow> Row = *RowIt;
409     Объявляет — UStaticMeshLightingInfo* Entry = Cast<UStaticMeshLightingInfo>( Row->GetDataSource()->AsUObject().Get() );
410     Вызывает SelectedObjects.Add(Entry)
413   Если (SelectedObjects.Num() > 0)
415     Объявляет — const FScopedTransaction Transaction( LOCTEXT("StaticMeshLightingInfoSet", "DlgStaticMeshLightingInfo:Set") );
417     Объявляет — bool bNeedsRefresh = false;
418     Цикл — for (int32 CompIdx = 0; CompIdx < SelectedObjects.Num(); CompIdx++)
420       Объявляет — UStaticMeshLightingInfo* Entry = SelectedObjects[CompIdx];
421       Если (Entry->StaticMeshActor.IsValid())
423         Вызывает Entry->StaticMeshActor->Modify()
425       Если ( Entry->StaticMeshComponent.IsValid())
427         Вызывает Entry->StaticMeshComponent->Modify()
428         Вызывает Entry->StaticMeshComponent->SetStaticLightingMapping(bInTextureMapping, InStaticLightingResolution)
429         Вызывает Entry->StaticMeshComponent->InvalidateLightingCache()
430         Вызывает Entry->StaticMeshComponent->ReregisterComponent()
433       Записывает в bNeedsRefresh значение true
436     Если (bNeedsRefresh)
438       Вызывает InParentStatsViewer.Pin()->Refresh()
```

<a id="sym-1105040"></a>

## FStaticMeshLightingInfoStatsPage::OnSetToClicked

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.cpp, строка 444 · function

```
void FStaticMeshLightingInfoStatsPage::OnSetToClicked(TWeakPtr<IStatsViewer> InParentStatsViewer,ESetToOptions::Type InSetToOption) const
```

AST · строки 444–464

```
446 Выбор ветви — switch (InSetToOption)
448   Ветка ESetToOptions::Vertex
450     Вызывает SetMappingMethodOnSelectedComponents(InParentStatsViewer, false, 0)
452     Выходит из ближайшего цикла или switch — break;
453   Ветка ESetToOptions::Texture
455     Вызывает SetMappingMethodOnSelectedComponents(InParentStatsViewer, true, 0)
457     Выходит из ближайшего цикла или switch — break;
458   Ветка ESetToOptions::TextureAskRes
460     Вызывает GetUserSetStaticLightmapResolution(InParentStatsViewer, false)
462     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1105041"></a>

## FStaticMeshLightingInfoStatsPage::OnGetSetToComboButtonMenuContent

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.cpp, строка 466 · function

```
TSharedRef<SWidget> FStaticMeshLightingInfoStatsPage::OnGetSetToComboButtonMenuContent(TWeakPtr<IStatsViewer> InParentStatsViewer) const
```

AST · строки 466–489

```
468 Объявляет — FMenuBuilder MenuBuilder( true, NULL );
470 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetToVertexMapping", "Set To Vertex"), LOCTEXT("SetToVertexMappingToolTip", "Set to Vertex"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &FStaticMeshLightingInfoStatsPage::OnSetToClicked, InParentStatsViewer, ESetToOptions::Vertex ) ) )
476 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetToTextureMapping", "Set To Texture"), LOCTEXT("SetToTextureMappingToolTip", "Set to Texture"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &FStaticMeshLightingInfoStatsPage::OnSetToClicked, InParentStatsViewer, ESetToOptions::Vertex ) ) )
482 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetToTextureMappingAskRes", "Set To Texture(Res)..."), LOCTEXT("SetToTextureMappingAskResToolTip", "Set To Texture, prompt for Resolution"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &FStaticMeshLightingInfoStatsPage::OnSetToClicked, InParentStatsViewer, ESetToOptions::TextureAskRes ) ) )
488 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1105042"></a>

## FStaticMeshLightingInfoStatsPage::OnResolutionCommitted

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.cpp, строка 491 · function

```
void FStaticMeshLightingInfoStatsPage::OnResolutionCommitted(const FText & ResolutionText,ETextCommit::Type CommitInfo,TWeakPtr<IStatsViewer> InParentStatsViewer,bool bSwap) const
```

AST · строки 491–523

```
494 Объявляет — int32 NewResolution = INDEX_NONE;
495 Если ( CommitInfo == ETextCommit::OnEnter && !ResolutionText.IsEmpty() && ResolutionText.IsNumeric() )
497   Записывает в NewResolution значение FCString::Atoi( *ResolutionText.ToString() )
498   Если (NewResolution >= 0)
500     Записывает в NewResolution значение FMath::Max(((NewResolution + 3) & ~3),4)
505 Если (ResolutionEntryMenu.IsValid())
507   Вызывает ResolutionEntryMenu.Pin()->Dismiss()
511 Если (NewResolution != INDEX_NONE)
514   Если ( bSwap )
516     Вызывает SwapMappingMethodOnSelectedComponents(InParentStatsViewer, NewResolution)
518   Иначе
520     Вызывает SetMappingMethodOnSelectedComponents(InParentStatsViewer, true, NewResolution)
```

<a id="sym-1105043"></a>

## FStaticMeshLightingInfoStatsPage::GetUserSetStaticLightmapResolution

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.cpp, строка 525 · function

```
void FStaticMeshLightingInfoStatsPage::GetUserSetStaticLightmapResolution(TWeakPtr<IStatsViewer> InParentStatsViewer,bool bSwap) const
```

AST · строки 525–548

```
527 Если (InParentStatsViewer.IsValid())
529   Объявляет — int32 DefaultRes = 0;
530   Вызывает verify(GConfig->GetInt(TEXT("DevOptions.StaticLighting"), TEXT("DefaultStaticMeshLightingRes"), DefaultRes, GLightmassIni))
532   Объявляет — TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label(LOCTEXT("StaticMeshLightingInfo_GetResolutionTitle", "Enter Lightmap Resolution")) .HintText(LOCTEXT("StaticMeshLightingInfo_GetResolutionToolTip", "Will round to power of two")) .DefaultText(FText::AsNumber(DefaultRes)) .OnTextCommitted( FOnTextCommitted::CreateSP( this, &FStaticMeshLightingInfoStatsPage::OnResolutionCommitted, InParentStatsViewer, bSwap ) ) .ClearKeyboardFocusOnCommit( false );
540   Записывает в ResolutionEntryMenu значение FSlateApplication::Get().PushMenu( InParentStatsViewer.Pin().ToSharedRef(), FWidgetPath(), TextEntry, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect( FPopupTransitionEffect::TypeInPopup ) )
```

<a id="sym-1105044"></a>

## FStaticMeshLightingInfoStatsPage::OnEditorNewCurrentLevel

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.cpp, строка 550 · function

```
void FStaticMeshLightingInfoStatsPage::OnEditorNewCurrentLevel(TWeakPtr<IStatsViewer> InParentStatsViewer)
```

AST · строки 550–560

```
552 Если (InParentStatsViewer.IsValid())
554   Объявляет — const int32 ObjSetIndex = InParentStatsViewer.Pin()->GetObjectSetIndex();
555   Если ( ObjSetIndex == StaticMeshLightingInfoObjectSets_CurrentLevel )
557     Вызывает InParentStatsViewer.Pin()->Refresh()
```

<a id="sym-1105045"></a>

## FStaticMeshLightingInfoStatsPage::OnEditorLevelSelected

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.cpp, строка 562 · function

```
void FStaticMeshLightingInfoStatsPage::OnEditorLevelSelected(TWeakPtr<IStatsViewer> InParentStatsViewer)
```

AST · строки 562–572

```
564 Если (InParentStatsViewer.IsValid())
566   Объявляет — const int32 ObjSetIndex = InParentStatsViewer.Pin()->GetObjectSetIndex();
567   Если ( ObjSetIndex == StaticMeshLightingInfoObjectSets_SelectedLevels )
569     Вызывает InParentStatsViewer.Pin()->Refresh()
```

<a id="sym-1105046"></a>

## FStaticMeshLightingInfoStatsPage::OnShow

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.cpp, строка 574 · function

```
void FStaticMeshLightingInfoStatsPage::OnShow(TWeakPtr<IStatsViewer> InParentStatsViewer)
```

AST · строки 574–579

```
577 Вызывает FEditorDelegates::NewCurrentLevel.AddRaw(this, &FStaticMeshLightingInfoStatsPage::OnEditorNewCurrentLevel, InParentStatsViewer)
578 Вызывает GWorld->OnSelectedLevelsChanged().AddSP( this, &FStaticMeshLightingInfoStatsPage::OnEditorLevelSelected, InParentStatsViewer )
```

<a id="sym-1105047"></a>

## FStaticMeshLightingInfoStatsPage::OnHide

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.cpp, строка 581 · function

```
void FStaticMeshLightingInfoStatsPage::OnHide()
```

AST · строки 581–586

```
584 Вызывает GWorld->OnSelectedLevelsChanged().RemoveAll(this)
585 Вызывает FEditorDelegates::NewCurrentLevel.RemoveAll(this)
```

<a id="sym-1105048"></a>

## FStaticMeshLightingInfoStatsPage::Get

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.h, строка 38 · prototype

```
FStaticMeshLightingInfoStatsPage & FStaticMeshLightingInfoStatsPage::Get()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105028)

Комментарий исходника

```
Singleton accessor
```

<a id="sym-1105049"></a>

## FStaticMeshLightingInfoStatsPage::Generate

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.h, строка 41 · prototype

```
void FStaticMeshLightingInfoStatsPage::Generate(TArray<TWeakObjectPtr<UObject>> & OutObjects) const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105033)

Комментарий исходника

```
Begin IStatsPage interface
```

<a id="sym-1105050"></a>

## FStaticMeshLightingInfoStatsPage::GenerateTotals

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.h, строка 42 · prototype

```
void FStaticMeshLightingInfoStatsPage::GenerateTotals(const TArray<TWeakObjectPtr<UObject>> & InObjects,TMap<FString,FText> & OutTotals) const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105034)

<a id="sym-1105051"></a>

## FStaticMeshLightingInfoStatsPage::GetCustomWidget

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.h, строка 43 · prototype

```
TSharedPtr<SWidget> FStaticMeshLightingInfoStatsPage::GetCustomWidget(TWeakPtr<class IStatsViewer> InParentStatsViewer)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105035)

<a id="sym-1105052"></a>

## FStaticMeshLightingInfoStatsPage::OnShow

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.h, строка 44 · prototype

```
void FStaticMeshLightingInfoStatsPage::OnShow(TWeakPtr<class IStatsViewer> InParentStatsViewer)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105046)

<a id="sym-1105053"></a>

## FStaticMeshLightingInfoStatsPage::OnHide

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.h, строка 45 · prototype

```
void FStaticMeshLightingInfoStatsPage::OnHide()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105047)

<a id="sym-1105054"></a>

## FStaticMeshLightingInfoStatsPage::~FStaticMeshLightingInfoStatsPage

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.h, строка 48 · prototype

```
FStaticMeshLightingInfoStatsPage::~FStaticMeshLightingInfoStatsPage()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1105055"></a>

## FStaticMeshLightingInfoStatsPage::OnGetSwapComboButtonMenuContent

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.h, строка 56 · prototype

```
TSharedRef<SWidget> FStaticMeshLightingInfoStatsPage::OnGetSwapComboButtonMenuContent(TWeakPtr<class IStatsViewer> InParentStatsViewer) const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105038)

Комментарий исходника

```
Get the content for the swap combo button menu 
@param	InParentStatsViewer	The parent stats viewer of this page
```

<a id="sym-1105056"></a>

## FStaticMeshLightingInfoStatsPage::OnGetSetToComboButtonMenuContent

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.h, строка 62 · prototype

```
TSharedRef<SWidget> FStaticMeshLightingInfoStatsPage::OnGetSetToComboButtonMenuContent(TWeakPtr<class IStatsViewer> InParentStatsViewer) const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105041)

Комментарий исходника

```
Get the content for the 'set to' combo button menu 
@param	InParentStatsViewer	The parent stats viewer of this page
```

<a id="sym-1105057"></a>

## FStaticMeshLightingInfoStatsPage::OnSwapClicked

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.h, строка 69 · prototype

```
void FStaticMeshLightingInfoStatsPage::OnSwapClicked(TWeakPtr<class IStatsViewer> InParentStatsViewer,ESwapOptions::Type InSwapOption) const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105037)

Комментарий исходника

```
Swap button was clicked 
@param	InParentStatsViewer	The parent stats viewer of this page
@param	InSwapOption		The type to swap to
```

<a id="sym-1105058"></a>

## FStaticMeshLightingInfoStatsPage::OnSetToClicked

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.h, строка 76 · prototype

```
void FStaticMeshLightingInfoStatsPage::OnSetToClicked(TWeakPtr<class IStatsViewer> InParentStatsViewer,ESetToOptions::Type InSetToOption) const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105040)

Комментарий исходника

```
'Set to' button was clicked 
@param	InParentStatsViewer	The parent stats viewer of this page
@param	InSetToOption		The type to set to
```

<a id="sym-1105059"></a>

## FStaticMeshLightingInfoStatsPage::SetMappingMethodOnSelectedComponents

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.h, строка 84 · prototype

```
void FStaticMeshLightingInfoStatsPage::SetMappingMethodOnSelectedComponents(TWeakPtr<class IStatsViewer> InParentStatsViewer,bool bInTextureMapping,int32 InStaticLightingResolution) const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105039)

Комментарий исходника

```
Helper function to set the mapping method on selected components 
@param	InParentStatsViewer			The parent stats viewer of this page
@param	bInTextureMapping			Whether to set to texture mode or not
@param	InStaticLightingResolution	The lightmap resolution to set the selected components to
```

<a id="sym-1105060"></a>

## FStaticMeshLightingInfoStatsPage::SwapMappingMethodOnSelectedComponents

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.h, строка 91 · prototype

```
void FStaticMeshLightingInfoStatsPage::SwapMappingMethodOnSelectedComponents(TWeakPtr<class IStatsViewer> InParentStatsViewer,int32 InStaticLightingResolution) const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105036)

Комментарий исходника

```
Helper function to swap the mapping method on selected components 
@param	InParentStatsViewer			The parent stats viewer of this page
@param	InStaticLightingResolution	The lightmap resolution to set the selected components to
```

<a id="sym-1105061"></a>

## FStaticMeshLightingInfoStatsPage::GetUserSetStaticLightmapResolution

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.h, строка 99 · prototype

```
void FStaticMeshLightingInfoStatsPage::GetUserSetStaticLightmapResolution(TWeakPtr<class IStatsViewer> InParentStatsViewer,bool bSwap) const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105043)

Комментарий исходника

```
Helper function to set static lighting resolution - displays a type-in popup 
that calls back to OnResolutionCommitted when a value is entered
@param	InParentStatsViewer	The parent stats viewer of this page
@param	bSwap				Whether we are swapping or setting the value
```

<a id="sym-1105062"></a>

## FStaticMeshLightingInfoStatsPage::OnResolutionCommitted

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.h, строка 108 · prototype

```
void FStaticMeshLightingInfoStatsPage::OnResolutionCommitted(const FText & ResolutionText,ETextCommit::Type CommitInfo,TWeakPtr<class IStatsViewer> InParentStatsViewer,bool bSwap) const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105042)

Комментарий исходника

```
Helper function to set static lighting resolution 
@param	ResolutionText		The text the user typed in
@param	CommitInfo			The type of commit
@param	InParentStatsViewer	The parent stats viewer of this page
@param	bSwap				Whether we are swapping or setting the value
```

<a id="sym-1105063"></a>

## FStaticMeshLightingInfoStatsPage::OnEditorNewCurrentLevel

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.h, строка 114 · prototype

```
void FStaticMeshLightingInfoStatsPage::OnEditorNewCurrentLevel(TWeakPtr<class IStatsViewer> InParentStatsViewer)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105044)

Комментарий исходника

```
Delegate to allow is to trigger a refresh on new level 
@param	InParentStatsViewer	The parent stats viewer of this page
```

<a id="sym-1105064"></a>

## FStaticMeshLightingInfoStatsPage::OnEditorLevelSelected

Source/Editor/StatsViewer/Private/StatsPages/StaticMeshLightingInfoStatsPage.h, строка 120 · prototype

```
void FStaticMeshLightingInfoStatsPage::OnEditorLevelSelected(TWeakPtr<class IStatsViewer> InParentStatsViewer)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105045)

Комментарий исходника

```
Delegate to allow is to trigger a refresh level selection 
@param	InParentStatsViewer	The parent stats viewer of this page
```

<a id="sym-1105065"></a>

## FTextureStatsPage::Get

Source/Editor/StatsViewer/Private/StatsPages/TextureStatsPage.cpp, строка 23 · function

```
FTextureStatsPage & FTextureStatsPage::Get()
```

Границы Ctags · строки 23–31

```
25 Объявляет — static FTextureStatsPage* Instance = NULL;
26 Если ( Instance == NULL )
28   Записывает в Instance значение new FTextureStatsPage
30 Возвращает *Instance
```

<a id="sym-1105066"></a>

## TextureStatsGenerator::TextureStatsGenerator

Source/Editor/StatsViewer/Private/StatsPages/TextureStatsPage.cpp, строка 36 · function

```
TextureStatsGenerator::TextureStatsGenerator(UWorld * InWorld)
```

AST · строки 36–39

```
38 Записывает в World значение InWorld != nullptr ? InWorld : GWorld
```

<a id="sym-1105067"></a>

## TextureStatsGenerator::GetObjectsForListMode

Source/Editor/StatsViewer/Private/StatsPages/TextureStatsPage.cpp, строка 49 · function

```
void TextureStatsGenerator::GetObjectsForListMode(const ETextureObjectSets InObjectSet,TArray<UObject * > & OutObjectsToSearch)
```

AST · строки 49–97

```
51 Если ( InObjectSet == TextureObjectSet_SelectedActors )
54   Перебор — for( AActor* Actor : FSelectedActorRange(World) )
56     Вызывает OutObjectsToSearch.Add( Actor )
59 Иначе
59   Если ( InObjectSet == TextureObjectSet_SelectedMaterials )
61     Объявляет — TArray<FAssetData> SelectedAssets;
62     Вызывает AssetSelectionUtils::GetSelectedAssets( SelectedAssets )
65     Цикл — for ( auto It = SelectedAssets.CreateConstIterator(); It; ++It )
67       Если ((*It).IsAssetLoaded())
69         Объявляет — UMaterialInterface* Material = Cast<UMaterialInterface>((*It).GetAsset());
70         Если ( Material )
72           Вызывает OutObjectsToSearch.Add( Material )
77   Иначе
77     Если ( InObjectSet == TextureObjectSet_CurrentStreamingLevel )
80       Цикл — for (int32 ActorIdx = 0; ActorIdx < World->GetCurrentLevel()->Actors.Num(); ++ActorIdx )
82         Вызывает OutObjectsToSearch.Add( World->GetCurrentLevel()->Actors[ActorIdx] )
85     Иначе
85       Если ( InObjectSet == TextureObjectSet_AllStreamingLevels )
88         Цикл — for( int32 LevelIdx = 0; LevelIdx < World->GetNumLevels(); ++LevelIdx )
90           Объявляет — const ULevel* CurrentLevel = World->GetLevel( LevelIdx );
91           Цикл — for (int32 ActorIdx = 0; ActorIdx < CurrentLevel->Actors.Num(); ++ActorIdx )
93             Вызывает OutObjectsToSearch.Add( CurrentLevel->Actors[ActorIdx] )
```

<a id="sym-1105068"></a>

## TextureStatsGenerator::IsTextureValidForStats

Source/Editor/StatsViewer/Private/StatsPages/TextureStatsPage.cpp, строка 99 · function

```
bool TextureStatsGenerator::IsTextureValidForStats(const UTexture * Texture)
```

AST · строки 99–118

```
101 Объявляет — const bool bIsValid = Texture && // texture must exist TexturesToIgnore.Find( MakeWeakObjectPtr( Texture ) ) == INDEX_NONE && // texture is not one that should be ignored ( Texture->IsA( UTexture2D::StaticClass() ) || Texture->IsA( UTextureCube::StaticClass() ) );
105 Ветка препроцессора — #if 0 // @todo TextureInfoInUE UTextureCube::GetFace doesn't exist
106   Объявляет — UTextureCube* CubeTex = Cast<UTextureCube>( Texture );
107   Если ( CubeTex )
110     Цикл — for( int32 FaceIdx = 0; FaceIdx < 6; ++FaceIdx )
112       Вызывает TexturesToIgnore.Add( MakeWeakObjectPtr( CubeTex->GetFace( FaceIdx ) ) )
117 Возвращает bIsValid
```

<a id="sym-1105069"></a>

## TextureStatsGenerator::BuildReferencingData

Source/Editor/StatsViewer/Private/StatsPages/TextureStatsPage.cpp, строка 120 · function

```
void TextureStatsGenerator::BuildReferencingData(ETextureObjectSets InObjectSet)
```

AST · строки 120–187

```
123 Если ( InObjectSet != TextureObjectSet_SelectedActors && InObjectSet != TextureObjectSet_SelectedMaterials )
125   Объявляет — TSet<UObject*> BspMats;
127   Цикл — for (int32 Index = 0; Index < World->GetModel()->Surfs.Num(); Index++)
130     Если (World->GetModel()->Surfs[Index].Material != NULL)
132       Вызывает BspMats.Add(World->GetModel()->Surfs[Index].Material)
136   Если (BspMats.Num() > 0)
138     Объявляет — FReferencedAssets* Referencer = new(Referencers) FReferencedAssets(World->GetModel());
141     Записывает в Referencer->AssetList значение BspMats
142     Вызывает ReferenceGraph.Add(World->GetModel(), ObjectPtrWrap(BspMats))
146 Если (World->GetOutermost() == GetTransientPackage())
149   Вызывает IgnorePackages.Remove(GetTransientPackage())
153 Объявляет — const int32 MaxRecursionDepth = 0;
156 Цикл — for (FThreadSafeObjectIterator It; It; ++It)
159   Если ( ShouldSearchForAssets(*It,ObjectPtrDecay(IgnoreClasses), ObjectPtrDecay(IgnorePackages),false) )
161     Вызывает It->Mark(OBJECTMARK_TagExp)
163   Иначе
165     Вызывает It->UnMark(OBJECTMARK_TagExp)
170 Объявляет — TArray< UObject* > ObjectsToSearch;
171 Вызывает GetObjectsForListMode( InObjectSet, ObjectsToSearch )
173 Объявляет — TArray<UObject*> ObjectsToSkip;
175 Цикл — for( int32 ObjIdx = 0; ObjIdx < ObjectsToSearch.Num(); ++ObjIdx )
177   Объявляет — UObject* CurrentObject = ObjectsToSearch[ ObjIdx ];
178   Если ( !ObjectsToSkip.Contains(CurrentObject) )
181     Объявляет — FReferencedAssets* Referencer = new(Referencers) FReferencedAssets(CurrentObject);
184     Вызывает FFindAssetsArchive(CurrentObject,Referencer->AssetList,&ReferenceGraph,MaxRecursionDepth,false,false)
```

<a id="sym-1105070"></a>

## TextureStatsGenerator::GetTexturePath

Source/Editor/StatsViewer/Private/StatsPages/TextureStatsPage.cpp, строка 189 · function

```
FString TextureStatsGenerator::GetTexturePath(const FString & FullyQualifiedPath)
```

AST · строки 189–201

```
191 Объявляет — const int32 Index = FullyQualifiedPath.Find(TEXT(".") );
193 Если (Index == INDEX_NONE)
195   Возвращает TEXT("")
197 Иначе
199   Возвращает FullyQualifiedPath.Left(Index)
```

<a id="sym-1105071"></a>

## TextureStatsGenerator::AddEntry

Source/Editor/StatsViewer/Private/StatsPages/TextureStatsPage.cpp, строка 203 · function

```
void TextureStatsGenerator::AddEntry(const UTexture * InTexture,const AActor * InActorUsingTexture,TArray<TWeakObjectPtr<UObject>> & OutObjects)
```

AST · строки 203–310

```
205 Объявляет — UTextureStats* Entry = NULL;
206 Объявляет — UTextureStats** EntryPtr = EntryMap.Find(InTexture->GetPathName());
207 Если (EntryPtr == NULL)
209   Записывает в Entry значение NewObject<UTextureStats>()
210   Вызывает Entry->AddToRoot()
211   Вызывает OutObjects.Add(Entry)
212   Вызывает EntryMap.Add(InTexture->GetPathName(), Entry)
214   Записывает в Entry->Texture значение MakeWeakObjectPtr(const_cast<UTexture*>(InTexture))
215   Записывает в Entry->Path значение GetTexturePath(InTexture->GetPathName())
216   Записывает в Entry->Group значение (TextureGroup)InTexture->LODGroup
222   Объявляет — const bool bIsCompiling = InTexture->IsCompiling();
224   Если (bIsCompiling)
227     Записывает в Entry->CurrentKB значение -1.0f
228     Записывает в Entry->FullyLoadedKB значение -1.0f
230   Иначе
232     Записывает в Entry->CurrentKB значение InTexture->CalcTextureMemorySizeEnum( TMC_ResidentMips ) / 1024.0f
233     Записывает в Entry->FullyLoadedKB значение InTexture->CalcTextureMemorySizeEnum( TMC_AllMipsBiased ) / 1024.0f
236   Записывает в Entry->CombinedLODBias значение InTexture->GetCachedLODBias()
237   Записывает в Entry->TextureLODBias значение InTexture->LODBias
239   Объявляет — const FTexture* Resource = InTexture->GetResource();
240   Если (Resource)
242     Записывает в Entry->LastTimeRendered значение (float)FMath::Max( FApp::GetLastTime() - Resource->LastRenderTime, 0.0 )
245   Записывает в Entry->Virtual значение bIsCompiling ? TEXT("Unknown") : (InTexture->IsCurrentlyVirtualTextured() ? TEXT("YES") : TEXT("NO"))
247   Объявляет — const UTexture2D* Texture2D = Cast<const UTexture2D>(InTexture);
248   Если ( Texture2D )
250     Записывает в Entry->Format значение Texture2D->GetPixelFormat()
251     Записывает в Entry->Type значение TEXT("2D")
254     Объявляет — const int32 DroppedMips = Texture2D->GetNumMips() - Texture2D->GetNumResidentMips();
255     Записывает в Entry->CurrentDim.X значение Texture2D->GetSizeX() >> DroppedMips
256     Записывает в Entry->CurrentDim.Y значение Texture2D->GetSizeY() >> DroppedMips
259     Записывает в Entry->MaxDim.X значение Texture2D->GetSizeX() >> Entry->CombinedLODBias
260     Записывает в Entry->MaxDim.Y значение Texture2D->GetSizeY() >> Entry->CombinedLODBias
262   Иначе
265     Объявляет — const UTextureCube* TextureCube = Cast<const UTextureCube>(InTexture);
266     Если (TextureCube)
268       Записывает в Entry->Format значение TextureCube->GetPixelFormat()
269       Записывает в Entry->Type значение TEXT("Cube")
271       Ветка препроцессора — #if 0 // @todo TextureInfoInUE UTextureCube::GetFace doesn't exist.
274         Объявляет — UTexture2D* Face = TextureCube->GetFace(0);
275         Объявляет — const int32 DroppedMips = Face->GetNumMips() - Face->ResidentMips;
276         Записывает в Entry->CurrentDim.X значение Face->GetSizeX() >> DroppedMips
277         Записывает в Entry->CurrentDim.Y значение Face->GetSizeY() >> DroppedMips
280         Записывает в Entry->MaxDim.X значение Face->GetSizeX() >> Entry->CombinedLODBias
281         Записывает в Entry->MaxDim.Y значение Face->GetSizeY() >> Entry->CombinedLODBias
282         Ветка препроцессора — #else
284           Записывает в Entry->CurrentDim.X значение TextureCube->GetSizeX() >> Entry->CombinedLODBias
285           Записывает в Entry->CurrentDim.Y значение TextureCube->GetSizeY() >> Entry->CombinedLODBias
288           Записывает в Entry->MaxDim.X значение TextureCube->GetSizeX() >> Entry->CombinedLODBias
289           Записывает в Entry->MaxDim.Y значение TextureCube->GetSizeY() >> Entry->CombinedLODBias
294   Если (bIsCompiling)
297     Записывает в Entry->Type значение TEXT("Compiling...")
300 Иначе
302   Записывает в Entry значение *EntryPtr
305 Если ( InActorUsingTexture != NULL && !Entry->Actors.Contains(InActorUsingTexture) )
307   Вызывает Entry->Actors.Add(MakeWeakObjectPtr(const_cast<AActor*>(InActorUsingTexture)))
308   Операция — Entry->NumUses++
```

<a id="sym-1105072"></a>

## TextureStatsGenerator::Generate

Source/Editor/StatsViewer/Private/StatsPages/TextureStatsPage.cpp, строка 312 · function

```
void TextureStatsGenerator::Generate(TArray<TWeakObjectPtr<UObject>> & OutObjects)
```

AST · строки 312–365

```
314 Цикл — for (int32 RefIndex = 0; RefIndex < Referencers.Num(); RefIndex++)
316   Объявляет — const TSet<UObject*> &AssetList = Referencers[RefIndex].AssetList;
319   Цикл — for(TSet<UObject*>::TConstIterator SetIt(AssetList); SetIt; ++SetIt)
321     Объявляет — const UObject* Asset = *SetIt;
323     Объявляет — const UTexture* CurrentTexture = Cast<const UTexture>(Asset);
325     Если (IsTextureValidForStats(CurrentTexture))
327       Объявляет — AActor* ActorUsingTexture = Cast<AActor>(Referencers[RefIndex].Referencer);
330       Вызывает AddEntry(CurrentTexture, ActorUsingTexture, OutObjects)
333     Объявляет — const UPrimitiveComponent* ReferencedComponent = Cast<const UPrimitiveComponent>(Asset);
334     Если (ReferencedComponent)
337       Объявляет — TArray<UMaterialInterface*> UsedMaterials;
338       Вызывает ReferencedComponent->GetUsedMaterials( UsedMaterials )
339       Цикл — for(int32 MaterialIndex = 0; MaterialIndex < UsedMaterials.Num(); MaterialIndex++)
342         Объявляет — const UMaterialInterface* CurrentMaterial = UsedMaterials[MaterialIndex];
343         Если (CurrentMaterial)
345           Объявляет — TArray<UTexture*> UsedTextures;
347           Вызывает CurrentMaterial->GetUsedTextures(UsedTextures, GetCurrentMaterialQualityLevelChecked())
348           Цикл — for(int32 TextureIndex = 0; TextureIndex < UsedTextures.Num(); TextureIndex++)
350             Объявляет — UTexture* CurrentUsedTexture = UsedTextures[TextureIndex];
352             Если (IsTextureValidForStats(CurrentUsedTexture))
354               Объявляет — AActor* ActorUsingTexture = Cast<AActor>(Referencers[RefIndex].Referencer);
357               Вызывает AddEntry(CurrentUsedTexture, ActorUsingTexture, OutObjects)
```

<a id="sym-1105073"></a>

## FTextureStatsPage::Generate

Source/Editor/StatsViewer/Private/StatsPages/TextureStatsPage.cpp, строка 368 · function

```
void FTextureStatsPage::Generate(TArray<TWeakObjectPtr<UObject>> & OutObjects) const
```

AST · строки 368–374

```
370 Объявляет — TextureStatsGenerator Generator( GetWorld() );
372 Вызывает Generator.BuildReferencingData( (ETextureObjectSets)ObjectSetIndex )
373 Вызывает Generator.Generate( OutObjects )
```

<a id="sym-1105074"></a>

## FTextureStatsPage::GenerateTotals

Source/Editor/StatsViewer/Private/StatsPages/TextureStatsPage.cpp, строка 376 · function

```
void FTextureStatsPage::GenerateTotals(const TArray<TWeakObjectPtr<UObject>> & InObjects,TMap<FString,FText> & OutTotals) const
```

AST · строки 376–402

```
378 Если (InObjects.Num())
380   Объявляет — UTextureStats* TotalEntry = NewObject<UTextureStats>();
382   Цикл — for( auto It = InObjects.CreateConstIterator(); It; ++It )
384     Объявляет — UTextureStats* StatsEntry = Cast<UTextureStats>( It->Get() );
385     Если (StatsEntry->CurrentKB >= 0)
387       Обновляет TotalEntry->CurrentKB операцией += с StatsEntry->CurrentKB
390     Если (StatsEntry->FullyLoadedKB >= 0)
392       Обновляет TotalEntry->FullyLoadedKB операцией += с StatsEntry->FullyLoadedKB
395     Обновляет TotalEntry->NumUses операцией += с StatsEntry->NumUses
398   Вызывает OutTotals.Add( TEXT("CurrentKB"), FText::AsNumber( TotalEntry->CurrentKB ) )
399   Вызывает OutTotals.Add( TEXT("FullyLoadedKB"), FText::AsNumber( TotalEntry->FullyLoadedKB ) )
400   Вызывает OutTotals.Add( TEXT("NumUses"), FText::AsNumber( TotalEntry->NumUses ) )
```

<a id="sym-1105075"></a>

## FTextureStatsPage::OnEditorSelectionChanged

Source/Editor/StatsViewer/Private/StatsPages/TextureStatsPage.cpp, строка 404 · function

```
void FTextureStatsPage::OnEditorSelectionChanged(UObject * NewSelection,TWeakPtr<IStatsViewer> InParentStatsViewer)
```

AST · строки 404–414

```
406 Если (InParentStatsViewer.IsValid())
408   Объявляет — const int32 ObjSetIndex = InParentStatsViewer.Pin()->GetObjectSetIndex();
409   Если ( ObjSetIndex == TextureObjectSet_SelectedActors || ObjSetIndex == TextureObjectSet_SelectedMaterials )
411     Вызывает InParentStatsViewer.Pin()->Refresh()
```

<a id="sym-1105076"></a>

## FTextureStatsPage::OnEditorNewCurrentLevel

Source/Editor/StatsViewer/Private/StatsPages/TextureStatsPage.cpp, строка 416 · function

```
void FTextureStatsPage::OnEditorNewCurrentLevel(TWeakPtr<IStatsViewer> InParentStatsViewer)
```

AST · строки 416–426

```
418 Если (InParentStatsViewer.IsValid())
420   Объявляет — const int32 ObjSetIndex = InParentStatsViewer.Pin()->GetObjectSetIndex();
421   Если ( ObjSetIndex == TextureObjectSet_CurrentStreamingLevel )
423     Вызывает InParentStatsViewer.Pin()->Refresh()
```

<a id="sym-1105077"></a>

## FTextureStatsPage::OnAssetPostCompile

Source/Editor/StatsViewer/Private/StatsPages/TextureStatsPage.cpp, строка 428 · function

```
void FTextureStatsPage::OnAssetPostCompile(const TArray<FAssetCompileData> & CompiledAssets,TWeakPtr<IStatsViewer> InParentStatsViewer)
```

AST · строки 428–451

```
432 Если (FTextureCompilingManager::Get().GetNumRemainingTextures() == 0)
434   Если (InParentStatsViewer.IsValid())
438     Объявляет — const bool bContainsTextures = CompiledAssets.ContainsByPredicate( [](const FAssetCompileData& AssetCompileData) { return Cast<UTexture>(AssetCompileData.Asset.Get()) != nullptr; });
445     Если (bContainsTextures)
447       Вызывает InParentStatsViewer.Pin()->Refresh()
```

<a id="sym-1105078"></a>

## FTextureStatsPage::OnAssetPostCompile::__anonc4941dd10102

Source/Editor/StatsViewer/Private/StatsPages/TextureStatsPage.cpp, строка 441 · function

```
FTextureStatsPage::OnAssetPostCompile::__anonc4941dd10102(const FAssetCompileData& AssetCompileData)
```

Лямбда AST · строки 441–443

```
440 Захват лямбды — []
442 Возвращает Cast<UTexture>(AssetCompileData.Asset.Get()) != nullptr
```

<a id="sym-1105079"></a>

## FTextureStatsPage::OnShow

Source/Editor/StatsViewer/Private/StatsPages/TextureStatsPage.cpp, строка 453 · function

```
void FTextureStatsPage::OnShow(TWeakPtr<IStatsViewer> InParentStatsViewer)
```

AST · строки 453–459

```
456 Вызывает USelection::SelectionChangedEvent.AddRaw(this, &FTextureStatsPage::OnEditorSelectionChanged, InParentStatsViewer)
457 Вызывает FEditorDelegates::NewCurrentLevel.AddRaw(this, &FTextureStatsPage::OnEditorNewCurrentLevel, InParentStatsViewer)
458 Вызывает FAssetCompilingManager::Get().OnAssetPostCompileEvent().AddRaw(this, &FTextureStatsPage::OnAssetPostCompile, InParentStatsViewer)
```

<a id="sym-1105080"></a>

## FTextureStatsPage::OnHide

Source/Editor/StatsViewer/Private/StatsPages/TextureStatsPage.cpp, строка 461 · function

```
void FTextureStatsPage::OnHide()
```

AST · строки 461–467

```
464 Вызывает FAssetCompilingManager::Get().OnAssetPostCompileEvent().RemoveAll(this)
465 Вызывает USelection::SelectionChangedEvent.RemoveAll(this)
466 Вызывает FEditorDelegates::NewCurrentLevel.RemoveAll(this)
```

<a id="sym-1105081"></a>

## FTextureStatsPage::Get

Source/Editor/StatsViewer/Private/StatsPages/TextureStatsPage.h, строка 16 · prototype

```
FTextureStatsPage & FTextureStatsPage::Get()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105065)

Комментарий исходника

```
Singleton accessor
```

<a id="sym-1105082"></a>

## FTextureStatsPage::Generate

Source/Editor/StatsViewer/Private/StatsPages/TextureStatsPage.h, строка 19 · prototype

```
void FTextureStatsPage::Generate(TArray<TWeakObjectPtr<UObject>> & OutObjects) const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105073)

Комментарий исходника

```
Begin IStatsPage interface
```

<a id="sym-1105083"></a>

## FTextureStatsPage::GenerateTotals

Source/Editor/StatsViewer/Private/StatsPages/TextureStatsPage.h, строка 20 · prototype

```
void FTextureStatsPage::GenerateTotals(const TArray<TWeakObjectPtr<UObject>> & InObjects,TMap<FString,FText> & OutTotals) const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105074)

<a id="sym-1105084"></a>

## FTextureStatsPage::OnShow

Source/Editor/StatsViewer/Private/StatsPages/TextureStatsPage.h, строка 21 · prototype

```
void FTextureStatsPage::OnShow(TWeakPtr<class IStatsViewer> InParentStatsViewer)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105079)

<a id="sym-1105085"></a>

## FTextureStatsPage::OnHide

Source/Editor/StatsViewer/Private/StatsPages/TextureStatsPage.h, строка 22 · prototype

```
void FTextureStatsPage::OnHide()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105080)

<a id="sym-1105086"></a>

## FTextureStatsPage::~FTextureStatsPage

Source/Editor/StatsViewer/Private/StatsPages/TextureStatsPage.h, строка 25 · prototype

```
FTextureStatsPage::~FTextureStatsPage()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1105087"></a>

## FTextureStatsPage::OnEditorSelectionChanged

Source/Editor/StatsViewer/Private/StatsPages/TextureStatsPage.h, строка 30 · prototype

```
void FTextureStatsPage::OnEditorSelectionChanged(UObject * NewSelection,TWeakPtr<class IStatsViewer> InParentStatsViewer)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105075)

Комментарий исходника

```
Delegate to trigger a refresh on actor selection
```

<a id="sym-1105088"></a>

## FTextureStatsPage::OnEditorNewCurrentLevel

Source/Editor/StatsViewer/Private/StatsPages/TextureStatsPage.h, строка 33 · prototype

```
void FTextureStatsPage::OnEditorNewCurrentLevel(TWeakPtr<class IStatsViewer> InParentStatsViewer)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105076)

Комментарий исходника

```
Delegate to trigger a refresh on new level
```

<a id="sym-1105089"></a>

## FTextureStatsPage::OnAssetPostCompile

Source/Editor/StatsViewer/Private/StatsPages/TextureStatsPage.h, строка 36 · prototype

```
void FTextureStatsPage::OnAssetPostCompile(const TArray<FAssetCompileData> & CompiledAssets,TWeakPtr<IStatsViewer> InParentStatsViewer)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105077)

Комментарий исходника

```
Delegate to trigger a refresh when a texture finishes compiling
```

<a id="sym-1105090"></a>

## IMPLEMENT_MODULE

Source/Editor/StatsViewer/Private/StatsViewerModule.cpp, строка 19 · prototype

```
IMPLEMENT_MODULE(FStatsViewerModule,StatsViewer)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1105091"></a>

## StatsViewerModuleUtils::RegisterPageInstance

Source/Editor/StatsViewer/Private/StatsViewerModule.cpp, строка 34 · function

```
void StatsViewerModuleUtils::RegisterPageInstance(UWorld & InWorld,int32 PageType,TSharedRef<FStatsPageManager> StatsPageManager)
```

AST · строки 34–39

```
36 Объявляет — TSharedPtr< T > PageInstance = MakeShared< T >();
37 Вызывает PageInstance->SetWorld(InWorld)
38 Вызывает StatsPageManager->RegisterPage(PageType, PageInstance.ToSharedRef())
```

<a id="sym-1105092"></a>

## FStatsViewerModule::StartupModule

Source/Editor/StatsViewer/Private/StatsViewerModule.cpp, строка 42 · function

```
void FStatsViewerModule::StartupModule()
```

AST · строки 42–50

```
44 Вызывает FStatsPageManager::Get().RegisterPage( EStatsPage::CookerStats, MakeShareable(&FCookerStatsPage::Get()) )
45 Вызывает FStatsPageManager::Get().RegisterPage( EStatsPage::LightingBuildInfo, MakeShareable(&FLightingBuildInfoStatsPage::Get()) )
46 Вызывает FStatsPageManager::Get().RegisterPage( EStatsPage::PrimitiveStats, MakeShareable(&FPrimitiveStatsPage::Get()) )
47 Вызывает FStatsPageManager::Get().RegisterPage( EStatsPage::StaticMeshLightingInfo, MakeShareable(&FStaticMeshLightingInfoStatsPage::Get()) )
48 Вызывает FStatsPageManager::Get().RegisterPage( EStatsPage::TextureStats, MakeShareable(&FTextureStatsPage::Get()) )
49 Вызывает FStatsPageManager::Get().RegisterPage( EStatsPage::ShaderCookerStats, MakeShareable(&FShaderCookerStatsPage::Get()) )
```

<a id="sym-1105093"></a>

## FStatsViewerModule::ShutdownModule

Source/Editor/StatsViewer/Private/StatsViewerModule.cpp, строка 52 · function

```
void FStatsViewerModule::ShutdownModule()
```

AST · строки 52–55

```
54 Вызывает FStatsPageManager::Get().UnregisterAllPages()
```

<a id="sym-1105094"></a>

## FStatsViewerModule::CreateStatsViewer

Source/Editor/StatsViewer/Private/StatsViewerModule.cpp, строка 57 · function

```
TSharedRef<IStatsViewer> FStatsViewerModule::CreateStatsViewer() const
```

AST · строки 57–61

```
59 Возвращает SNew( SStatsViewer ) .IsEnabled( FSlateApplication::Get().GetNormalExecutionAttribute() )
```

<a id="sym-1105095"></a>

## FStatsViewerModule::CreateStatsViewer

Source/Editor/StatsViewer/Private/StatsViewerModule.cpp, строка 63 · function

```
TSharedRef<IStatsViewer> FStatsViewerModule::CreateStatsViewer(UWorld & InWorld,uint32 EnabledDefaultPagesMask,const FName & ViewerName) const
```

AST · строки 63–91

```
65 Объявляет — TSharedPtr< FStatsPageManager > StatsPageManager = MakeShared< FStatsPageManager >(ViewerName);
67 Если ((1 << EStatsPage::CookerStats) & EnabledDefaultPagesMask)
69   Вызывает StatsViewerModuleUtils::RegisterPageInstance< FCookerStatsPage >(InWorld, EStatsPage::CookerStats, StatsPageManager.ToSharedRef())
71 Если ((1 << EStatsPage::LightingBuildInfo) & EnabledDefaultPagesMask)
73   Вызывает StatsViewerModuleUtils::RegisterPageInstance< FLightingBuildInfoStatsPage >(InWorld, EStatsPage::LightingBuildInfo, StatsPageManager.ToSharedRef())
75 Если ((1 << EStatsPage::PrimitiveStats) & EnabledDefaultPagesMask)
77   Вызывает StatsViewerModuleUtils::RegisterPageInstance< FPrimitiveStatsPage >(InWorld, EStatsPage::PrimitiveStats, StatsPageManager.ToSharedRef())
79 Если ((1 << EStatsPage::StaticMeshLightingInfo) & EnabledDefaultPagesMask)
81   Вызывает StatsViewerModuleUtils::RegisterPageInstance< FStaticMeshLightingInfoStatsPage >(InWorld, EStatsPage::StaticMeshLightingInfo, StatsPageManager.ToSharedRef())
83 Если ((1 << EStatsPage::TextureStats) & EnabledDefaultPagesMask)
85   Вызывает StatsViewerModuleUtils::RegisterPageInstance< FTextureStatsPage >(InWorld, EStatsPage::TextureStats, StatsPageManager.ToSharedRef())
88 Возвращает SNew(SStatsViewer) .StatsPageManager(StatsPageManager) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute())
```

<a id="sym-1105096"></a>

## FStatsViewerModule::CreateObjectCustomColumn

Source/Editor/StatsViewer/Private/StatsViewerModule.cpp, строка 93 · function

```
TSharedRef<class IPropertyTableCustomColumn> FStatsViewerModule::CreateObjectCustomColumn(const FObjectHyperlinkColumnInitializationOptions & InOptions) const
```

AST · строки 93–96

```
95 Возвращает MakeShareable(new FObjectHyperlinkColumn(InOptions))
```

<a id="sym-1105097"></a>

## FStatsViewerModule::RegisterPage

Source/Editor/StatsViewer/Private/StatsViewerModule.cpp, строка 98 · function

```
void FStatsViewerModule::RegisterPage(TSharedRef<IStatsPage> InPage)
```

AST · строки 98–101

```
100 Вызывает FStatsPageManager::Get().RegisterPage( InPage)
```

<a id="sym-1105098"></a>

## FStatsViewerModule::UnregisterPage

Source/Editor/StatsViewer/Private/StatsViewerModule.cpp, строка 103 · function

```
void FStatsViewerModule::UnregisterPage(TSharedRef<IStatsPage> InPage)
```

AST · строки 103–106

```
105 Вызывает FStatsPageManager::Get().UnregisterPage(InPage)
```

<a id="sym-1105099"></a>

## FStatsViewerModule::GetPage

Source/Editor/StatsViewer/Private/StatsViewerModule.cpp, строка 108 · function

```
TSharedPtr<IStatsPage> FStatsViewerModule::GetPage(EStatsPage::Type InType)
```

AST · строки 108–127

```
110 Выбор ветви — switch( InType )
112   Ветка EStatsPage::CookerStats
113     Возвращает GetPage(CookerStatsPage)
114   Ветка EStatsPage::LightingBuildInfo
115     Возвращает GetPage(LightingBuildInfoPage)
116   Ветка EStatsPage::PrimitiveStats
117     Возвращает GetPage(PrimitiveStatsPage)
118   Ветка EStatsPage::StaticMeshLightingInfo
119     Возвращает GetPage(StaticMeshLightingInfoPage)
120   Ветка EStatsPage::TextureStats
121     Возвращает GetPage(TextureStatsPage)
122   Ветка EStatsPage::ShaderCookerStats
123     Возвращает GetPage(ShaderCookerStatsPage)
124   Ветка default
125     Возвращает NULL
```

<a id="sym-1105100"></a>

## FStatsViewerModule::GetPage

Source/Editor/StatsViewer/Private/StatsViewerModule.cpp, строка 129 · function

```
TSharedPtr<IStatsPage> FStatsViewerModule::GetPage(const FName & InPageName)
```

AST · строки 129–132

```
131 Возвращает FStatsPageManager::Get().GetPage(InPageName)
```

<a id="sym-1105101"></a>

## FStatsViewerModule::Clear

Source/Editor/StatsViewer/Private/StatsViewerModule.cpp, строка 134 · function

```
void FStatsViewerModule::Clear()
```

AST · строки 134–140

```
136 Цикл — for( int32 PageIndex = 0; PageIndex < FStatsPageManager::Get().NumPages(); PageIndex++ )
138   Вызывает FStatsPageManager::Get().GetPageByIndex(PageIndex)->Clear()
```

<a id="sym-1105102"></a>

## StatsViewerUtils::GetActor

Source/Editor/StatsViewer/Private/StatsViewerUtils.cpp, строка 11 · function

```
AActor * StatsViewerUtils::GetActor(const TWeakObjectPtr<UObject> & InObject)
```

AST · строки 11–29

```
13 Объявляет — AActor* Actor = NULL;
14 Если (InObject.IsValid())
17   Записывает в Actor значение Cast<AActor>(InObject.Get())
18   Если (Actor == NULL)
20     Объявляет — UActorComponent* Component = Cast<UActorComponent>(InObject.Get());
21     Если (Component != NULL)
23       Записывает в Actor значение Cast<AActor>(Component->GetOuter())
28 Возвращает Actor
```

<a id="sym-1105103"></a>

## StatsViewerUtils::GetAssetName

Source/Editor/StatsViewer/Private/StatsViewerUtils.cpp, строка 31 · function

```
FText StatsViewerUtils::GetAssetName(const TWeakObjectPtr<UObject> & InObject)
```

AST · строки 31–66

```
33 Объявляет — FString Name = TEXT("");
36 Объявляет — AActor* Actor = GetActor( InObject );
37 Если (Actor)
39   Записывает в Name значение Actor->GetName()
41 Иначе
44   Объявляет — UTexture* Texture = Cast<UTexture>(InObject.Get());
45   Если ( Texture )
47     Объявляет — const FString FullyQualifiedPath = Texture->GetPathName();
48     Объявляет — const int32 Index = Texture->GetPathName().Find(TEXT("."));
50     Если (Index == INDEX_NONE)
52       Записывает в Name значение FullyQualifiedPath
54     Иначе
56       Записывает в Name значение FullyQualifiedPath.Right(FullyQualifiedPath.Len() - Index - 1)
59   Иначе
61     Записывает в Name значение InObject->GetName()
65 Возвращает FText::FromString( Name )
```

<a id="sym-1105104"></a>

## IStatsPage::Clear

Source/Editor/StatsViewer/Public/IStatsPage.h, строка 38 · function

```
void IStatsPage::Clear()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1105105"></a>

## IStatsPage::AddEntry

Source/Editor/StatsViewer/Public/IStatsPage.h, строка 45 · function

```
void IStatsPage::AddEntry(UObject * InEntry)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1105106"></a>

## IStatsPage::Show

Source/Editor/StatsViewer/Public/IStatsPage.h, строка 51 · prototype

```
void IStatsPage::Show(bool bShow=true)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1105107"></a>

## IStatsPage::IsShowPending

Source/Editor/StatsViewer/Public/IStatsPage.h, строка 54 · prototype

```
bool IStatsPage::IsShowPending() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1105108"></a>

## IStatsPage::Refresh

Source/Editor/StatsViewer/Public/IStatsPage.h, строка 60 · prototype

```
void IStatsPage::Refresh(bool bRefresh=true)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1105109"></a>

## IStatsPage::IsRefreshPending

Source/Editor/StatsViewer/Public/IStatsPage.h, строка 63 · prototype

```
bool IStatsPage::IsRefreshPending() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1105110"></a>

## IStatsPage::GetName

Source/Editor/StatsViewer/Public/IStatsPage.h, строка 66 · prototype

```
FName IStatsPage::GetName() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1105111"></a>

## IStatsPage::GetDisplayName

Source/Editor/StatsViewer/Public/IStatsPage.h, строка 69 · prototype

```
const FText IStatsPage::GetDisplayName() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1105112"></a>

## IStatsPage::GetToolTip

Source/Editor/StatsViewer/Public/IStatsPage.h, строка 72 · prototype

```
const FText IStatsPage::GetToolTip() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1105113"></a>

## IStatsPage::GetObjectSetCount

Source/Editor/StatsViewer/Public/IStatsPage.h, строка 75 · prototype

```
int32 IStatsPage::GetObjectSetCount() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1105114"></a>

## IStatsPage::GetObjectSetName

Source/Editor/StatsViewer/Public/IStatsPage.h, строка 81 · prototype

```
FString IStatsPage::GetObjectSetName(int32 InObjectSetIndex) const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1105115"></a>

## IStatsPage::GetObjectSetToolTip

Source/Editor/StatsViewer/Public/IStatsPage.h, строка 87 · prototype

```
FString IStatsPage::GetObjectSetToolTip(int32 InObjectSetIndex) const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1105116"></a>

## IStatsPage::GetEntryClass

Source/Editor/StatsViewer/Public/IStatsPage.h, строка 93 · prototype

```
UClass * IStatsPage::GetEntryClass() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1105117"></a>

## IStatsPage::Generate

Source/Editor/StatsViewer/Public/IStatsPage.h, строка 100 · prototype

```
void IStatsPage::Generate(TArray<TWeakObjectPtr<UObject>> & OutObjects) const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1105118"></a>

## IStatsPage::GenerateTotals

Source/Editor/StatsViewer/Public/IStatsPage.h, строка 108 · prototype

```
void IStatsPage::GenerateTotals(const TArray<TWeakObjectPtr<UObject>> & InObjects,TMap<FString,FText> & OutTotals) const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1105119"></a>

## IStatsPage::GetCustomFilter

Source/Editor/StatsViewer/Public/IStatsPage.h, строка 114 · prototype

```
TSharedPtr<SWidget> IStatsPage::GetCustomFilter(TWeakPtr<class IStatsViewer> InParentStatsViewer)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1105120"></a>

## IStatsPage::GetCustomWidget

Source/Editor/StatsViewer/Public/IStatsPage.h, строка 120 · prototype

```
TSharedPtr<SWidget> IStatsPage::GetCustomWidget(TWeakPtr<class IStatsViewer> InParentStatsViewer)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1105121"></a>

## IStatsPage::OnShow

Source/Editor/StatsViewer/Public/IStatsPage.h, строка 126 · function

```
void IStatsPage::OnShow(TWeakPtr<class IStatsViewer> InParentStatsViewer)
```

AST · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-1105122"></a>

## IStatsPage::OnHide

Source/Editor/StatsViewer/Public/IStatsPage.h, строка 129 · function

```
void IStatsPage::OnHide()
```

AST · строки 129–129

```
129 Пустое тело функции.
```

<a id="sym-1105123"></a>

## IStatsPage::SetSelectedObjectSet

Source/Editor/StatsViewer/Public/IStatsPage.h, строка 135 · prototype

```
void IStatsPage::SetSelectedObjectSet(int32 InObjectSetIndex)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1105124"></a>

## IStatsPage::GetSelectedObjectSet

Source/Editor/StatsViewer/Public/IStatsPage.h, строка 138 · prototype

```
int32 IStatsPage::GetSelectedObjectSet() const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1105125"></a>

## IStatsPage::GetCustomColumns

Source/Editor/StatsViewer/Public/IStatsPage.h, строка 144 · prototype

```
void IStatsPage::GetCustomColumns(TArray<TSharedRef<class IPropertyTableCustomColumn>> & OutCustomColumns) const
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1105126"></a>

## IStatsPage::SetWorld

Source/Editor/StatsViewer/Public/IStatsPage.h, строка 150 · prototype

```
void IStatsPage::SetWorld(UWorld & InWorld)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1105127"></a>

## IStatsPage::GetWorld

Source/Editor/StatsViewer/Public/IStatsPage.h, строка 153 · prototype

```
UWorld * IStatsPage::GetWorld() const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1105128"></a>

## IStatsViewer::Refresh

Source/Editor/StatsViewer/Public/IStatsViewer.h, строка 18 · prototype

```
void IStatsViewer::Refresh()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1105129"></a>

## IStatsViewer::GetPropertyTable

Source/Editor/StatsViewer/Public/IStatsViewer.h, строка 21 · prototype

```
TSharedPtr<class IPropertyTable> IStatsViewer::GetPropertyTable()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1105130"></a>

## IStatsViewer::GetObjectSetIndex

Source/Editor/StatsViewer/Public/IStatsViewer.h, строка 24 · prototype

```
int32 IStatsViewer::GetObjectSetIndex() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1105131"></a>

## IStatsViewer::SwitchAndFilterPage

Source/Editor/StatsViewer/Public/IStatsViewer.h, строка 26 · prototype

```
void IStatsViewer::SwitchAndFilterPage(int32 Table,const FString & FilterValue,const FString & FilterProperty)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1105132"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/StatsViewer/Public/ObjectHyperlinkColumnInitializationOptions.h, строка 8 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(TSharedRef<class SWidget>,FOnGenerateWidget,const FText &,const TWeakObjectPtr<UObject> &)
```

Явное объявление · строки 8–8

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<class SWidget>,FOnGenerateWidget,const FText &,const TWeakObjectPtr<UObject> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1105133"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/StatsViewer/Public/ObjectHyperlinkColumnInitializationOptions.h, строка 11 · prototype

```
DECLARE_DELEGATE_OneParam(FOnObjectHyperlinkClicked,const TWeakObjectPtr<UObject> &)
```

Явное объявление · строки 11–11

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnObjectHyperlinkClicked,const TWeakObjectPtr<UObject> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1105134"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/StatsViewer/Public/ObjectHyperlinkColumnInitializationOptions.h, строка 14 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnIsClassSupported,const UClass *)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnIsClassSupported,const UClass *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1105135"></a>

## FStatsCellPresenter::RequiresDropDown

Source/Editor/StatsViewer/Public/StatsCellPresenter.h, строка 16 · function

```
bool FStatsCellPresenter::RequiresDropDown()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–19

```
18 Возвращает false
```

<a id="sym-1105136"></a>

## FStatsCellPresenter::ConstructEditModeCellWidget

Source/Editor/StatsViewer/Public/StatsCellPresenter.h, строка 21 · function

```
TSharedRef<class SWidget> FStatsCellPresenter::ConstructEditModeCellWidget()
```

Возвращает результат ConstructDisplayWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает ConstructDisplayWidget()
```

<a id="sym-1105137"></a>

## FStatsCellPresenter::ConstructEditModeDropDownWidget

Source/Editor/StatsViewer/Public/StatsCellPresenter.h, строка 26 · function

```
TSharedRef<class SWidget> FStatsCellPresenter::ConstructEditModeDropDownWidget()
```

AST · строки 26–29

```
28 Возвращает SNullWidget::NullWidget
```

<a id="sym-1105138"></a>

## FStatsCellPresenter::WidgetToFocusOnEdit

Source/Editor/StatsViewer/Public/StatsCellPresenter.h, строка 31 · function

```
TSharedRef<class SWidget> FStatsCellPresenter::WidgetToFocusOnEdit()
```

AST · строки 31–34

```
33 Возвращает SNullWidget::NullWidget
```

<a id="sym-1105139"></a>

## FStatsCellPresenter::HasReadOnlyEditMode

Source/Editor/StatsViewer/Public/StatsCellPresenter.h, строка 36 · function

```
bool FStatsCellPresenter::HasReadOnlyEditMode()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–39

```
38 Возвращает true
```

<a id="sym-1105140"></a>

## FStatsCellPresenter::GetValueAsString

Source/Editor/StatsViewer/Public/StatsCellPresenter.h, строка 41 · function

```
FString FStatsCellPresenter::GetValueAsString()
```

Возвращает результат Text.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает Text.ToString()
```

<a id="sym-1105141"></a>

## FStatsCellPresenter::GetValueAsText

Source/Editor/StatsViewer/Public/StatsCellPresenter.h, строка 46 · function

```
FText FStatsCellPresenter::GetValueAsText()
```

AST · строки 46–49

```
48 Возвращает Text
```

<a id="sym-1105142"></a>

## FStatsPage::FStatsPage

Source/Editor/StatsViewer/Public/StatsPage.h, строка 23 · function

```
FStatsPage::FStatsPage()
```

AST · строки 23–32

```
25 Объявляет — FString EnumName = Entry::StaticClass()->GetName();
26 Обновляет EnumName операцией += с TEXT(".")
27 Обновляет EnumName операцией += с Entry::StaticClass()->GetMetaData( TEXT("ObjectSetType") )
28 Записывает в ObjectSetEnum значение FindObject<UEnum>( nullptr, *EnumName )
29 Записывает в bRefresh значение false
30 Записывает в bShow значение false
31 Записывает в ObjectSetIndex значение 0
```

<a id="sym-1105143"></a>

## FStatsPage::~FStatsPage

Source/Editor/StatsViewer/Public/StatsPage.h, строка 34 · prototype

```
FStatsPage::~FStatsPage()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1105144"></a>

## FStatsPage::Show

Source/Editor/StatsViewer/Public/StatsPage.h, строка 37 · function

```
void FStatsPage::Show(bool bInShow=true)
```

Выполняет присваивание bShow из bInShow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–40

```
39 Записывает в bShow значение bInShow
```

<a id="sym-1105145"></a>

## FStatsPage::IsShowPending

Source/Editor/StatsViewer/Public/StatsPage.h, строка 42 · function

```
bool FStatsPage::IsShowPending() const
```

AST · строки 42–45

```
44 Возвращает bShow
```

<a id="sym-1105146"></a>

## FStatsPage::Refresh

Source/Editor/StatsViewer/Public/StatsPage.h, строка 47 · function

```
void FStatsPage::Refresh(bool bInRefresh=true)
```

Выполняет присваивание bRefresh из bInRefresh. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–50

```
49 Записывает в bRefresh значение bInRefresh
```

<a id="sym-1105147"></a>

## FStatsPage::IsRefreshPending

Source/Editor/StatsViewer/Public/StatsPage.h, строка 52 · function

```
bool FStatsPage::IsRefreshPending() const
```

AST · строки 52–55

```
54 Возвращает bRefresh
```

<a id="sym-1105148"></a>

## FStatsPage::GetName

Source/Editor/StatsViewer/Public/StatsPage.h, строка 57 · function

```
FName FStatsPage::GetName() const
```

AST · строки 57–60

```
59 Возвращает Entry::StaticClass()->GetFName()
```

<a id="sym-1105149"></a>

## FStatsPage::GetDisplayName

Source/Editor/StatsViewer/Public/StatsPage.h, строка 62 · function

```
const FText FStatsPage::GetDisplayName() const
```

AST · строки 62–65

```
64 Возвращает Entry::StaticClass()->GetDisplayNameText()
```

<a id="sym-1105150"></a>

## FStatsPage::GetToolTip

Source/Editor/StatsViewer/Public/StatsPage.h, строка 67 · function

```
const FText FStatsPage::GetToolTip() const
```

AST · строки 67–70

```
69 Возвращает Entry::StaticClass()->GetToolTipText()
```

<a id="sym-1105151"></a>

## FStatsPage::GetObjectSetCount

Source/Editor/StatsViewer/Public/StatsPage.h, строка 72 · function

```
int32 FStatsPage::GetObjectSetCount() const
```

AST · строки 72–79

```
74 Если (ObjectSetEnum != nullptr)
76   Возвращает ObjectSetEnum->NumEnums() - 1
78 Возвращает 1
```

<a id="sym-1105152"></a>

## FStatsPage::GetObjectSetName

Source/Editor/StatsViewer/Public/StatsPage.h, строка 81 · function

```
FString FStatsPage::GetObjectSetName(int32 InObjectSetIndex) const
```

AST · строки 81–91

```
83 Если (ObjectSetEnum != nullptr)
85   Возвращает ObjectSetEnum->GetDisplayNameTextByIndex( InObjectSetIndex ).ToString()
89 Объявляет — static FString EmptyString;
90 Возвращает EmptyString
```

<a id="sym-1105153"></a>

## FStatsPage::GetObjectSetToolTip

Source/Editor/StatsViewer/Public/StatsPage.h, строка 93 · function

```
FString FStatsPage::GetObjectSetToolTip(int32 InObjectSetIndex) const
```

AST · строки 93–103

```
95 Если (ObjectSetEnum != nullptr)
97   Возвращает ObjectSetEnum->GetToolTipTextByIndex( InObjectSetIndex ).ToString()
101 Объявляет — static FString EmptyString;
102 Возвращает EmptyString
```

<a id="sym-1105154"></a>

## FStatsPage::GetEntryClass

Source/Editor/StatsViewer/Public/StatsPage.h, строка 105 · function

```
UClass * FStatsPage::GetEntryClass() const
```

Возвращает результат Entry::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает Entry::StaticClass()
```

<a id="sym-1105155"></a>

## FStatsPage::GetCustomFilter

Source/Editor/StatsViewer/Public/StatsPage.h, строка 110 · function

```
TSharedPtr<SWidget> FStatsPage::GetCustomFilter(TWeakPtr<class IStatsViewer> InParentStatsViewer)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 110–113

```
112 Возвращает nullptr
```

<a id="sym-1105156"></a>

## FStatsPage::GetCustomWidget

Source/Editor/StatsViewer/Public/StatsPage.h, строка 115 · function

```
TSharedPtr<SWidget> FStatsPage::GetCustomWidget(TWeakPtr<class IStatsViewer> InParentStatsViewer)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 115–118

```
117 Возвращает nullptr
```

<a id="sym-1105157"></a>

## FStatsPage::SetSelectedObjectSet

Source/Editor/StatsViewer/Public/StatsPage.h, строка 120 · function

```
void FStatsPage::SetSelectedObjectSet(int32 InObjectSetIndex)
```

Выполняет присваивание ObjectSetIndex из InObjectSetIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 120–123

```
122 Записывает в ObjectSetIndex значение InObjectSetIndex
```

<a id="sym-1105158"></a>

## FStatsPage::GetSelectedObjectSet

Source/Editor/StatsViewer/Public/StatsPage.h, строка 125 · function

```
int32 FStatsPage::GetSelectedObjectSet() const
```

AST · строки 125–128

```
127 Возвращает ObjectSetIndex
```

<a id="sym-1105159"></a>

## FStatsPage::GetCustomColumns

Source/Editor/StatsViewer/Public/StatsPage.h, строка 130 · function

```
void FStatsPage::GetCustomColumns(TArray<TSharedRef<class IPropertyTableCustomColumn>> & OutCustomColumns) const
```

AST · строки 130–132

```
131 Пустое тело функции.
```

<a id="sym-1105160"></a>

## FStatsPage::SetWorld

Source/Editor/StatsViewer/Public/StatsPage.h, строка 134 · function

```
void FStatsPage::SetWorld(UWorld & InWorld)
```

AST · строки 134–137

```
136 Записывает в StatsWorld значение MakeWeakObjectPtr<UWorld>( &InWorld )
```

<a id="sym-1105161"></a>

## FStatsPage::GetWorld

Source/Editor/StatsViewer/Public/StatsPage.h, строка 139 · prototype

```
UWorld * FStatsPage::GetWorld() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105162)

<a id="sym-1105162"></a>

## FStatsPage::GetWorld

Source/Editor/StatsViewer/Public/StatsPage.h, строка 164 · function

```
UWorld * FStatsPage::GetWorld() const
```

AST · строки 164–190

```
166 Объявляет — UWorld* World = GWorld;
168 Если ( StatsWorld.IsValid() )
170   Записывает в World значение StatsWorld.Get()
172 Иначе
172   Если (GEditor && (GEditor->bIsSimulatingInEditor || GEditor->PlayWorld))
174     Если (GEditor->PlayWorld)
176       Записывает в World значение GEditor->PlayWorld
178     Иначе
180       Объявляет — FWorldContext* WorldContext = GEngine->GetWorldContextFromPIEInstance(0);
181       Объявляет — UWorld* SIEWorld = WorldContext ? WorldContext->World() : nullptr;
182       Если (SIEWorld)
184         Записывает в World значение SIEWorld
189 Возвращает World
```

<a id="sym-1105163"></a>

## FStatsViewerModule::StartupModule

Source/Editor/StatsViewer/Public/StatsViewerModule.h, строка 30 · prototype

```
void FStatsViewerModule::StartupModule()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105092)

Комментарий исходника

```
Begin IModuleInterface interface
```

<a id="sym-1105164"></a>

## FStatsViewerModule::ShutdownModule

Source/Editor/StatsViewer/Public/StatsViewerModule.h, строка 31 · prototype

```
void FStatsViewerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105093)

<a id="sym-1105165"></a>

## FStatsViewerModule::CreateStatsViewer

Source/Editor/StatsViewer/Public/StatsViewerModule.h, строка 39 · prototype

```
TSharedRef<IStatsViewer> FStatsViewerModule::CreateStatsViewer() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105094)

Комментарий исходника

```
Creates a stats viewer widget

@return	New stats viewer widget
```

<a id="sym-1105166"></a>

## FStatsViewerModule::CreateStatsViewer

Source/Editor/StatsViewer/Public/StatsViewerModule.h, строка 50 · prototype

```
TSharedRef<IStatsViewer> FStatsViewerModule::CreateStatsViewer(UWorld & InWorld,uint32 EnabledDefaultPagesMask,const FName & ViewerName) const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105095)

Комментарий исходника

```
Creates a customized stats viewer widget.

@param InWorld					Use this world (instead of default one) for all statistics
@param EnabledDefaultPagesMask	The default pages that will be available for this stats viewer
@param ViewerName				A unique name for this stats viewer (used as a configuration settings key)

@return	New stats viewer widget
```

<a id="sym-1105167"></a>

## FStatsViewerModule::CreateObjectCustomColumn

Source/Editor/StatsViewer/Public/StatsViewerModule.h, строка 57 · prototype

```
TSharedRef<class IPropertyTableCustomColumn> FStatsViewerModule::CreateObjectCustomColumn(const struct FObjectHyperlinkColumnInitializationOptions & InOptions) const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105096)

Комментарий исходника

```
Creates a stats viewer custom column, supporting weak object references.
@param	InOptions	Options used to configure the custom column.
@return	New column customization
```

<a id="sym-1105168"></a>

## FStatsViewerModule::RegisterPage

Source/Editor/StatsViewer/Public/StatsViewerModule.h, строка 63 · prototype

```
void FStatsViewerModule::RegisterPage(TSharedRef<IStatsPage> InPage)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105097)

Комментарий исходника

```
Register a page for this module to use
@param	InPage	The page to register
```

<a id="sym-1105169"></a>

## FStatsViewerModule::UnregisterPage

Source/Editor/StatsViewer/Public/StatsViewerModule.h, строка 69 · prototype

```
void FStatsViewerModule::UnregisterPage(TSharedRef<IStatsPage> InPage)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105098)

Комментарий исходника

```
Unregister a page for this module to use
@param	InPage	The page to unregister
```

<a id="sym-1105170"></a>

## FStatsViewerModule::GetPage

Source/Editor/StatsViewer/Public/StatsViewerModule.h, строка 74 · prototype

```
TSharedPtr<IStatsPage> FStatsViewerModule::GetPage(EStatsPage::Type InType)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105099)

Комментарий исходника

```
Get a page of the stats module by enum type
```

<a id="sym-1105171"></a>

## FStatsViewerModule::GetPage

Source/Editor/StatsViewer/Public/StatsViewerModule.h, строка 79 · prototype

```
TSharedPtr<IStatsPage> FStatsViewerModule::GetPage(const FName & InPageName)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105100)

Комментарий исходника

```
Get a page of the stats module by name
```

<a id="sym-1105172"></a>

## FStatsViewerModule::Clear

Source/Editor/StatsViewer/Public/StatsViewerModule.h, строка 84 · prototype

```
void FStatsViewerModule::Clear()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105101)

Комментарий исходника

```
Clears all pages
```

<a id="sym-1105173"></a>

## StatsViewerUtils::GetActor

Source/Editor/StatsViewer/Public/StatsViewerUtils.h, строка 16 · prototype

```
AActor * StatsViewerUtils::GetActor(const TWeakObjectPtr<UObject> & InObject)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105102)

Комментарий исходника

```
Helper function to get an actor from an object 
@param	InObject	The UObject to try to get an associated AACtor from
@returns The AActor object if any or NULL if none can be found
```

<a id="sym-1105174"></a>

## StatsViewerUtils::GetAssetName

Source/Editor/StatsViewer/Public/StatsViewerUtils.h, строка 23 · prototype

```
FText StatsViewerUtils::GetAssetName(const TWeakObjectPtr<UObject> & InObject)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105103)

Комментарий исходника

```
Helper function used to get an asset name from an object to display 
@param	InObject	The UObject to try to get a name from
@returns The name to display or an empty string if none can be found
```

<a id="sym-1105175"></a>

## StartTask

Source/Editor/StatusBar/Private/NotificationTesting.cpp, строка 20 · function

```
void StartTask(FString TaskName,int32 TotalWork,int32 IncAmount)
```

AST · строки 20–54

```
22 Объявляет — FText ProgressNotification = FText::FromString(TaskName);
24 Объявляет — FTestAsyncTask TestTask;
25 Записывает в TestTask.WorkDone значение 0
26 Записывает в TestTask.ProgressHandle значение FSlateNotificationManager::Get().StartProgressNotification(ProgressNotification, TotalWork)
28 Объявляет — int32 TaskIndex = Tasks.Num();
30 Вызывает GEditor->GetTimerManager()->SetTimer( TestTask.TimerHandle, FTimerDelegate::CreateLambda ( [TaskIndex, TotalWork, IncAmount]() { FTestAsyncTask& CurrentTask = Tasks[TaskIndex]; if (CurrentTask.WorkDone >= TotalWork) { GEditor->GetTimerManager()->ClearTimer(CurrentTask.TimerHandle); } else { CurrentTask.WorkDone += IncAmount; FSlateNotificationManager::Get().UpdateProgressNotification(CurrentTask.ProgressHandle, CurrentTask.WorkDone); } } ), 1.0f, true )
53 Вызывает Tasks.Add(MoveTemp(TestTask))
```

<a id="sym-1105176"></a>

## StartTask::__anon27bba4230102

Source/Editor/StatusBar/Private/NotificationTesting.cpp, строка 35 · function

```
StartTask::__anon27bba4230102()
```

Лямбда AST · строки 35–47

```
34 Захват лямбды — [TaskIndex, TotalWork, IncAmount]
36 Объявляет — FTestAsyncTask& CurrentTask = Tasks[TaskIndex];
37 Если (CurrentTask.WorkDone >= TotalWork)
39   Вызывает GEditor->GetTimerManager()->ClearTimer(CurrentTask.TimerHandle)
42 Иначе
44   Обновляет CurrentTask.WorkDone операцией += с IncAmount
45   Вызывает FSlateNotificationManager::Get().UpdateProgressNotification(CurrentTask.ProgressHandle, CurrentTask.WorkDone)
```

<a id="sym-1105177"></a>

## TestProgressBars

Source/Editor/StatusBar/Private/NotificationTesting.cpp, строка 56 · function

```
void TestProgressBars()
```

AST · строки 56–62

```
58 Объявляет — FString TaskName = FString::Printf(TEXT("Reticulating Splines %d"), Tasks.Num() + 1);
59 Объявляет — int32 TotalWork = 10;
61 Вызывает StartTask(TaskName, TotalWork, 1)
```

<a id="sym-1105178"></a>

## TestNotifications

Source/Editor/StatusBar/Private/NotificationTesting.cpp, строка 67 · function

```
void TestNotifications()
```

AST · строки 67–294

```
69 Объявляет — static const float Timeout = 15.0f;
71 Объявляет — int Delay = 0;
74 Вызывает FTSTicker::GetCoreTicker().AddTicker(TEXT("TestNotifications"), (float)Delay++, [](float DeltaTime) { FNotificationInfo NotificationInfo(FText::FromString(TEXT("Test Notification 1"))); NotificationInfo.FadeInDuration = 2.0f; NotificationInfo.FadeOutDuration = 2.0f; NotificationInfo.ExpireDuration = Timeout; auto Notification = FSlateNotificationManager::Get().AddNotification(NotificationInfo); Notification->ExpireAndFadeout(); return false; })
88 Вызывает FTSTicker::GetCoreTicker().AddTicker(TEXT("TestNotifications"), (float)Delay++, [](float DeltaTime) { FNotificationInfo NotificationInfo(FText::FromString(TEXT("Test Notification 2"))); NotificationInfo.FadeInDuration = 2.0f; NotificationInfo.FadeOutDuration = 2.0f; NotificationInfo.ExpireDuration = Timeout; NotificationInfo.SubText = FText::FromString(TEXT("SubText Test")); auto Notification = FSlateNotificationManager::Get().AddNotification(NotificationInfo); Notification->ExpireAndFadeout(); return false; })
104 Вызывает FTSTicker::GetCoreTicker().AddTicker(TEXT("TestNotifications"), (float)Delay++, [](float DeltaTime) { FNotificationInfo NotificationInfo(FText::FromString(TEXT("Test Notification 3"))); NotificationInfo.FadeInDuration = 2.0f; NotificationInfo.FadeOutDuration = 2.0f; NotificationInfo.ExpireDuration = Timeout; NotificationInfo.bUseThrobber = true; auto Notification = FSlateNotificationManager::Get().AddNotification(NotificationInfo); Notification->SetCompletionState(SNotificationItem::CS_Pending); Notification->ExpireAndFadeout(); return false; })
120 Вызывает FTSTicker::GetCoreTicker().AddTicker(TEXT("TestNotifications"), (float)Delay++, [](float DeltaTime) { FNotificationInfo NotificationInfo(FText::FromString(TEXT("Test Notification 4"))); NotificationInfo.FadeInDuration = 2.0f; NotificationInfo.FadeOutDuration = 2.0f; NotificationInfo.ExpireDuration = Timeout; NotificationInfo.bUseSuccessFailIcons = true; auto Notification = FSlateNotificationManager::Get().AddNotification(NotificationInfo); Notification->SetCompletionState(SNotificationItem::CS_Success); Notification->ExpireAndFadeout(); return false; })
136 Вызывает FTSTicker::GetCoreTicker().AddTicker(TEXT("TestNotifications"), (float)Delay++, [](float DeltaTime) { FNotificationInfo NotificationInfo(FText::FromString(TEXT("Test Notification 5"))); NotificationInfo.FadeInDuration = 2.0f; NotificationInfo.FadeOutDuration = 2.0f; NotificationInfo.ExpireDuration = Timeout; NotificationInfo.bUseSuccessFailIcons = true; auto Notification = FSlateNotificationManager::Get().AddNotification(NotificationInfo); Notification->SetCompletionState(SNotificationItem::CS_Fail); Notification->ExpireAndFadeout(); return false; })
152 Вызывает FTSTicker::GetCoreTicker().AddTicker(TEXT("TestNotifications"), (float)Delay++, [](float DeltaTime) { FNotificationInfo NotificationInfo(FText::FromString(TEXT("Test Notification 6"))); NotificationInfo.FadeInDuration = 2.0f; NotificationInfo.FadeOutDuration = 2.0f; NotificationInfo.ExpireDuration = Timeout; NotificationInfo.CheckBoxText = FText::FromString(TEXT("Don't ask again")); NotificationInfo.CheckBoxState = ECheckBoxState::Checked; NotificationInfo.CheckBoxStateChanged = FOnCheckStateChanged::CreateStatic([](ECheckBoxState NewState) {}); auto Notification = FSlateNotificationManager::Get().AddNotification(NotificationInfo); Notification->ExpireAndFadeout(); return false; })
171 Вызывает FTSTicker::GetCoreTicker().AddTicker(TEXT("TestNotifications"), (float)Delay++, [](float DeltaTime) { FNotificationInfo NotificationInfo(FText::FromString(TEXT("Test Notification 7"))); NotificationInfo.FadeInDuration = 2.0f; NotificationInfo.FadeOutDuration = 2.0f; NotificationInfo.ExpireDuration = Timeout; NotificationInfo.Hyperlink = FSimpleDelegate::CreateLambda([]() {}); NotificationInfo.HyperlinkText = FText::FromString(TEXT("This is a hyperlink")); auto Notification = FSlateNotificationManager::Get().AddNotification(NotificationInfo); Notification->ExpireAndFadeout(); return false; })
189 Вызывает FTSTicker::GetCoreTicker().AddTicker(TEXT("TestNotifications"), (float)Delay++, [](float DeltaTime) { FNotificationInfo NotificationInfo(FText::FromString(TEXT("Test Notification 8"))); NotificationInfo.FadeInDuration = 2.0f; NotificationInfo.FadeOutDuration = 2.0f; NotificationInfo.ExpireDuration = Timeout; FNotificationButtonInfo Button1(FText::FromString("OK"), FText::GetEmpty(), FSimpleDelegate(), SNotificationItem::ECompletionState::CS_None); FNotificationButtonInfo Button2(FText::FromString("CANCEL"), FText::GetEmpty(), FSimpleDelegate(), SNotificationItem::ECompletionState::CS_None); NotificationInfo.ButtonDetails.Add(Button1); NotificationInfo.ButtonDetails.Add(Button2); auto Notification = FSlateNotificationManager::Get().AddNotification(NotificationInfo); Notification->ExpireAndFadeout(); return false; })
209 Вызывает FTSTicker::GetCoreTicker().AddTicker(TEXT("TestNotifications"), (float)Delay++, [](float DeltaTime) { FNotificationInfo NotificationInfo(FText::FromString(TEXT("Test Notification 9"))); NotificationInfo.FadeInDuration = 2.0f; NotificationInfo.FadeOutDuration = 2.0f; NotificationInfo.ExpireDuration = Timeout; NotificationInfo.bUseCopyToClipboard = true; auto Notification = FSlateNotificationManager::Get().AddNotification(NotificationInfo); Notification->ExpireAndFadeout(); return false; })
225 Вызывает FTSTicker::GetCoreTicker().AddTicker(TEXT("TestNotifications"), (float)Delay++, [](float DeltaTime) { FNotificationInfo NotificationInfo(FText::FromString(TEXT("Everything Under The Sun. This one also has a lot of text which should wrap to the next line"))); NotificationInfo.FadeInDuration = 2.0f; NotificationInfo.FadeOutDuration = 2.0f; NotificationInfo.ExpireDuration = Timeout; NotificationInfo.SubText = FText::FromString(TEXT("SubText Test")); NotificationInfo.CheckBoxText = FText::FromString(TEXT("Don't ask again")); NotificationInfo.CheckBoxState = ECheckBoxState::Checked; NotificationInfo.CheckBoxStateChanged = FOnCheckStateChanged::CreateStatic([](ECheckBoxState NewState) {}); NotificationInfo.Hyperlink = FSimpleDelegate::CreateLambda([]() {}); NotificationInfo.HyperlinkText = FText::FromString(TEXT("This is a hyperlink")); NotificationInfo.bUseSuccessFailIcons = true; NotificationInfo.bUseThrobber = true; NotificationInfo.bUseCopyToClipboard = true; FNotificationButtonInfo Button1(FText::FromString("OK"), FText::GetEmpty(), FSimpleDelegate()); FNotificationButtonInfo Button2(FText::FromString("CANCEL"), FText::GetEmpty(), FSimpleDelegate()); NotificationInfo.ButtonDetails.Add(Button1); NotificationInfo.ButtonDetails.Add(Button2); auto Notification = FSlateNotificationManager::Get().AddNotification(NotificationInfo); Notification->SetCompletionState(SNotificationItem::CS_Pending); Notification->ExpireAndFadeout(); return false; })
261 Вызывает FTSTicker::GetCoreTicker().AddTicker(TEXT("TestNotifications"), (float)Delay++, [](float DeltaTime) { FNotificationInfo NotificationInfo(FText::FromString(TEXT("This one has a lot of text on the buttons which should overflow properly"))); NotificationInfo.FadeInDuration = 2.0f; NotificationInfo.FadeOutDuration = 2.0f; NotificationInfo.ExpireDuration = Timeout; NotificationInfo.SubText = FText::FromString(TEXT("This one also has a lot of subtext which should wrap to the next line")); NotificationInfo.CheckBoxText = FText::FromString(TEXT("This is a checkbox with a lot of text. Hover over it to read the full text in the tooltip.")); NotificationInfo.CheckBoxState = ECheckBoxState::Checked; NotificationInfo.CheckBoxStateChanged = FOnCheckStateChanged::CreateStatic([](ECheckBoxState NewState) {}); NotificationInfo.Hyperlink = FSimpleDelegate::CreateLambda([]() {}); NotificationInfo.HyperlinkText = FText::FromString(TEXT("This is a hyperlink with a lot of text. Hover over it to read the full text in the tooltip.")); NotificationInfo.bUseSuccessFailIcons = true; NotificationInfo.bUseThrobber = true; NotificationInfo.bUseCopyToClipboard = true; FNotificationButtonInfo Button1(FText::FromString("This is a button with a lot of text. Hover over it to read the full text in the tooltip."), FText::GetEmpty(), FSimpleDelegate()); FNotificationButtonInfo Button2(FText::FromString("This is another button with a lot of text. Hover over it to read the full text in the tooltip."), FText::GetEmpty(), FSimpleDelegate()); NotificationInfo.ButtonDetails.Add(Button1); NotificationInfo.ButtonDetails.Add(Button2); auto Notification = FSlateNotificationManager::Get().AddNotification(NotificationInfo); Notification->SetCompletionState(SNotificationItem::CS_Pending); Notification->ExpireAndFadeout(); return false; })
```

<a id="sym-1105179"></a>

## TestNotifications::__anon27bba4230202

Source/Editor/StatusBar/Private/NotificationTesting.cpp, строка 75 · function

```
TestNotifications::__anon27bba4230202(float DeltaTime)
```

Лямбда AST · строки 75–85

```
74 Захват лямбды — []
76 Объявляет — FNotificationInfo NotificationInfo(FText::FromString(TEXT("Test Notification 1")));
77 Записывает в NotificationInfo.FadeInDuration значение 2.0f
78 Записывает в NotificationInfo.FadeOutDuration значение 2.0f
79 Записывает в NotificationInfo.ExpireDuration значение Timeout
81 Объявляет — auto Notification = FSlateNotificationManager::Get().AddNotification(NotificationInfo);
82 Вызывает Notification->ExpireAndFadeout()
84 Возвращает false
```

<a id="sym-1105180"></a>

## TestNotifications::__anon27bba4230302

Source/Editor/StatusBar/Private/NotificationTesting.cpp, строка 89 · function

```
TestNotifications::__anon27bba4230302(float DeltaTime)
```

Лямбда AST · строки 89–101

```
88 Захват лямбды — []
90 Объявляет — FNotificationInfo NotificationInfo(FText::FromString(TEXT("Test Notification 2")));
91 Записывает в NotificationInfo.FadeInDuration значение 2.0f
92 Записывает в NotificationInfo.FadeOutDuration значение 2.0f
93 Записывает в NotificationInfo.ExpireDuration значение Timeout
95 Записывает в NotificationInfo.SubText значение FText::FromString(TEXT("SubText Test"))
97 Объявляет — auto Notification = FSlateNotificationManager::Get().AddNotification(NotificationInfo);
98 Вызывает Notification->ExpireAndFadeout()
100 Возвращает false
```

<a id="sym-1105181"></a>

## TestNotifications::__anon27bba4230402

Source/Editor/StatusBar/Private/NotificationTesting.cpp, строка 105 · function

```
TestNotifications::__anon27bba4230402(float DeltaTime)
```

Лямбда AST · строки 105–117

```
104 Захват лямбды — []
106 Объявляет — FNotificationInfo NotificationInfo(FText::FromString(TEXT("Test Notification 3")));
107 Записывает в NotificationInfo.FadeInDuration значение 2.0f
108 Записывает в NotificationInfo.FadeOutDuration значение 2.0f
109 Записывает в NotificationInfo.ExpireDuration значение Timeout
111 Записывает в NotificationInfo.bUseThrobber значение true
112 Объявляет — auto Notification = FSlateNotificationManager::Get().AddNotification(NotificationInfo);
113 Вызывает Notification->SetCompletionState(SNotificationItem::CS_Pending)
114 Вызывает Notification->ExpireAndFadeout()
116 Возвращает false
```

<a id="sym-1105182"></a>

## TestNotifications::__anon27bba4230502

Source/Editor/StatusBar/Private/NotificationTesting.cpp, строка 121 · function

```
TestNotifications::__anon27bba4230502(float DeltaTime)
```

Лямбда AST · строки 121–133

```
120 Захват лямбды — []
122 Объявляет — FNotificationInfo NotificationInfo(FText::FromString(TEXT("Test Notification 4")));
123 Записывает в NotificationInfo.FadeInDuration значение 2.0f
124 Записывает в NotificationInfo.FadeOutDuration значение 2.0f
125 Записывает в NotificationInfo.ExpireDuration значение Timeout
127 Записывает в NotificationInfo.bUseSuccessFailIcons значение true
128 Объявляет — auto Notification = FSlateNotificationManager::Get().AddNotification(NotificationInfo);
129 Вызывает Notification->SetCompletionState(SNotificationItem::CS_Success)
130 Вызывает Notification->ExpireAndFadeout()
132 Возвращает false
```

<a id="sym-1105183"></a>

## TestNotifications::__anon27bba4230602

Source/Editor/StatusBar/Private/NotificationTesting.cpp, строка 137 · function

```
TestNotifications::__anon27bba4230602(float DeltaTime)
```

Лямбда AST · строки 137–149

```
136 Захват лямбды — []
138 Объявляет — FNotificationInfo NotificationInfo(FText::FromString(TEXT("Test Notification 5")));
139 Записывает в NotificationInfo.FadeInDuration значение 2.0f
140 Записывает в NotificationInfo.FadeOutDuration значение 2.0f
141 Записывает в NotificationInfo.ExpireDuration значение Timeout
143 Записывает в NotificationInfo.bUseSuccessFailIcons значение true
144 Объявляет — auto Notification = FSlateNotificationManager::Get().AddNotification(NotificationInfo);
145 Вызывает Notification->SetCompletionState(SNotificationItem::CS_Fail)
146 Вызывает Notification->ExpireAndFadeout()
148 Возвращает false
```

<a id="sym-1105184"></a>

## TestNotifications::__anon27bba4230702

Source/Editor/StatusBar/Private/NotificationTesting.cpp, строка 153 · function

```
TestNotifications::__anon27bba4230702(float DeltaTime)
```

Лямбда AST · строки 153–168

```
152 Захват лямбды — []
154 Объявляет — FNotificationInfo NotificationInfo(FText::FromString(TEXT("Test Notification 6")));
155 Записывает в NotificationInfo.FadeInDuration значение 2.0f
156 Записывает в NotificationInfo.FadeOutDuration значение 2.0f
157 Записывает в NotificationInfo.ExpireDuration значение Timeout
159 Записывает в NotificationInfo.CheckBoxText значение FText::FromString(TEXT("Don't ask again"))
160 Записывает в NotificationInfo.CheckBoxState значение ECheckBoxState::Checked
161 Записывает в NotificationInfo.CheckBoxStateChanged значение FOnCheckStateChanged::CreateStatic([](ECheckBoxState NewState) {})
163 Объявляет — auto Notification = FSlateNotificationManager::Get().AddNotification(NotificationInfo);
165 Вызывает Notification->ExpireAndFadeout()
167 Возвращает false
```

<a id="sym-1105185"></a>

## TestNotifications::__anon27bba4230702::__anon27bba4230802

Source/Editor/StatusBar/Private/NotificationTesting.cpp, строка 161 · function

```
TestNotifications::__anon27bba4230702::__anon27bba4230802(ECheckBoxState NewState)
```

Лямбда AST · строки 161–161

```
161 Захват лямбды — []
161 Пустое тело функции.
```

<a id="sym-1105186"></a>

## TestNotifications::__anon27bba4230902

Source/Editor/StatusBar/Private/NotificationTesting.cpp, строка 172 · function

```
TestNotifications::__anon27bba4230902(float DeltaTime)
```

Лямбда AST · строки 172–186

```
171 Захват лямбды — []
173 Объявляет — FNotificationInfo NotificationInfo(FText::FromString(TEXT("Test Notification 7")));
174 Записывает в NotificationInfo.FadeInDuration значение 2.0f
175 Записывает в NotificationInfo.FadeOutDuration значение 2.0f
176 Записывает в NotificationInfo.ExpireDuration значение Timeout
178 Записывает в NotificationInfo.Hyperlink значение FSimpleDelegate::CreateLambda([]() {})
179 Записывает в NotificationInfo.HyperlinkText значение FText::FromString(TEXT("This is a hyperlink"))
181 Объявляет — auto Notification = FSlateNotificationManager::Get().AddNotification(NotificationInfo);
183 Вызывает Notification->ExpireAndFadeout()
185 Возвращает false
```

<a id="sym-1105187"></a>

## TestNotifications::__anon27bba4230902::__anon27bba4230a02

Source/Editor/StatusBar/Private/NotificationTesting.cpp, строка 178 · function

```
TestNotifications::__anon27bba4230902::__anon27bba4230a02()
```

Лямбда AST · строки 178–178

```
178 Захват лямбды — []
178 Пустое тело функции.
```

<a id="sym-1105188"></a>

## TestNotifications::__anon27bba4230b02

Source/Editor/StatusBar/Private/NotificationTesting.cpp, строка 190 · function

```
TestNotifications::__anon27bba4230b02(float DeltaTime)
```

Лямбда AST · строки 190–206

```
189 Захват лямбды — []
191 Объявляет — FNotificationInfo NotificationInfo(FText::FromString(TEXT("Test Notification 8")));
192 Записывает в NotificationInfo.FadeInDuration значение 2.0f
193 Записывает в NotificationInfo.FadeOutDuration значение 2.0f
194 Записывает в NotificationInfo.ExpireDuration значение Timeout
196 Объявляет — FNotificationButtonInfo Button1(FText::FromString("OK"), FText::GetEmpty(), FSimpleDelegate(), SNotificationItem::ECompletionState::CS_None);
197 Объявляет — FNotificationButtonInfo Button2(FText::FromString("CANCEL"), FText::GetEmpty(), FSimpleDelegate(), SNotificationItem::ECompletionState::CS_None);
199 Вызывает NotificationInfo.ButtonDetails.Add(Button1)
200 Вызывает NotificationInfo.ButtonDetails.Add(Button2)
202 Объявляет — auto Notification = FSlateNotificationManager::Get().AddNotification(NotificationInfo);
203 Вызывает Notification->ExpireAndFadeout()
205 Возвращает false
```

<a id="sym-1105189"></a>

## TestNotifications::__anon27bba4230c02

Source/Editor/StatusBar/Private/NotificationTesting.cpp, строка 210 · function

```
TestNotifications::__anon27bba4230c02(float DeltaTime)
```

Лямбда AST · строки 210–222

```
209 Захват лямбды — []
211 Объявляет — FNotificationInfo NotificationInfo(FText::FromString(TEXT("Test Notification 9")));
212 Записывает в NotificationInfo.FadeInDuration значение 2.0f
213 Записывает в NotificationInfo.FadeOutDuration значение 2.0f
214 Записывает в NotificationInfo.ExpireDuration значение Timeout
216 Записывает в NotificationInfo.bUseCopyToClipboard значение true
218 Объявляет — auto Notification = FSlateNotificationManager::Get().AddNotification(NotificationInfo);
219 Вызывает Notification->ExpireAndFadeout()
221 Возвращает false
```

<a id="sym-1105190"></a>

## TestNotifications::__anon27bba4230d02

Source/Editor/StatusBar/Private/NotificationTesting.cpp, строка 226 · function

```
TestNotifications::__anon27bba4230d02(float DeltaTime)
```

Лямбда AST · строки 226–258

```
225 Захват лямбды — []
227 Объявляет — FNotificationInfo NotificationInfo(FText::FromString(TEXT("Everything Under The Sun. This one also has a lot of text which should wrap to the next line")));
228 Записывает в NotificationInfo.FadeInDuration значение 2.0f
229 Записывает в NotificationInfo.FadeOutDuration значение 2.0f
230 Записывает в NotificationInfo.ExpireDuration значение Timeout
232 Записывает в NotificationInfo.SubText значение FText::FromString(TEXT("SubText Test"))
234 Записывает в NotificationInfo.CheckBoxText значение FText::FromString(TEXT("Don't ask again"))
235 Записывает в NotificationInfo.CheckBoxState значение ECheckBoxState::Checked
236 Записывает в NotificationInfo.CheckBoxStateChanged значение FOnCheckStateChanged::CreateStatic([](ECheckBoxState NewState) {})
238 Записывает в NotificationInfo.Hyperlink значение FSimpleDelegate::CreateLambda([]() {})
239 Записывает в NotificationInfo.HyperlinkText значение FText::FromString(TEXT("This is a hyperlink"))
241 Записывает в NotificationInfo.bUseSuccessFailIcons значение true
242 Записывает в NotificationInfo.bUseThrobber значение true
243 Записывает в NotificationInfo.bUseCopyToClipboard значение true
245 Объявляет — FNotificationButtonInfo Button1(FText::FromString("OK"), FText::GetEmpty(), FSimpleDelegate());
246 Объявляет — FNotificationButtonInfo Button2(FText::FromString("CANCEL"), FText::GetEmpty(), FSimpleDelegate());
248 Вызывает NotificationInfo.ButtonDetails.Add(Button1)
249 Вызывает NotificationInfo.ButtonDetails.Add(Button2)
252 Объявляет — auto Notification = FSlateNotificationManager::Get().AddNotification(NotificationInfo);
253 Вызывает Notification->SetCompletionState(SNotificationItem::CS_Pending)
255 Вызывает Notification->ExpireAndFadeout()
257 Возвращает false
```

<a id="sym-1105191"></a>

## TestNotifications::__anon27bba4230d02::__anon27bba4230e02

Source/Editor/StatusBar/Private/NotificationTesting.cpp, строка 236 · function

```
TestNotifications::__anon27bba4230d02::__anon27bba4230e02(ECheckBoxState NewState)
```

Лямбда AST · строки 236–236

```
236 Захват лямбды — []
236 Пустое тело функции.
```

<a id="sym-1105192"></a>

## TestNotifications::__anon27bba4230d02::__anon27bba4230f02

Source/Editor/StatusBar/Private/NotificationTesting.cpp, строка 238 · function

```
TestNotifications::__anon27bba4230d02::__anon27bba4230f02()
```

Лямбда AST · строки 238–238

```
238 Захват лямбды — []
238 Пустое тело функции.
```

<a id="sym-1105193"></a>

## TestNotifications::__anon27bba4231002

Source/Editor/StatusBar/Private/NotificationTesting.cpp, строка 262 · function

```
TestNotifications::__anon27bba4231002(float DeltaTime)
```

Лямбда AST · строки 262–293

```
261 Захват лямбды — []
263 Объявляет — FNotificationInfo NotificationInfo(FText::FromString(TEXT("This one has a lot of text on the buttons which should overflow properly")));
264 Записывает в NotificationInfo.FadeInDuration значение 2.0f
265 Записывает в NotificationInfo.FadeOutDuration значение 2.0f
266 Записывает в NotificationInfo.ExpireDuration значение Timeout
268 Записывает в NotificationInfo.SubText значение FText::FromString(TEXT("This one also has a lot of subtext which should wrap to the next line"))
270 Записывает в NotificationInfo.CheckBoxText значение FText::FromString(TEXT("This is a checkbox with a lot of text. Hover over it to read the full text in the tooltip."))
271 Записывает в NotificationInfo.CheckBoxState значение ECheckBoxState::Checked
272 Записывает в NotificationInfo.CheckBoxStateChanged значение FOnCheckStateChanged::CreateStatic([](ECheckBoxState NewState) {})
274 Записывает в NotificationInfo.Hyperlink значение FSimpleDelegate::CreateLambda([]() {})
275 Записывает в NotificationInfo.HyperlinkText значение FText::FromString(TEXT("This is a hyperlink with a lot of text. Hover over it to read the full text in the tooltip."))
277 Записывает в NotificationInfo.bUseSuccessFailIcons значение true
278 Записывает в NotificationInfo.bUseThrobber значение true
279 Записывает в NotificationInfo.bUseCopyToClipboard значение true
281 Объявляет — FNotificationButtonInfo Button1(FText::FromString("This is a button with a lot of text. Hover over it to read the full text in the tooltip."), FText::GetEmpty(), FSimpleDelegate());
282 Объявляет — FNotificationButtonInfo Button2(FText::FromString("This is another button with a lot of text. Hover over it to read the full text in the tooltip."), FText::GetEmpty(), FSimpleDelegate());
284 Вызывает NotificationInfo.ButtonDetails.Add(Button1)
285 Вызывает NotificationInfo.ButtonDetails.Add(Button2)
287 Объявляет — auto Notification = FSlateNotificationManager::Get().AddNotification(NotificationInfo);
288 Вызывает Notification->SetCompletionState(SNotificationItem::CS_Pending)
290 Вызывает Notification->ExpireAndFadeout()
292 Возвращает false
```

<a id="sym-1105194"></a>

## TestNotifications::__anon27bba4231002::__anon27bba4231102

Source/Editor/StatusBar/Private/NotificationTesting.cpp, строка 272 · function

```
TestNotifications::__anon27bba4231002::__anon27bba4231102(ECheckBoxState NewState)
```

Лямбда AST · строки 272–272

```
272 Захват лямбды — []
272 Пустое тело функции.
```

<a id="sym-1105195"></a>

## TestNotifications::__anon27bba4231002::__anon27bba4231202

Source/Editor/StatusBar/Private/NotificationTesting.cpp, строка 274 · function

```
TestNotifications::__anon27bba4231002::__anon27bba4231202()
```

Лямбда AST · строки 274–274

```
274 Захват лямбды — []
274 Пустое тело функции.
```

<a id="sym-1105196"></a>

## SOneTimeIndustryQuery::Show

Source/Editor/StatusBar/Private/SOneTimeIndustryQuery.cpp, строка 33 · function

```
void SOneTimeIndustryQuery::Show(TSharedPtr<SWindow> InParentWindow)
```

AST · строки 33–50

```
35 Если (!ActiveNotification.IsValid())
37   Объявляет — TSharedRef<SOneTimeIndustryQuery> ActiveNotificationRef = SNew(SOneTimeIndustryQuery);
40   Записывает в ActiveNotification значение ActiveNotificationRef
41   Записывает в ParentWindow значение InParentWindow
42   Операция — InParentWindow->AddOverlaySlot() .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) .Padding(FMargin(20.0f, 20.0f, 10.0f, 50.f)) [ ActiveNotificationRef ]
```

<a id="sym-1105197"></a>

## SOneTimeIndustryQuery::Dismiss

Source/Editor/StatusBar/Private/SOneTimeIndustryQuery.cpp, строка 52 · function

```
void SOneTimeIndustryQuery::Dismiss()
```

AST · строки 52–63

```
54 Объявляет — TSharedPtr<SOneTimeIndustryQuery> ActiveNotificationPin = ActiveNotification.Pin();
55 Если (ParentWindow.IsValid() && ActiveNotificationPin.IsValid())
57   Вызывает ParentWindow.Pin()->RemoveOverlaySlot(ActiveNotificationPin.ToSharedRef())
60 Вызывает ParentWindow.Reset()
62 Вызывает ActiveNotification.Reset()
```

<a id="sym-1105198"></a>

## SOneTimeIndustryQuery::ShouldShowIndustryQuery

Source/Editor/StatusBar/Private/SOneTimeIndustryQuery.cpp, строка 65 · function

```
const bool SOneTimeIndustryQuery::ShouldShowIndustryQuery()
```

AST · строки 65–70

```
67 Возвращает !FEngineBuildSettings::IsInternalBuild() && GEngine->AreEditorAnalyticsEnabled() && !GetDefault<UAnalyticsPrivacySettings>()->bSuppressIndustryPopup
```

<a id="sym-1105199"></a>

## SOneTimeIndustryQuery::Construct

Source/Editor/StatusBar/Private/SOneTimeIndustryQuery.cpp, строка 72 · function

```
void SOneTimeIndustryQuery::Construct(const FArguments & InArgs)
```

AST · строки 72–161

```
74 Вызывает IndustryComboList.Add(MakeShared<FName>(SOneTimeIndustryQuery::GamesIndustryName))
75 Вызывает IndustryComboList.Add(MakeShared<FName>(SOneTimeIndustryQuery::FilmIndustryName))
76 Вызывает IndustryComboList.Add(MakeShared<FName>(SOneTimeIndustryQuery::ArchitectureIndustryName))
77 Вызывает IndustryComboList.Add(MakeShared<FName>(SOneTimeIndustryQuery::AutoIndustryName))
78 Вызывает IndustryComboList.Add(MakeShared<FName>(SOneTimeIndustryQuery::BroadcastIndustryName))
79 Вызывает IndustryComboList.Add(MakeShared<FName>(SOneTimeIndustryQuery::AdIndustryName))
80 Вызывает IndustryComboList.Add(MakeShared<FName>(SOneTimeIndustryQuery::SimulationIndustryName))
81 Вызывает IndustryComboList.Add(MakeShared<FName>(SOneTimeIndustryQuery::FashionIndustryName))
82 Вызывает IndustryComboList.Add(MakeShared<FName>(SOneTimeIndustryQuery::OtherIndustryName))
84 Операция — ChildSlot [ SNew(SBox) .WidthOverride(375.0f) .HeightOverride(128.0f) [ SNew(SNotificationBackground) .Padding(FMargin(8, 8)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(20.0f, 15.0f, 0.0f, 0.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("NotificationList.FontBold")) .Text(LOCTEXT("IndustryQuestionDesc", "Help us improve Unreal Engine by \ntelling us your industry.")) .ColorAndOpacity(FStyleColors::ForegroundHover) ] + SVerticalBox::Slot() .VAlign(VAlign_Center) .FillHeight(1.0f) .Padding(0.0f, 12.0f, 0.0f, 12.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SComboBox<TSharedPtr<FName>>) .OptionsSource(&IndustryComboList) .OnGenerateWidget(this, &SOneTimeIndustryQuery::GenerateIndustryComboItem) .OnSelectionChanged(this, &SOneTimeIndustryQuery::HandleIndustryComboChanged) [ SNew(STextBlock) .Text(this, &SOneTimeIndustryQuery::GetUserSetIndustryNameText) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(15.0f, 0.0f, 0.0f, 0.0f) [ SNew(SPrimaryButton) .Text(LOCTEXT("IndustryFeedbackSubmit", "Submit")) .IsEnabled(this, &SOneTimeIndustryQuery::CanSubmitIndustryInfo) .OnClicked(this, &SOneTimeIndustryQuery::OnSubmit) ] ] ] + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 0.0f, 0.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Top) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked_Lambda([]() { SOneTimeIndustryQuery::Dismiss(); return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.X")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] ]
```

<a id="sym-1105200"></a>

## SOneTimeIndustryQuery::Construct::__anonbd77b2ba0102

Source/Editor/StatusBar/Private/SOneTimeIndustryQuery.cpp, строка 150 · function

```
SOneTimeIndustryQuery::Construct::__anonbd77b2ba0102()
```

Лямбда AST · строки 150–150

```
150 Захват лямбды — []
150 Вызывает SOneTimeIndustryQuery::Dismiss()
150 Возвращает FReply::Handled()
```

<a id="sym-1105201"></a>

## SOneTimeIndustryQuery::CanSubmitIndustryInfo

Source/Editor/StatusBar/Private/SOneTimeIndustryQuery.cpp, строка 163 · function

```
bool SOneTimeIndustryQuery::CanSubmitIndustryInfo() const
```

Возвращает результат UserSetIndustry.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает UserSetIndustry.IsSet()
```

<a id="sym-1105202"></a>

## SOneTimeIndustryQuery::HandleIndustryComboChanged

Source/Editor/StatusBar/Private/SOneTimeIndustryQuery.cpp, строка 168 · function

```
void SOneTimeIndustryQuery::HandleIndustryComboChanged(TSharedPtr<FName> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 168–173

```
170 Вызывает FSlateApplication::Get().DismissAllMenus()
172 Записывает в UserSetIndustry значение *Item.Get()
```

<a id="sym-1105203"></a>

## SOneTimeIndustryQuery::GenerateIndustryComboItem

Source/Editor/StatusBar/Private/SOneTimeIndustryQuery.cpp, строка 175 · function

```
TSharedRef<SWidget> SOneTimeIndustryQuery::GenerateIndustryComboItem(TSharedPtr<FName> InItem) const
```

AST · строки 175–178

```
177 Возвращает SNew(STextBlock).Text(GetIndustryNameText(*InItem.Get()))
```

<a id="sym-1105204"></a>

## SOneTimeIndustryQuery::GetUserSetIndustryNameText

Source/Editor/StatusBar/Private/SOneTimeIndustryQuery.cpp, строка 180 · function

```
FText SOneTimeIndustryQuery::GetUserSetIndustryNameText() const
```

AST · строки 180–187

```
182 Если (!UserSetIndustry.IsSet())
184   Возвращает LOCTEXT("SelectYourIndustry", "Select Your Industry")
186 Возвращает GetIndustryNameText(UserSetIndustry.GetValue())
```

<a id="sym-1105205"></a>

## SOneTimeIndustryQuery::GetIndustryNameText

Source/Editor/StatusBar/Private/SOneTimeIndustryQuery.cpp, строка 189 · function

```
FText SOneTimeIndustryQuery::GetIndustryNameText(FName IndustryName) const
```

AST · строки 189–228

```
191 Если (IndustryName == SOneTimeIndustryQuery::GamesIndustryName)
193   Возвращает LOCTEXT("GameDevelopment", "Game Development")
195 Иначе
195   Если (IndustryName == SOneTimeIndustryQuery::FilmIndustryName)
197     Возвращает LOCTEXT("FilmAndTV", "Film & TV")
199   Иначе
199     Если (IndustryName == SOneTimeIndustryQuery::ArchitectureIndustryName)
201       Возвращает LOCTEXT("Architecture", "Architecture")
203     Иначе
203       Если (IndustryName == SOneTimeIndustryQuery::AutoIndustryName)
205         Возвращает LOCTEXT("AutomotiveAndManufacturing", "Automotive & Manufacturing")
207       Иначе
207         Если (IndustryName == SOneTimeIndustryQuery::BroadcastIndustryName)
209           Возвращает LOCTEXT("BroadcastingAndLiveEvents", "Broadcasting & Live Events")
211         Иначе
211           Если (IndustryName == SOneTimeIndustryQuery::AdIndustryName)
213             Возвращает LOCTEXT("AdvertisingAndMarketing", "Advertising & Marketing")
215           Иначе
215             Если (IndustryName == SOneTimeIndustryQuery::SimulationIndustryName)
217               Возвращает LOCTEXT("TrainingAndSimulation", "Training & Simulation")
219             Иначе
219               Если (IndustryName == SOneTimeIndustryQuery::FashionIndustryName)
221                 Возвращает LOCTEXT("Fashion", "Fashion")
223               Иначе
223                 Если (IndustryName == SOneTimeIndustryQuery::OtherIndustryName)
225                   Возвращает LOCTEXT("Other", "Other")
227 Возвращает FText::GetEmpty()
```

<a id="sym-1105206"></a>

## SOneTimeIndustryQuery::OnSubmit

Source/Editor/StatusBar/Private/SOneTimeIndustryQuery.cpp, строка 230 · function

```
FReply SOneTimeIndustryQuery::OnSubmit()
```

AST · строки 230–240

```
232 Если (FEngineAnalytics::IsAvailable())
234   Объявляет — TArray< FAnalyticsEventAttribute > IndustryAttribs;
235   Вызывает IndustryAttribs.Add(FAnalyticsEventAttribute(TEXT("Industry"), UserSetIndustry.GetValue().ToString()))
236   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.UserIndustry"), IndustryAttribs)
238 Вызывает SOneTimeIndustryQuery::Dismiss()
239 Возвращает FReply::Handled()
```

<a id="sym-1105207"></a>

## SOneTimeIndustryQuery::SLATE_BEGIN_ARGS

Source/Editor/StatusBar/Private/SOneTimeIndustryQuery.h, строка 13 · function

```
SOneTimeIndustryQuery::SLATE_BEGIN_ARGS(SOneTimeIndustryQuery)
```

AST · строки 13–14

```
14 Пустое тело функции.
```

<a id="sym-1105208"></a>

## SOneTimeIndustryQuery::SOneTimeIndustryQuery

Source/Editor/StatusBar/Private/SOneTimeIndustryQuery.h, строка 17 · function

```
SLATE_END_ARGS () SOneTimeIndustryQuery::SOneTimeIndustryQuery()
```

AST · строки 17–20

```
18 Инициализирует — : NewBadgeBrush(FStyleColors::Success) , KeybindBackgroundBrush(FLinearColor::Transparent, 6.0f, FStyleColors::ForegroundHover, 1.5f)
20 Пустое тело функции.
```

<a id="sym-1105209"></a>

## SOneTimeIndustryQuery::Show

Source/Editor/StatusBar/Private/SOneTimeIndustryQuery.h, строка 22 · prototype

```
void SOneTimeIndustryQuery::Show(TSharedPtr<SWindow> InParentWindow)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105196)

<a id="sym-1105210"></a>

## SOneTimeIndustryQuery::Dismiss

Source/Editor/StatusBar/Private/SOneTimeIndustryQuery.h, строка 24 · prototype

```
void SOneTimeIndustryQuery::Dismiss()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105197)

<a id="sym-1105211"></a>

## SOneTimeIndustryQuery::ShouldShowIndustryQuery

Source/Editor/StatusBar/Private/SOneTimeIndustryQuery.h, строка 26 · prototype

```
const bool SOneTimeIndustryQuery::ShouldShowIndustryQuery()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105198)

<a id="sym-1105212"></a>

## SOneTimeIndustryQuery::Construct

Source/Editor/StatusBar/Private/SOneTimeIndustryQuery.h, строка 28 · prototype

```
void SOneTimeIndustryQuery::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105199)

<a id="sym-1105213"></a>

## SOneTimeIndustryQuery::CanSubmitIndustryInfo

Source/Editor/StatusBar/Private/SOneTimeIndustryQuery.h, строка 31 · prototype

```
bool SOneTimeIndustryQuery::CanSubmitIndustryInfo() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105201)

<a id="sym-1105214"></a>

## SOneTimeIndustryQuery::HandleIndustryComboChanged

Source/Editor/StatusBar/Private/SOneTimeIndustryQuery.h, строка 32 · prototype

```
void SOneTimeIndustryQuery::HandleIndustryComboChanged(TSharedPtr<FName> Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105202)

<a id="sym-1105215"></a>

## SOneTimeIndustryQuery::GenerateIndustryComboItem

Source/Editor/StatusBar/Private/SOneTimeIndustryQuery.h, строка 33 · prototype

```
TSharedRef<SWidget> SOneTimeIndustryQuery::GenerateIndustryComboItem(TSharedPtr<FName> InItem) const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105203)

<a id="sym-1105216"></a>

## SOneTimeIndustryQuery::GetUserSetIndustryNameText

Source/Editor/StatusBar/Private/SOneTimeIndustryQuery.h, строка 34 · prototype

```
FText SOneTimeIndustryQuery::GetUserSetIndustryNameText() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105204)

<a id="sym-1105217"></a>

## SOneTimeIndustryQuery::GetIndustryNameText

Source/Editor/StatusBar/Private/SOneTimeIndustryQuery.h, строка 35 · prototype

```
FText SOneTimeIndustryQuery::GetIndustryNameText(FName IndustryName) const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105205)

<a id="sym-1105218"></a>

## SOneTimeIndustryQuery::OnSubmit

Source/Editor/StatusBar/Private/SOneTimeIndustryQuery.h, строка 36 · prototype

```
FReply SOneTimeIndustryQuery::OnSubmit()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105206)

<a id="sym-1105219"></a>

## SDrawerOverlay::SLATE_BEGIN_ARGS

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 43 · function

```
SDrawerOverlay::SLATE_BEGIN_ARGS(SDrawerOverlay)
```

AST · строки 43–47

```
45 Записывает в _Clipping значение EWidgetClipping::ClipToBounds
46 Записывает в _ShadowOffset значение FVector2D(10.0f, 20.0f)
```

<a id="sym-1105220"></a>

## SDrawerOverlay::SLATE_DEFAULT_SLOT

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 48 · function

```
SDrawerOverlay::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Границы Ctags · строки 48–60

```
59 Вызывает FSlateThrottleManager::Get().LeaveResponsiveMode(AnimationThrottle)
```

<a id="sym-1105221"></a>

## SDrawerOverlay::Construct

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 62 · function

```
void SDrawerOverlay::Construct(const FArguments & InArgs)
```

AST · строки 62–94

```
64 Записывает в CurrentHeight значение 0
66 Записывает в ShadowOffset значение InArgs._ShadowOffset
67 Записывает в ExpanderSize значение 5.0f
69 Записывает в SplitterStyle значение &FAppStyle::Get().GetWidgetStyle<FSplitterStyle>("Splitter")
71 Записывает в MinHeight значение InArgs._MinDrawerHeight
73 Записывает в MaxHeight значение InArgs._MaxDrawerHeight
75 Записывает в TargetHeight значение FMath::Clamp(InArgs._TargetDrawerHeight, MinHeight, MaxHeight)
77 Записывает в OnTargetHeightChanged значение InArgs._OnTargetHeightChanged
79 Записывает в BackgroundBrush значение FAppStyle::Get().GetBrush("StatusBar.DrawerBackground")
80 Записывает в ShadowBrush значение FAppStyle::Get().GetBrush("StatusBar.DrawerShadow")
81 Записывает в BorderBrush значение FAppStyle::Get().GetBrush("Docking.Sidebar.Border")
83 Записывает в bIsResizeHandleHovered значение false
84 Записывает в bIsResizing значение false
86 Записывает в OnDismissComplete значение InArgs._OnDismissComplete
88 Записывает в DrawerEasingCurve значение FCurveSequence(0.0f, 0.15f, ECurveEaseFunction::QuadOut)
90 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-1105222"></a>

## SDrawerOverlay::UpdateHeightInterp

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 96 · function

```
void SDrawerOverlay::UpdateHeightInterp(float InAlpha)
```

AST · строки 96–101

```
98 Объявляет — float NewHeight = FMath::Lerp(0.0f, TargetHeight, InAlpha);
100 Вызывает SetHeight(NewHeight)
```

<a id="sym-1105223"></a>

## SDrawerOverlay::SupportsKeyboardFocus

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 103 · function

```
bool SDrawerOverlay::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–106

```
105 Возвращает true
```

<a id="sym-1105224"></a>

## SDrawerOverlay::ComputeDesiredSize

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 108 · function

```
FVector2D SDrawerOverlay::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами 1.0f, TargetHeight + ShadowOffset.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает FVector2D(1.0f, TargetHeight + ShadowOffset.Y)
```

<a id="sym-1105225"></a>

## SDrawerOverlay::OnArrangeChildren

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 113 · function

```
void SDrawerOverlay::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 113–126

```
115 Объявляет — const EVisibility ChildVisibility = ChildSlot.GetWidget()->GetVisibility();
116 Если (ArrangedChildren.Accepts(ChildVisibility))
118   Вызывает ArrangedChildren.AddWidget( AllottedGeometry.MakeChild( ChildSlot.GetWidget(), ShadowOffset, FVector2D(AllottedGeometry.GetLocalSize().X - (ShadowOffset.X * 2), TargetHeight) ) )
```

<a id="sym-1105226"></a>

## SDrawerOverlay::OnMouseButtonDown

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 128 · function

```
FReply SDrawerOverlay::OnMouseButtonDown(const FGeometry & AllottedGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 128–149

```
130 Объявляет — FReply Reply = FReply::Unhandled();
131 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
133   Объявляет — const FGeometry RenderTransformedChildGeometry = GetRenderTransformedGeometry(AllottedGeometry);
134   Объявляет — const FGeometry ResizeHandleGeometry = GetResizeHandleGeometry(AllottedGeometry);
136   Если (ResizeHandleGeometry.IsUnderLocation(MouseEvent.GetScreenSpacePosition()))
138     Записывает в bIsResizing значение true
139     Записывает в InitialResizeGeometry значение ResizeHandleGeometry
140     Записывает в InitialHeightAtResize значение CurrentHeight
141     Записывает в ResizeThrottleHandle значение FSlateThrottleManager::Get().EnterResponsiveMode()
143     Записывает в Reply значение FReply::Handled().CaptureMouse(SharedThis(this))
147 Возвращает Reply
```

<a id="sym-1105227"></a>

## SDrawerOverlay::OnMouseButtonUp

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 151 · function

```
FReply SDrawerOverlay::OnMouseButtonUp(const FGeometry & AllottedGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 151–162

```
153 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && bIsResizing == true)
155   Записывает в bIsResizing значение false
156   Вызывает FSlateThrottleManager::Get().LeaveResponsiveMode(ResizeThrottleHandle)
158   Вызывает OnTargetHeightChanged.ExecuteIfBound(TargetHeight)
159   Возвращает FReply::Handled().ReleaseMouseCapture()
161 Возвращает FReply::Unhandled()
```

<a id="sym-1105228"></a>

## SDrawerOverlay::OnMouseMove

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 164 · function

```
FReply SDrawerOverlay::OnMouseMove(const FGeometry & AllottedGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 164–185

```
166 Объявляет — const FGeometry ResizeHandleGeometry = GetResizeHandleGeometry(AllottedGeometry);
168 Записывает в bIsResizeHandleHovered значение ResizeHandleGeometry.IsUnderLocation(MouseEvent.GetScreenSpacePosition())
170 Если (bIsResizing && this->HasMouseCapture() && !MouseEvent.GetCursorDelta().IsZero())
172   Объявляет — const FVector2f LocalMousePos = InitialResizeGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
173   Объявляет — const float DeltaHeight = (InitialResizeGeometry.GetLocalPositionAtCoordinates(FVector2f::ZeroVector) - LocalMousePos).Y;
175   Записывает в TargetHeight значение FMath::Clamp(InitialHeightAtResize + DeltaHeight, MinHeight, MaxHeight)
176   Вызывает SetHeight(InitialHeightAtResize + DeltaHeight)
179   Возвращает FReply::Handled()
181 Иначе
183   Возвращает FReply::Unhandled()
```

<a id="sym-1105229"></a>

## SDrawerOverlay::OnMouseLeave

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 187 · function

```
void SDrawerOverlay::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 187–192

```
189 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
191 Записывает в bIsResizeHandleHovered значение false
```

<a id="sym-1105230"></a>

## SDrawerOverlay::OnCursorQuery

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 194 · function

```
FCursorReply SDrawerOverlay::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 194–197

```
196 Возвращает bIsResizing || bIsResizeHandleHovered ? FCursorReply::Cursor(EMouseCursor::ResizeUpDown) : FCursorReply::Unhandled()
```

<a id="sym-1105231"></a>

## SDrawerOverlay::OnPaint

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 199 · function

```
int32 SDrawerOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 199–259

```
201 Объявляет — static FSlateColor ShadowColor = FAppStyle::Get().GetSlateColor("Colors.Foldout");
203 Объявляет — const FGeometry RenderTransformedChildGeometry = GetRenderTransformedGeometry(AllottedGeometry);
204 Объявляет — const FGeometry ResizeHandleGeometry = GetResizeHandleGeometry(AllottedGeometry);
207 Если (bIsResizing || bIsResizeHandleHovered)
209   Объявляет — const FSlateBrush* SplitterBrush = &SplitterStyle->HandleHighlightBrush;
210   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, ResizeHandleGeometry.ToPaintGeometry(), SplitterBrush, ESlateDrawEffect::None, SplitterBrush->GetTint(InWidgetStyle))
220 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, RenderTransformedChildGeometry.ToPaintGeometry(), ShadowBrush, ESlateDrawEffect::None, ShadowBrush->GetTint(InWidgetStyle))
229 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, RenderTransformedChildGeometry.ToPaintGeometry(FVector2f(AllottedGeometry.GetLocalSize().X - (ShadowOffset.X * 2), TargetHeight), FSlateLayoutTransform(ShadowOffset)), BackgroundBrush, ESlateDrawEffect::None, BackgroundBrush->GetTint(InWidgetStyle))
237 Объявляет — int32 OutLayerId = SCompoundWidget::OnPaint(Args, RenderTransformedChildGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled);
240 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, OutLayerId, AllottedGeometry.ToPaintGeometry(FVector2f(AllottedGeometry.GetLocalSize().X, ShadowOffset.Y), FSlateLayoutTransform(FVector2f(0.0f, AllottedGeometry.GetLocalSize().Y - ShadowOffset.Y))), ShadowBrush, ESlateDrawEffect::None, ShadowBrush->GetTint(InWidgetStyle))
249 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, OutLayerId+1, RenderTransformedChildGeometry.ToPaintGeometry(FVector2f(AllottedGeometry.GetLocalSize().X - (ShadowOffset.X * 2), TargetHeight), FSlateLayoutTransform(ShadowOffset)), BorderBrush, ESlateDrawEffect::None, BorderBrush->GetTint(InWidgetStyle))
257 Возвращает OutLayerId+1
```

<a id="sym-1105232"></a>

## SDrawerOverlay::Open

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 261 · function

```
void SDrawerOverlay::Open()
```

AST · строки 261–270

```
263 Вызывает DrawerEasingCurve.Play(AsShared(), false, DrawerEasingCurve.IsPlaying() ? DrawerEasingCurve.GetSequenceTime() : 0.0f, false)
265 Если (!DrawerOpenCloseTimer.IsValid())
267   Записывает в AnimationThrottle значение FSlateThrottleManager::Get().EnterResponsiveMode()
268   Записывает в DrawerOpenCloseTimer значение RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateSP(this, &SDrawerOverlay::UpdateDrawerAnimation))
```

<a id="sym-1105233"></a>

## SDrawerOverlay::Dismiss

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 272 · function

```
void SDrawerOverlay::Dismiss()
```

AST · строки 272–284

```
274 Если (DrawerEasingCurve.IsForward())
276   Вызывает DrawerEasingCurve.Reverse()
279 Если (!DrawerOpenCloseTimer.IsValid())
281   Записывает в AnimationThrottle значение FSlateThrottleManager::Get().EnterResponsiveMode()
282   Записывает в DrawerOpenCloseTimer значение RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateSP(this, &SDrawerOverlay::UpdateDrawerAnimation))
```

<a id="sym-1105234"></a>

## SDrawerOverlay::GetRenderTransformedGeometry

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 286 · function

```
FGeometry SDrawerOverlay::GetRenderTransformedGeometry(const FGeometry & AllottedGeometry) const
```

AST · строки 286–289

```
288 Возвращает AllottedGeometry.MakeChild(FSlateRenderTransform(FVector2D(0.0f, TargetHeight - CurrentHeight)))
```

<a id="sym-1105235"></a>

## SDrawerOverlay::GetResizeHandleGeometry

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 291 · function

```
FGeometry SDrawerOverlay::GetResizeHandleGeometry(const FGeometry & AllottedGeometry) const
```

AST · строки 291–294

```
293 Возвращает GetRenderTransformedGeometry(AllottedGeometry).MakeChild(FVector2D(AllottedGeometry.GetLocalSize().X-ShadowOffset.X*2, ExpanderSize), FSlateLayoutTransform(ShadowOffset - FVector2D(0.0f, ExpanderSize)))
```

<a id="sym-1105236"></a>

## SDrawerOverlay::SetHeight

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 296 · function

```
void SDrawerOverlay::SetHeight(float NewHeight)
```

AST · строки 296–299

```
298 Записывает в CurrentHeight значение FMath::Clamp(NewHeight, MinHeight, TargetHeight)
```

<a id="sym-1105237"></a>

## SDrawerOverlay::UpdateDrawerAnimation

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 301 · function

```
EActiveTimerReturnType SDrawerOverlay::UpdateDrawerAnimation(double CurrentTime,float DeltaTime)
```

AST · строки 301–318

```
303 Вызывает UpdateHeightInterp(DrawerEasingCurve.GetLerp())
305 Если (!DrawerEasingCurve.IsPlaying())
307   Если (DrawerEasingCurve.IsAtStart())
309     Вызывает OnDismissComplete.ExecuteIfBound()
312   Вызывает FSlateThrottleManager::Get().LeaveResponsiveMode(AnimationThrottle)
313   Вызывает DrawerOpenCloseTimer.Reset()
314   Возвращает EActiveTimerReturnType::Stop
317 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1105238"></a>

## SStatusBarProgressWidget::SLATE_BEGIN_ARGS

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 347 · function

```
SStatusBarProgressWidget::SLATE_BEGIN_ARGS(SStatusBarProgressWidget)
```

AST · строки 347–348

```
348 Пустое тело функции.
```

<a id="sym-1105239"></a>

## SStatusBarProgressWidget::Construct

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 353 · function

```
void SStatusBarProgressWidget::Construct(const FArguments & InArgs,bool bIsShownInNotification=false)
```

AST · строки 353–407

```
355 Записывает в StatusBarProgress значение InArgs._StatusBarProgress
357 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 3.0f, 0.0f, 2.0f) [ SAssignNew(ProgressTextWidget, STextBlock) ] + SVerticalBox::Slot() //.AutoWidth() [ SNew(SBox) .HeightOverride(8.f) [ SNew(SOverlay) + SOverlay::Slot() .VAlign(VAlign_Center) .Padding(1.0f, 0.0f) [ SAssignNew(ProgressBar, SProgressBar) .Percent(0.0f) ] + SOverlay::Slot() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("StatusBar.ProgressOverlay")) .Visibility(EVisibility::HitTestInvisible) ] ] ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SAssignNew(PercentText, STextBlock) ] ]
403 Если (bIsShownInNotification)
405   Вызывает ProgressTextWidget->SetFont(FAppStyle::Get().GetFontStyle("NotificationList.FontBold"))
```

<a id="sym-1105240"></a>

## SStatusBarProgressWidget::Tick

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 409 · function

```
void SStatusBarProgressWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 409–425

```
411 Объявляет — const FStatusBarProgress* ProgressData = StatusBarProgress.Get();
412 Если (ProgressData)
414   Объявляет — float PercentDone = FMath::Clamp((float)ProgressData->TotalWorkDone / ProgressData->TotalWorkToDo, 0.0f, 1.0f);
415   Вызывает ProgressTextWidget->SetText(ProgressData->DisplayText)
416   Вызывает PercentText->SetText(FText::AsPercent(PercentDone))
417   Вызывает ProgressBar->SetPercent(PercentDone)
419 Иначе
419   Если (StatusBarProgress.IsBound())
421     Записывает в StatusBarProgress значение nullptr
422     Объявляет — FText CurrentText = ProgressTextWidget->GetText();
423     Вызывает ProgressTextWidget->SetText(FText::Format(LOCTEXT("CancelledProgressText", "{0} (Canceled)"), CurrentText))
```

<a id="sym-1105241"></a>

## SStatusBarProgressWidget::SetProgressText

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 427 · function

```
void SStatusBarProgressWidget::SetProgressText(FText ProgressText)
```

Передаёт управление ProgressTextWidget->SetText с аргументами ProgressText. Сам вызов записан как отдельная инструкция.

AST · строки 427–430

```
429 Вызывает ProgressTextWidget->SetText(ProgressText)
```

<a id="sym-1105242"></a>

## SStatusBarProgressWidget::SetProgressPercent

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 432 · function

```
void SStatusBarProgressWidget::SetProgressPercent(float Percent)
```

AST · строки 432–436

```
434 Вызывает ProgressBar->SetPercent(Percent)
435 Вызывает PercentText->SetText(FText::AsPercent(Percent))
```

<a id="sym-1105243"></a>

## SStatusBarProgressWidget::OnSetCompletionState

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 439 · function

```
void SStatusBarProgressWidget::OnSetCompletionState(SNotificationItem::ECompletionState)
```

AST · строки 439–440

```
440 Пустое тело функции.
```

<a id="sym-1105244"></a>

## SStatusBarProgressWidget::AsWidget

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 442 · function

```
TSharedRef<SWidget> SStatusBarProgressWidget::AsWidget()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 442–445

```
444 Возвращает AsShared()
```

<a id="sym-1105245"></a>

## SStatusBarProgressArea::SLATE_BEGIN_ARGS

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 455 · function

```
SStatusBarProgressArea::SLATE_BEGIN_ARGS(SStatusBarProgressArea)
```

AST · строки 455–456

```
456 Пустое тело функции.
```

<a id="sym-1105246"></a>

## SStatusBarProgressArea::SLATE_EVENT

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 457 · function

```
SStatusBarProgressArea::SLATE_EVENT(FOnGetContent,OnGetProgressMenuContent)
```

Границы Ctags · строки 457–465

```
463 Вызывает MainProgressWidget->SetProgressPercent(Percent)
464 Вызывает MainProgressWidget->SetProgressText(FText::AsPercent(Percent))
```

<a id="sym-1105247"></a>

## SStatusBarProgressArea::SetProgressText

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 467 · function

```
void SStatusBarProgressArea::SetProgressText(FText ProgressText)
```

Передаёт управление MainProgressWidget->SetProgressText с аргументами ProgressText. Сам вызов записан как отдельная инструкция.

AST · строки 467–470

```
469 Вызывает MainProgressWidget->SetProgressText(ProgressText)
```

<a id="sym-1105248"></a>

## SStatusBarProgressArea::Construct

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 473 · function

```
void SStatusBarProgressArea::Construct(const FArguments & InArgs)
```

AST · строки 473–495

```
475 Записывает в OpenCloseEasingCurve значение FCurveSequence(0.0f, 0.15f, ECurveEaseFunction::QuadOut)
477 Вызывает SetVisibility(EVisibility::Collapsed)
479 Операция — ChildSlot [ SAssignNew(Box, SBox) .WidthOverride(300.0f) .Padding(FMargin(4.0f,0.0f)) [ SAssignNew(ProgressCombo, SComboButton) .MenuPlacement(MenuPlacement_AboveAnchor) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .OnGetMenuContent(InArgs._OnGetProgressMenuContent) .ButtonContent() [ SAssignNew(MainProgressWidget, SStatusBarProgressWidget) ] ] ]
```

<a id="sym-1105249"></a>

## SStatusBarProgressArea::OpenProgressBar

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 497 · function

```
void SStatusBarProgressArea::OpenProgressBar()
```

AST · строки 497–513

```
499 Если (!GetVisibility().IsVisible())
501   Вызывает SetVisibility(EVisibility::Visible)
503   Если (!OpenCloseEasingCurve.IsPlaying())
505     Вызывает OpenCloseEasingCurve.Play(SharedThis(this), false, 0.0f, false)
507     Если (!OpenCloseTimer.IsValid())
509       Записывает в OpenCloseTimer значение RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateSP(SharedThis(this), &SStatusBarProgressArea::UpdateProgressAnimation))
```

<a id="sym-1105250"></a>

## SStatusBarProgressArea::DismissProgressBar

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 515 · function

```
void SStatusBarProgressArea::DismissProgressBar()
```

AST · строки 515–531

```
517 Если (GetVisibility().IsVisible())
519   Если (OpenCloseEasingCurve.IsForward())
521     Вызывает OpenCloseEasingCurve.Reverse()
524   Если (!OpenCloseTimer.IsValid())
526     Записывает в OpenCloseTimer значение RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateSP(this, &SStatusBarProgressArea::UpdateProgressAnimation))
529   Вызывает ProgressCombo->SetIsOpen(false)
```

<a id="sym-1105251"></a>

## SStatusBarProgressArea::ComputeDesiredSize

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 533 · function

```
FVector2D SStatusBarProgressArea::ComputeDesiredSize(float Scale) const
```

AST · строки 533–536

```
535 Возвращает SCompoundWidget::ComputeDesiredSize(Scale) * FVector2D(OpenCloseEasingCurve.GetLerp(), 1.0f)
```

<a id="sym-1105252"></a>

## SStatusBarProgressArea::UpdateProgressAnimation

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 538 · function

```
EActiveTimerReturnType SStatusBarProgressArea::UpdateProgressAnimation(double CurrentTime,float DeltaTime)
```

AST · строки 538–552

```
540 Если (!OpenCloseEasingCurve.IsPlaying())
542   Если (OpenCloseEasingCurve.IsAtStart())
544     Вызывает SetVisibility(EVisibility::Collapsed)
547   Вызывает OpenCloseTimer.Reset()
548   Возвращает EActiveTimerReturnType::Stop
551 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1105253"></a>

## SStatusBar::~SStatusBar

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 565 · function

```
SStatusBar::~SStatusBar()
```

Передаёт управление CloseDrawerImmediately без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 565–569

```
568 Вызывает CloseDrawerImmediately()
```

<a id="sym-1105254"></a>

## SStatusBar::Construct

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 571 · function

```
void SStatusBar::Construct(const FArguments & InArgs,FName InStatusBarName,const TSharedRef<SDockTab> InParentTab,TArray<UStatusBarSubsystem::FTabIdAndButtonLabel> && PanelDrawerSummons)
```

AST · строки 571–649

```
573 Записывает в ParentTab значение InParentTab
574 Записывает в bCreateSourceControlSection значение InArgs._CreateSourceControlSection
576 Записывает в UpArrow значение FAppStyle::Get().GetBrush("StatusBar.ContentBrowserUp")
577 Записывает в DownArrow значение FAppStyle::Get().GetBrush("StatusBar.ContentBrowserDown")
579 Объявляет — const FSlateBrush* StatusBarBackground = FAppStyle::Get().GetBrush("Brushes.Panel");
581 Объявляет — TSharedPtr<SHorizontalBox> MainContentBox;
582 Объявляет — TSharedPtr<SWidget> SummonPanelDrawerWidget = MakeSummonPanelDrawer(MoveTemp(PanelDrawerSummons));
584 Операция — ChildSlot [ SNew(SBox) .HeightOverride(FAppStyle::Get().GetFloat("StatusBar.Height")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(WidgetDrawer, SWidgetDrawer, InStatusBarName) ] +SHorizontalBox::Slot() [ SAssignNew(MainContentBox, SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(1.0f, 0.0f) [ SNew(SBorder) .BorderImage(StatusBarBackground) .VAlign(VAlign_Center) .Padding(FMargin(6.0f, 0.0f)) [ MakeStatusMessageWidget() ] ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() .Padding(1.0f, 0.0f) [ SNew(SBorder) .Padding(0.0f) .BorderImage(StatusBarBackground) [ MakeStatusBarToolBarWidget() ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() .Padding(1.0f, 0.0f) [ SNew(SBorder) .BorderImage(StatusBarBackground) .VAlign(VAlign_Center) .Padding(FMargin(6.0f, 0.0f)) [ MakeProgressBar() ] ] ] ] ]
639 Если (SummonPanelDrawerWidget)
641   Операция — MainContentBox->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) .AutoWidth() [ SummonPanelDrawerWidget.ToSharedRef() ]
```

<a id="sym-1105255"></a>

## FStatusBarMessage::FStatusBarMessage

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 651 · function

```
FStatusBarMessage::FStatusBarMessage(const TAttribute<FText> & InMessageText,const TAttribute<FText> & InHintText,FStatusBarMessageHandle InHandle)
```

AST · строки 651–657

```
652 Инициализирует — : MessageText(InMessageText) , HintText(InHintText) , IconBrush(FAppStyle::Get().GetBrush("StatusBar.HelpIcon")) , IconColor(FSlateColor::UseForeground()) , Handle(InHandle)
657 Пустое тело функции.
```

<a id="sym-1105256"></a>

## FStatusBarMessage::FStatusBarMessage

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 659 · function

```
FStatusBarMessage::FStatusBarMessage(const TAttribute<FText> & InMessageText,const TAttribute<FText> & InHintText,FStatusBarMessageHandle InHandle,const TAttribute<const FSlateBrush * > & InIconBrush,const TAttribute<FSlateColor> & InIconColor)
```

AST · строки 659–666

```
661 Инициализирует — : MessageText(InMessageText) , HintText(InHintText) , IconBrush(InIconBrush) , IconColor(InIconColor) , Handle(InHandle)
666 Пустое тело функции.
```

<a id="sym-1105257"></a>

## SStatusBar::PushMessage

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 668 · function

```
void SStatusBar::PushMessage(FStatusBarMessageHandle InHandle,const TAttribute<FText> & InMessage,const TAttribute<FText> & InHintText)
```

Передаёт управление MessageStack.Emplace с аргументами InMessage, InHintText, InHandle. Сам вызов записан как отдельная инструкция.

AST · строки 668–671

```
670 Вызывает MessageStack.Emplace(InMessage, InHintText, InHandle)
```

<a id="sym-1105258"></a>

## SStatusBar::PushMessage

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 673 · function

```
void SStatusBar::PushMessage(FStatusBarMessageHandle InHandle,const TAttribute<FText> & InMessage,const TAttribute<FText> & InHintText,const TAttribute<const FSlateBrush * > & InIconBrush,const TAttribute<FSlateColor> & InIconColor)
```

Передаёт управление MessageStack.Emplace с аргументами InMessage, InHintText, InHandle, InIconBrush, InIconColor. Сам вызов записан как отдельная инструкция.

AST · строки 673–677

```
676 Вызывает MessageStack.Emplace(InMessage, InHintText, InHandle, InIconBrush, InIconColor)
```

<a id="sym-1105259"></a>

## SStatusBar::PopMessage

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 679 · function

```
void SStatusBar::PopMessage(FStatusBarMessageHandle InHandle)
```

AST · строки 679–688

```
681 Если (InHandle.IsValid() && MessageStack.Num() > 0)
683   Вызывает MessageStack.RemoveAll([InHandle](const FStatusBarMessage& Message) { return Message.Handle == InHandle; })
```

<a id="sym-1105260"></a>

## SStatusBar::PopMessage::__anon7e5359ca0102

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 684 · function

```
SStatusBar::PopMessage::__anon7e5359ca0102(const FStatusBarMessage& Message)
```

Лямбда AST · строки 684–686

```
683 Захват лямбды — [InHandle]
685 Возвращает Message.Handle == InHandle
```

<a id="sym-1105261"></a>

## SStatusBar::ClearAllMessages

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 690 · function

```
void SStatusBar::ClearAllMessages()
```

Передаёт управление MessageStack.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 690–693

```
692 Вызывает MessageStack.Empty()
```

<a id="sym-1105262"></a>

## SStatusBar::StartProgressNotification

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 695 · function

```
void SStatusBar::StartProgressNotification(FProgressNotificationHandle InHandle,FText DisplayText,int32 TotalWorkToDo)
```

AST · строки 695–705

```
697 Если (!FindProgressNotification(InHandle))
699   Если (TotalWorkToDo > 0)
701     Вызывает ProgressNotifications.Emplace(DisplayText, FPlatformTime::Seconds(), InHandle, TotalWorkToDo)
702     Вызывает UpdateProgressStatus()
```

<a id="sym-1105263"></a>

## SStatusBar::UpdateProgressNotification

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 707 · function

```
bool SStatusBar::UpdateProgressNotification(FProgressNotificationHandle InHandle,int32 TotalWorkDone,int32 UpdatedTotalWorkToDo,FText UpdatedDisplayText)
```

AST · строки 707–729

```
709 Если (FStatusBarProgress* Progress = FindProgressNotification(InHandle))
711   Если (!UpdatedDisplayText.IsEmpty())
713     Записывает в Progress->DisplayText значение UpdatedDisplayText
716   Если (UpdatedTotalWorkToDo != 0)
718     Записывает в Progress->TotalWorkToDo значение UpdatedTotalWorkToDo
721   Записывает в Progress->TotalWorkDone значение FMath::Clamp(TotalWorkDone, 0, Progress->TotalWorkToDo)
723   Вызывает UpdateProgressStatus()
725   Возвращает true
728 Возвращает false
```

<a id="sym-1105264"></a>

## SStatusBar::CancelProgressNotification

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 731 · function

```
bool SStatusBar::CancelProgressNotification(FProgressNotificationHandle InHandle)
```

AST · строки 731–741

```
733 Если (ProgressNotifications.RemoveAll([InHandle](const FStatusBarProgress& Progress){ return Progress.Handle == InHandle;}) != 0)
735   Вызывает UpdateProgressStatus()
737   Возвращает true
740 Возвращает false
```

<a id="sym-1105265"></a>

## SStatusBar::CancelProgressNotification::__anon7e5359ca0202

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 733 · function

```
SStatusBar::CancelProgressNotification::__anon7e5359ca0202(const FStatusBarProgress& Progress)
```

Лямбда AST · строки 733–733

```
733 Захват лямбды — [InHandle]
733 Возвращает Progress.Handle == InHandle
```

<a id="sym-1105266"></a>

## SStatusBar::GetIconVisibility

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 743 · function

```
EVisibility SStatusBar::GetIconVisibility() const
```

AST · строки 743–757

```
745 Если (MessageStack.Num() > 0)
747   Объявляет — const FStatusBarMessage& MessageData = MessageStack.Top();
749   Объявляет — const FText& Message = MessageData.MessageText.Get();
750   Объявляет — const FText& HintText = MessageData.HintText.Get();
752   Возвращает (!Message.IsEmpty() || !HintText.IsEmpty()) ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
755 Возвращает EVisibility::Collapsed
```

<a id="sym-1105267"></a>

## SStatusBar::GetParentTab

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 759 · function

```
TSharedPtr<SDockTab> SStatusBar::GetParentTab() const
```

Возвращает результат ParentTab.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 759–762

```
761 Возвращает ParentTab.Pin()
```

<a id="sym-1105268"></a>

## SStatusBar::GetStatusBarMessage

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 764 · function

```
FText SStatusBar::GetStatusBarMessage() const
```

AST · строки 764–778

```
766 Объявляет — FText FullMessage;
767 Если (MessageStack.Num() > 0)
769   Объявляет — const FStatusBarMessage& MessageData = MessageStack.Top();
771   Объявляет — const FText& Message = MessageData.MessageText.Get();
772   Объявляет — const FText& HintText = MessageData.HintText.Get();
774   Записывает в FullMessage значение HintText.IsEmpty() ? Message : FText::Format(LOCTEXT("StatusBarMessageFormat", "{0} <StatusBar.Message.InHintText>{1}</>"), Message, HintText)
777 Возвращает FullMessage
```

<a id="sym-1105269"></a>

## SStatusBar::MakeStatusBarToolBarWidget

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 780 · function

```
TSharedRef<SWidget> SStatusBar::MakeStatusBarToolBarWidget()
```

AST · строки 780–791

```
782 Вызывает RegisterStatusBarMenu()
784 Объявляет — FToolMenuContext MenuContext;
785 Если (bCreateSourceControlSection)
787   Вызывает RegisterSourceControlStatus()
790 Возвращает UToolMenus::Get()->GenerateWidget(GetToolbarName(), MenuContext)
```

<a id="sym-1105270"></a>

## SStatusBar::MakeStatusMessageWidget

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 793 · function

```
TSharedRef<SWidget> SStatusBar::MakeStatusMessageWidget()
```

AST · строки 793–821

```
795 Возвращает SNew(SHorizontalBox) // Allow the user to mouse over the status bar to read all of it in case it's too long .ToolTipText(this, &SStatusBar::GetStatusBarMessage) // Default visibility is SelfHitTestInvisible. We want it to be hittestable so we can // show the tooltip when mousing over any part of the bar. .Visibility(EVisibility::Visible) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .ColorAndOpacity(this, &SStatusBar::GetIconColorAndOpacity) .Image(this, &SStatusBar::GetIconBrush) .Visibility(this, &SStatusBar::GetIconVisibility) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(5.0f, 0.0f) [ SNew(SRichTextBlock) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("StatusBar.Message.MessageText")) .Text(this, &SStatusBar::GetStatusBarMessage) .DecoratorStyleSet(&FAppStyle::Get()) ]
```

<a id="sym-1105271"></a>

## SStatusBar::MakeProgressBar

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 824 · function

```
TSharedRef<SWidget> SStatusBar::MakeProgressBar()
```

AST · строки 824–829

```
826 Возвращает SAssignNew(ProgressBar, SStatusBarProgressArea) .OnGetProgressMenuContent(this, &SStatusBar::OnGetProgressBarMenuContent)
```

<a id="sym-1105272"></a>

## SStatusBar::MakeSummonPanelDrawer

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 831 · function

```
TSharedPtr<SWidget> SStatusBar::MakeSummonPanelDrawer(TArray<UStatusBarSubsystem::FTabIdAndButtonLabel> && InTabIdAndLabels)
```

AST · строки 831–951

```
833 Если (InTabIdAndLabels.IsEmpty())
835   Возвращает {}
837 Объявляет — TSharedPtr<SDockTab> ParentTabPtr = ParentTab.Pin();
838 Объявляет — TSharedPtr<FTabManager> TabManager = FGlobalTabmanager::Get()->GetTabManagerForMajorTab(ParentTabPtr);
840 Если (!TabManager || !TabManager->HasPanelDrawer(ParentTabPtr->GetParentWindow()))
842   Возвращает {}
845 Вызывает TabManager->RegisterOnPanelDrawerStateChanges( FTabManager::FOnPanelDrawerStateChanged::FDelegate::CreateSP(this, &SStatusBar::UpdateSummonPanelDrawerArrowRotation) )
851 Объявляет — const float StatusBarHalfHeight = FAppStyle::Get().GetFloat("StatusBar.Height") / 2;
852 Если (!SummonPanelDrawerRoundedBox)
854   Объявляет — FVector4 Radius(StatusBarHalfHeight, 0.f, 0.f, StatusBarHalfHeight);
855   Записывает в SummonPanelDrawerRoundedBox значение MakeUnique<FSlateRoundedBoxBrush>(FStyleColors::Panel, Radius)
858 Объявляет — const bool bOneEntry = InTabIdAndLabels.Num() == 1;
860 Объявляет — TSharedPtr<SHorizontalBox> HorizontalBox;
861 Если (bOneEntry)
863   Записывает в HorizontalBox значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Fill) [ SNew(SBorder) .BorderImage(SummonPanelDrawerRoundedBox.Get()) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("StatusBar.StatusBarButton")) .OnClicked(this, &SStatusBar::ToggleTabInPanelDrawer, InTabIdAndLabels[0].Key) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 2.f)) .VAlign(VAlign_Center) .AutoWidth() [ SAssignNew(PanelDrawerArrow, SImage) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(0.f, 2.f)) [ SNew(STextBlock) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) .Text(InTabIdAndLabels[0].Value) ] ] ] ]
898 Иначе
901   Записывает в HorizontalBox значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Fill) [ SNew(SBorder) .BorderImage(SummonPanelDrawerRoundedBox.Get()) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("StatusBar.StatusBarButton")) .OnClicked(this, &SStatusBar::ClosePanelDrawer) [ SAssignNew(PanelDrawerArrow, SImage) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
921   Объявляет — const FSlateBrush* StatusBarBackground = FAppStyle::Get().GetBrush("Brushes.Panel");
923   Цикл — for (int32 Index = 0; Index < InTabIdAndLabels.Num(); ++Index)
925     Операция — HorizontalBox->AddSlot() .VAlign(VAlign_Fill) .AutoWidth() .Padding(FMargin(1.f, 0.f, 0.f, 0.f)) [ SNew(SBorder) .BorderImage(StatusBarBackground) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("StatusBar.StatusBarButton")) .OnClicked(this, &SStatusBar::ToggleTabInPanelDrawer, InTabIdAndLabels[Index].Key) [ SNew(STextBlock) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) .Text(InTabIdAndLabels[Index].Value) ] ] ]
948 Вызывает UpdateSummonPanelDrawerArrowRotation(*TabManager.Get())
950 Возвращает HorizontalBox
```

<a id="sym-1105273"></a>

## SStatusBar::RegisterDrawer

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 953 · function

```
void SStatusBar::RegisterDrawer(FWidgetDrawerConfig && Drawer,int32 SlotIndex)
```

AST · строки 953–956

```
955 Вызывает WidgetDrawer->RegisterDrawer(MoveTemp(Drawer), SlotIndex)
```

<a id="sym-1105274"></a>

## SStatusBar::UnregisterDrawer

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 958 · function

```
void SStatusBar::UnregisterDrawer(FName DrawerId)
```

Передаёт управление WidgetDrawer->UnregisterDrawer с аргументами DrawerId. Сам вызов записан как отдельная инструкция.

AST · строки 958–961

```
960 Вызывает WidgetDrawer->UnregisterDrawer(DrawerId)
```

<a id="sym-1105275"></a>

## SStatusBar::OpenDrawer

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 963 · function

```
void SStatusBar::OpenDrawer(const FName DrawerId)
```

Передаёт управление WidgetDrawer->OpenDrawer с аргументами DrawerId. Сам вызов записан как отдельная инструкция.

AST · строки 963–966

```
965 Вызывает WidgetDrawer->OpenDrawer(DrawerId)
```

<a id="sym-1105276"></a>

## SStatusBar::DismissDrawer

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 968 · function

```
bool SStatusBar::DismissDrawer(const TSharedPtr<SWidget> & NewlyFocusedWidget)
```

Возвращает результат WidgetDrawer->DismissDrawer с аргументами NewlyFocusedWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 968–971

```
970 Возвращает WidgetDrawer->DismissDrawer(NewlyFocusedWidget)
```

<a id="sym-1105277"></a>

## SStatusBar::CloseDrawerImmediately

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 973 · function

```
void SStatusBar::CloseDrawerImmediately(FName DrawerId)
```

Передаёт управление WidgetDrawer->CloseDrawerImmediately с аргументами DrawerId. Сам вызов записан как отдельная инструкция.

AST · строки 973–976

```
975 Вызывает WidgetDrawer->CloseDrawerImmediately(DrawerId)
```

<a id="sym-1105278"></a>

## SStatusBar::IsDrawerOpened

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 978 · function

```
bool SStatusBar::IsDrawerOpened(const FName DrawerId) const
```

Возвращает результат WidgetDrawer->IsDrawerOpened с аргументами DrawerId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 978–981

```
980 Возвращает WidgetDrawer->IsDrawerOpened(DrawerId)
```

<a id="sym-1105279"></a>

## SStatusBar::IsAnyOtherDrawerOpened

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 983 · function

```
bool SStatusBar::IsAnyOtherDrawerOpened(const FName DrawerId) const
```

Возвращает результат WidgetDrawer->IsAnyOtherDrawerOpened с аргументами DrawerId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 983–986

```
985 Возвращает WidgetDrawer->IsAnyOtherDrawerOpened(DrawerId)
```

<a id="sym-1105280"></a>

## SStatusBar::GetStatusBarName

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 988 · function

```
FName SStatusBar::GetStatusBarName() const
```

Возвращает результат WidgetDrawer->GetDrawerName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 988–991

```
990 Возвращает WidgetDrawer->GetDrawerName()
```

<a id="sym-1105281"></a>

## SStatusBar::GetIconColorAndOpacity

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 993 · function

```
FSlateColor SStatusBar::GetIconColorAndOpacity() const
```

AST · строки 993–996

```
995 Возвращает MessageStack.Num() > 0 ? MessageStack.Top().IconColor.Get() : FSlateColor::UseForeground()
```

<a id="sym-1105282"></a>

## SStatusBar::GetIconBrush

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 998 · function

```
const FSlateBrush * SStatusBar::GetIconBrush() const
```

AST · строки 998–1001

```
1000 Возвращает MessageStack.Num() > 0 ? MessageStack.Top().IconBrush.Get() : FAppStyle::Get().GetBrush("StatusBar.HelpIcon")
```

<a id="sym-1105283"></a>

## SStatusBar::OnDrawerButtonClicked

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 1003 · function

```
FReply SStatusBar::OnDrawerButtonClicked(const FName DrawerId)
```

AST · строки 1003–1015

```
1005 Если (!IsDrawerOpened(DrawerId))
1007   Вызывает OpenDrawer(DrawerId)
1009 Иначе
1011   Вызывает DismissDrawer(nullptr)
1014 Возвращает FReply::Handled()
```

<a id="sym-1105284"></a>

## SStatusBar::RegisterStatusBarMenu

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 1017 · function

```
void SStatusBar::RegisterStatusBarMenu()
```

AST · строки 1017–1027

```
1019 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1020 Если (ToolMenus->IsMenuRegistered(GetToolbarName()))
1022   Завершает вызов без значения
1025 Объявляет — UToolMenu* ToolBar = ToolMenus->RegisterMenu(GetToolbarName(), NAME_None, EMultiBoxType::SlimHorizontalToolBar);
1026 Записывает в ToolBar->StyleName значение "StatusBarToolBar"
```

<a id="sym-1105285"></a>

## SStatusBar::RegisterSourceControlStatus

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 1029 · function

```
void SStatusBar::RegisterSourceControlStatus()
```

AST · строки 1029–1046

```
1032 Вызывает FSourceControlMenuHelpers::CheckSourceControlStatus()
1034 Объявляет — UToolMenu* SourceControlMenu = UToolMenus::Get()->ExtendMenu(GetToolbarName());
1035 Объявляет — FToolMenuSection& Section = SourceControlMenu->FindOrAddSection("SourceControl");
1037 Вызывает Section.AddEntry( FToolMenuEntry::InitWidget( "SourceControl", FSourceControlMenuHelpers::MakeSourceControlStatusWidget(), FText::GetEmpty(), true, false ))
```

<a id="sym-1105286"></a>

## SStatusBar::FindProgressNotification

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 1048 · function

```
FStatusBarProgress * SStatusBar::FindProgressNotification(FProgressNotificationHandle InHandle)
```

AST · строки 1048–1055

```
1050 Возвращает ProgressNotifications.FindByPredicate( [InHandle](const FStatusBarProgress& Progress) { return Progress.Handle == InHandle; })
```

<a id="sym-1105287"></a>

## SStatusBar::FindProgressNotification::__anon7e5359ca0302

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 1052 · function

```
SStatusBar::FindProgressNotification::__anon7e5359ca0302(const FStatusBarProgress& Progress)
```

Лямбда AST · строки 1052–1054

```
1051 Захват лямбды — [InHandle]
1053 Возвращает Progress.Handle == InHandle
```

<a id="sym-1105288"></a>

## SStatusBar::UpdateProgressStatus

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 1057 · function

```
void SStatusBar::UpdateProgressStatus()
```

AST · строки 1057–1113

```
1059 Объявляет — int32 NumIncompleteTasks = 0;
1061 Если (ProgressNotifications.Num())
1063   Объявляет — int32 TotalWorkToDo = 0;
1064   Объявляет — int32 CurrentWorkDone = 0;
1066   Объявляет — bool bShouldAnyProgressBeVisible = false;
1068   Объявляет — double CurrentTime = FPlatformTime::Seconds();
1070   Объявляет — const FStatusBarProgress* LastIncompleteTask = &ProgressNotifications.Last();
1071   Перебор — for (const FStatusBarProgress& Progress : ProgressNotifications)
1073     Обновляет TotalWorkToDo операцией += с Progress.TotalWorkToDo
1074     Обновляет CurrentWorkDone операцией += с Progress.TotalWorkDone
1076     Обновляет bShouldAnyProgressBeVisible операцией |= с ((CurrentTime - Progress.StartTime) >= StatusBarNotificationConstants::NotificationDelay)
1078     Если (Progress.TotalWorkToDo > Progress.TotalWorkDone)
1080       Операция — ++NumIncompleteTasks
1081       Записывает в LastIncompleteTask значение &Progress
1086   Объявляет — const float Percent = TotalWorkToDo > 0 ? (float)CurrentWorkDone / TotalWorkToDo : 1.0f;
1087   Объявляет — FText StatusBarProgressText;
1088   Если (NumIncompleteTasks > 1)
1090     Записывает в StatusBarProgressText значение FText::Format(LOCTEXT("ProgressBarLabel", "{0} (+{1} more)"), LastIncompleteTask->DisplayText, FText::AsNumber(NumIncompleteTasks - 1))
1092   Иначе
1094     Записывает в StatusBarProgressText значение LastIncompleteTask->DisplayText
1097   Обновляет bShouldAnyProgressBeVisible операцией &= с (NumIncompleteTasks > 0)
1099   Если (bShouldAnyProgressBeVisible)
1101     Вызывает OpenProgressBar()
1103     Вызывает ProgressBar->SetPercent(Percent)
1105     Вызывает ProgressBar->SetProgressText(StatusBarProgressText)
1109 Если (NumIncompleteTasks == 0)
1111   Вызывает DismissProgressBar()
```

<a id="sym-1105289"></a>

## SStatusBar::OpenProgressBar

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 1115 · function

```
void SStatusBar::OpenProgressBar()
```

Передаёт управление ProgressBar->OpenProgressBar без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1115–1118

```
1117 Вызывает ProgressBar->OpenProgressBar()
```

<a id="sym-1105290"></a>

## SStatusBar::DismissProgressBar

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 1120 · function

```
void SStatusBar::DismissProgressBar()
```

AST · строки 1120–1124

```
1122 Вызывает ProgressBar->DismissProgressBar()
1123 Вызывает ProgressNotifications.Empty()
```

<a id="sym-1105291"></a>

## SStatusBar::UpdateSummonPanelDrawerArrowRotation

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 1126 · function

```
void SStatusBar::UpdateSummonPanelDrawerArrowRotation(const FTabManager & TabManager)
```

AST · строки 1126–1138

```
1129 Объявляет — TSharedPtr<SDockTab> ParentTabPtr = ParentTab.Pin();
1130 Если (TabManager.IsPanelDrawerOpen(ParentTabPtr->GetParentWindow()))
1132   Вызывает PanelDrawerArrow->SetImage(FAppStyle::Get().GetBrush(TEXT("Icons.ChevronRight")))
1134 Иначе
1136   Вызывает PanelDrawerArrow->SetImage(FAppStyle::Get().GetBrush(TEXT("Icons.ChevronLeft")))
```

<a id="sym-1105292"></a>

## SStatusBar::ToggleTabInPanelDrawer

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 1140 · function

```
FReply SStatusBar::ToggleTabInPanelDrawer(FName TabId)
```

AST · строки 1140–1150

```
1142 Объявляет — TSharedPtr<SDockTab> ParentTabPtr = ParentTab.Pin();
1143 Если (TSharedPtr<FTabManager> TabManager = FGlobalTabmanager::Get()->GetTabManagerForMajorTab(ParentTabPtr))
1145   Объявляет — constexpr bool bForceInPanelDrawer = true;
1146   Вызывает TabManager->TryToggleTabInPanelDrawer(TabId, ParentTabPtr->GetParentWindow(), bForceInPanelDrawer)
1149 Возвращает FReply::Handled()
```

<a id="sym-1105293"></a>

## SStatusBar::ClosePanelDrawer

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 1152 · function

```
FReply SStatusBar::ClosePanelDrawer()
```

AST · строки 1152–1161

```
1154 Объявляет — TSharedPtr<SDockTab> ParentTabPtr = ParentTab.Pin();
1155 Если (TSharedPtr<FTabManager> TabManager = FGlobalTabmanager::Get()->GetTabManagerForMajorTab(ParentTabPtr))
1157   Вызывает TabManager->ClosePanelDrawer(ParentTabPtr->GetParentWindow())
1160 Возвращает FReply::Handled()
```

<a id="sym-1105294"></a>

## SStatusBar::OnGetProgressBarMenuContent

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 1163 · function

```
TSharedRef<SWidget> SStatusBar::OnGetProgressBarMenuContent()
```

AST · строки 1163–1200

```
1165 Объявляет — FMenuBuilder ProgressBarMenu(false, nullptr);
1167 Объявляет — const float StatusBarHeight = FAppStyle::Get().GetFloat("StatusBar.Height");
1169 Цикл — for (int32 ProgressIndex = 0; ProgressIndex < ProgressNotifications.Num(); ++ProgressIndex)
1171   Объявляет — FStatusBarProgress& Progress = ProgressNotifications[ProgressIndex];
1173   Объявляет — FProgressNotificationHandle Handle = Progress.Handle;
1175   Объявляет — const bool bLastProgressBar = (ProgressIndex + 1 == ProgressNotifications.Num());
1177   Объявляет — TSharedRef<SWidget> MenuWidget = SNew(SBox) .Padding(FMargin(8.0f, ProgressIndex == 0 ? 0.0f : 4.0f, 8.0f, bLastProgressBar ? 0.0f : 8.0f)) [ SNew(SStatusBarProgressWidget) .StatusBarProgress_Lambda([this, Handle]() { return FindProgressNotification(Handle); }) ];
1186   Вызывает ProgressBarMenu.AddWidget(MenuWidget, FText::GetEmpty(), false, false)
1188   Если (!bLastProgressBar)
1190     Вызывает ProgressBarMenu.AddWidget(SNew(SSeparator).Thickness(1.0f), FText::GetEmpty(), false, false)
1194 Возвращает SNew(SBox) .WidthOverride((float)ProgressBar->GetDesiredSize().X-8.0f) [ ProgressBarMenu.MakeWidget() ]
```

<a id="sym-1105295"></a>

## SStatusBar::OnGetProgressBarMenuContent::__anon7e5359ca0402

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 1182 · function

```
SStatusBar::OnGetProgressBarMenuContent::__anon7e5359ca0402()
```

Лямбда AST · строки 1182–1182

```
1182 Захват лямбды — [this, Handle]
1182 Возвращает FindProgressNotification(Handle)
```

<a id="sym-1105296"></a>

## SStatusBar::GetToolbarName

Source/Editor/StatusBar/Private/SStatusBar.cpp, строка 1202 · function

```
FName SStatusBar::GetToolbarName() const
```

AST · строки 1202–1205

```
1204 Возвращает FName(*(WidgetDrawer->GetSerializableName() + ".ToolBar"))
```

<a id="sym-1105297"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/StatusBar/Private/SStatusBar.h, строка 11 · prototype

```
DECLARE_DELEGATE_OneParam(FOnStatusBarDrawerTargetHeightChanged,float)
```

Явное объявление · строки 11–11

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnStatusBarDrawerTargetHeightChanged,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1105298"></a>

## FStatusBarMessage::FStatusBarMessage

Source/Editor/StatusBar/Private/SStatusBar.h, строка 36 · prototype

```
FStatusBarMessage::FStatusBarMessage(const TAttribute<FText> & InMessageText,const TAttribute<FText> & InHintText,FStatusBarMessageHandle InHandle)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105255)

<a id="sym-1105299"></a>

## FStatusBarMessage::FStatusBarMessage

Source/Editor/StatusBar/Private/SStatusBar.h, строка 38 · prototype

```
FStatusBarMessage::FStatusBarMessage(const TAttribute<FText> & InMessageText,const TAttribute<FText> & InHintText,FStatusBarMessageHandle InHandle,const TAttribute<const FSlateBrush * > & InIconBrush,const TAttribute<FSlateColor> & InIconColor)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105256)

<a id="sym-1105300"></a>

## FStatusBarProgress::FStatusBarProgress

Source/Editor/StatusBar/Private/SStatusBar.h, строка 51 · function

```
FStatusBarProgress::FStatusBarProgress(FText InDisplayText,double InStartTime,FProgressNotificationHandle InHandle,int32 InTotalWorkToDo)
```

AST · строки 51–57

```
52 Инициализирует — : DisplayText(InDisplayText) , StartTime(InStartTime) , TotalWorkToDo(InTotalWorkToDo) , TotalWorkDone(0) , Handle(InHandle)
57 Пустое тело функции.
```

<a id="sym-1105301"></a>

## SStatusBar::SLATE_BEGIN_ARGS

Source/Editor/StatusBar/Private/SStatusBar.h, строка 68 · function

```
SStatusBar::SLATE_BEGIN_ARGS(SStatusBar)
```

AST · строки 68–69

```
69 Пустое тело функции.
```

<a id="sym-1105302"></a>

## SStatusBar::SLATE_ARGUMENT_DEFAULT

Source/Editor/StatusBar/Private/SStatusBar.h, строка 70 · prototype

```
SStatusBar::SLATE_ARGUMENT_DEFAULT(bool,CreateSourceControlSection)
```

[Одноимённые определения макроса](macros.md#macro-1804)

<a id="sym-1105303"></a>

## SStatusBar::~SStatusBar

Source/Editor/StatusBar/Private/SStatusBar.h, строка 74 · prototype

```
SStatusBar::~SStatusBar()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105253)

<a id="sym-1105304"></a>

## SStatusBar::SupportsKeyboardFocus

Source/Editor/StatusBar/Private/SStatusBar.h, строка 77 · function

```
bool SStatusBar::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 77–77

```
77 Возвращает false
```

<a id="sym-1105305"></a>

## SStatusBar::Construct

Source/Editor/StatusBar/Private/SStatusBar.h, строка 78 · prototype

```
void SStatusBar::Construct(const FArguments & InArgs,FName InStatusBarName,const TSharedRef<SDockTab> InParentTab,TArray<UStatusBarSubsystem::FTabIdAndButtonLabel> && PanelDrawerSummons)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105254)

<a id="sym-1105306"></a>

## SStatusBar::PushMessage

Source/Editor/StatusBar/Private/SStatusBar.h, строка 87 · prototype

```
void SStatusBar::PushMessage(FStatusBarMessageHandle InHandle,const TAttribute<FText> & InMessage,const TAttribute<FText> & InHintText)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105257)

Комментарий исходника

```
Pushes a new status bar message

@param InHandle	A handle to the message for clearing it later
@param InMessage	The message to display
@param InHintText	Optional hint text message.  This message will be highlighted to make it stand out
```

<a id="sym-1105307"></a>

## SStatusBar::PushMessage

Source/Editor/StatusBar/Private/SStatusBar.h, строка 98 · prototype

```
void SStatusBar::PushMessage(FStatusBarMessageHandle InHandle,const TAttribute<FText> & InMessage,const TAttribute<FText> & InHintText,const TAttribute<const FSlateBrush * > & InIconBrush,const TAttribute<FSlateColor> & InIconColor)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105258)

Комментарий исходника

```
Pushes a new status bar message with a custom icon and color

@param InHandle A handle to the message for clearing it later
@param InMessage The message to display
@param InHintText Optional hint text. Highlighted to stand out
@param InIconBrush Custom icon brush. Pass nullptr to use the default help icon
@param InIconColor Color/opacity for the icon, supports dynamic attributes for pulsing effects
```

<a id="sym-1105308"></a>

## SStatusBar::PopMessage

Source/Editor/StatusBar/Private/SStatusBar.h, строка 106 · prototype

```
void SStatusBar::PopMessage(FStatusBarMessageHandle InHandle)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105259)

Комментарий исходника

```
Removes a message from the status bar.  When messages are removed the previous message on the stack (if any) is displayed

@param InHandle	Handle to the status bar message to remove
```

<a id="sym-1105309"></a>

## SStatusBar::ClearAllMessages

Source/Editor/StatusBar/Private/SStatusBar.h, строка 111 · prototype

```
void SStatusBar::ClearAllMessages()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105261)

Комментарий исходника

```
Removes all messages from the status bar
```

<a id="sym-1105310"></a>

## SStatusBar::StartProgressNotification

Source/Editor/StatusBar/Private/SStatusBar.h, строка 119 · prototype

```
void SStatusBar::StartProgressNotification(FProgressNotificationHandle InHandle,FText DisplayText,int32 TotalWorkToDo)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105262)

Комментарий исходника

```
Called when a progress notification begins
@param Handle			Handle to the notification
@param DisplayText		Display text used to describe the type of work to the user
@param TotalWorkToDo		Arbitrary number of work units to perform.
```

<a id="sym-1105311"></a>

## SStatusBar::UpdateProgressNotification

Source/Editor/StatusBar/Private/SStatusBar.h, строка 128 · prototype

```
bool SStatusBar::UpdateProgressNotification(FProgressNotificationHandle InHandle,int32 TotalWorkDone,int32 UpdatedTotalWorkToDo,FText UpdatedDisplayText)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105263)

Комментарий исходника

```
Called when a notification should be updated.
@param InHandle				Handle to the notification that was previously created with StartProgressNotification
@param TotalWorkDone			The total number of work units done for the notification.
@param UpdatedTotalWorkToDo	UpdatedTotalWorkToDo. This value will be 0 if the total work did not change
@param UpdatedDisplayText	Updated display text of the notification. This value will be empty if the text did not change
```

<a id="sym-1105312"></a>

## SStatusBar::CancelProgressNotification

Source/Editor/StatusBar/Private/SStatusBar.h, строка 133 · prototype

```
bool SStatusBar::CancelProgressNotification(FProgressNotificationHandle InHandle)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105264)

Комментарий исходника

```
Called when a notification should be canceled
```

<a id="sym-1105313"></a>

## SStatusBar::GetParentTab

Source/Editor/StatusBar/Private/SStatusBar.h, строка 138 · prototype

```
TSharedPtr<SDockTab> SStatusBar::GetParentTab() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105267)

Комментарий исходника

```
Gets the owning major tab that this status bar is in
```

<a id="sym-1105314"></a>

## SStatusBar::RegisterDrawer

Source/Editor/StatusBar/Private/SStatusBar.h, строка 143 · prototype

```
void SStatusBar::RegisterDrawer(FWidgetDrawerConfig && Drawer,int32 SlotIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105273)

Комментарий исходника

```
Registers a new drawer with this status bar. Registering will add a button to open and close the drawer
```

<a id="sym-1105315"></a>

## SStatusBar::UnregisterDrawer

Source/Editor/StatusBar/Private/SStatusBar.h, строка 151 · prototype

```
void SStatusBar::UnregisterDrawer(FName DrawerId)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105274)

Комментарий исходника

```
Unregisters drawer with the given DrawerId.
This will dismiss the drawer immediately if its opened, and destroy the status bar widget that opens/closes the drawer

@param DrawerId name of the registered drawer to unregister
```

<a id="sym-1105316"></a>

## SStatusBar::OpenDrawer

Source/Editor/StatusBar/Private/SStatusBar.h, строка 158 · prototype

```
void SStatusBar::OpenDrawer(const FName DrawerId)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105275)

Комментарий исходника

```
Opens a drawer

@param DrawerId Name of the registered drawer to open
```

<a id="sym-1105317"></a>

## SStatusBar::DismissDrawer

Source/Editor/StatusBar/Private/SStatusBar.h, строка 166 · prototype

```
bool SStatusBar::DismissDrawer(const TSharedPtr<SWidget> & NewlyFocusedWidget)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105276)

Комментарий исходника

```
Dismisses an open drawer with an animation.  The drawer contents are removed once the animation is complete

@param NewlyFocusedWidget Optional widget to focus 
@return true if any open drawer was dismissed
```

<a id="sym-1105318"></a>

## SStatusBar::CloseDrawerImmediately

Source/Editor/StatusBar/Private/SStatusBar.h, строка 172 · prototype

```
void SStatusBar::CloseDrawerImmediately(FName DrawerId=NAME_None)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105277)

Комментарий исходника

```
Closes a drawer immediately with no closing animation. Needed for when UI is shutting down or to prevent conflicts where a drawer is open in two places at once. 
@param DrawerId The name of the drawer to close. If no name is specified all drawers are closed immediately
```

<a id="sym-1105319"></a>

## SStatusBar::IsDrawerOpened

Source/Editor/StatusBar/Private/SStatusBar.h, строка 175 · prototype

```
bool SStatusBar::IsDrawerOpened(const FName DrawerId) const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105278)

Комментарий исходника

```
Is a specific registered drawer currently open
```

<a id="sym-1105320"></a>

## SStatusBar::IsAnyOtherDrawerOpened

Source/Editor/StatusBar/Private/SStatusBar.h, строка 178 · prototype

```
bool SStatusBar::IsAnyOtherDrawerOpened(const FName DrawerId) const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105279)

Комментарий исходника

```
Is any drawer other than the one specified by DrawerId opened
```

<a id="sym-1105321"></a>

## SStatusBar::GetStatusBarName

Source/Editor/StatusBar/Private/SStatusBar.h, строка 181 · prototype

```
FName SStatusBar::GetStatusBarName() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105280)

Комментарий исходника

```
Get unique name of this status bar
```

<a id="sym-1105322"></a>

## SStatusBar::GetIconColorAndOpacity

Source/Editor/StatusBar/Private/SStatusBar.h, строка 185 · prototype

```
FSlateColor SStatusBar::GetIconColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105281)

<a id="sym-1105323"></a>

## SStatusBar::GetIconBrush

Source/Editor/StatusBar/Private/SStatusBar.h, строка 186 · prototype

```
const FSlateBrush * SStatusBar::GetIconBrush() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105282)

<a id="sym-1105324"></a>

## SStatusBar::GetIconVisibility

Source/Editor/StatusBar/Private/SStatusBar.h, строка 187 · prototype

```
EVisibility SStatusBar::GetIconVisibility() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105266)

<a id="sym-1105325"></a>

## SStatusBar::GetStatusBarMessage

Source/Editor/StatusBar/Private/SStatusBar.h, строка 188 · prototype

```
FText SStatusBar::GetStatusBarMessage() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105268)

<a id="sym-1105326"></a>

## SStatusBar::MakeStatusBarToolBarWidget

Source/Editor/StatusBar/Private/SStatusBar.h, строка 190 · prototype

```
TSharedRef<SWidget> SStatusBar::MakeStatusBarToolBarWidget()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105269)

<a id="sym-1105327"></a>

## SStatusBar::MakeStatusMessageWidget

Source/Editor/StatusBar/Private/SStatusBar.h, строка 191 · prototype

```
TSharedRef<SWidget> SStatusBar::MakeStatusMessageWidget()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105270)

<a id="sym-1105328"></a>

## SStatusBar::MakeProgressBar

Source/Editor/StatusBar/Private/SStatusBar.h, строка 192 · prototype

```
TSharedRef<SWidget> SStatusBar::MakeProgressBar()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105271)

<a id="sym-1105329"></a>

## SStatusBar::MakeSummonPanelDrawer

Source/Editor/StatusBar/Private/SStatusBar.h, строка 193 · prototype

```
TSharedPtr<SWidget> SStatusBar::MakeSummonPanelDrawer(TArray<UStatusBarSubsystem::FTabIdAndButtonLabel> && InTabIdAndLabels)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105272)

<a id="sym-1105330"></a>

## SStatusBar::OnDrawerButtonClicked

Source/Editor/StatusBar/Private/SStatusBar.h, строка 195 · prototype

```
FReply SStatusBar::OnDrawerButtonClicked(const FName DrawerId)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105283)

<a id="sym-1105331"></a>

## SStatusBar::RegisterStatusBarMenu

Source/Editor/StatusBar/Private/SStatusBar.h, строка 197 · prototype

```
void SStatusBar::RegisterStatusBarMenu()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105284)

<a id="sym-1105332"></a>

## SStatusBar::RegisterSourceControlStatus

Source/Editor/StatusBar/Private/SStatusBar.h, строка 198 · prototype

```
void SStatusBar::RegisterSourceControlStatus()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105285)

<a id="sym-1105333"></a>

## SStatusBar::FindProgressNotification

Source/Editor/StatusBar/Private/SStatusBar.h, строка 200 · prototype

```
FStatusBarProgress * SStatusBar::FindProgressNotification(FProgressNotificationHandle InHandle)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105286)

<a id="sym-1105334"></a>

## SStatusBar::UpdateProgressStatus

Source/Editor/StatusBar/Private/SStatusBar.h, строка 202 · prototype

```
void SStatusBar::UpdateProgressStatus()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105288)

<a id="sym-1105335"></a>

## SStatusBar::OpenProgressBar

Source/Editor/StatusBar/Private/SStatusBar.h, строка 203 · prototype

```
void SStatusBar::OpenProgressBar()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105289)

<a id="sym-1105336"></a>

## SStatusBar::DismissProgressBar

Source/Editor/StatusBar/Private/SStatusBar.h, строка 204 · prototype

```
void SStatusBar::DismissProgressBar()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105290)

<a id="sym-1105337"></a>

## SStatusBar::UpdateSummonPanelDrawerArrowRotation

Source/Editor/StatusBar/Private/SStatusBar.h, строка 206 · prototype

```
void SStatusBar::UpdateSummonPanelDrawerArrowRotation(const FTabManager & TabManager)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105291)

<a id="sym-1105338"></a>

## SStatusBar::ToggleTabInPanelDrawer

Source/Editor/StatusBar/Private/SStatusBar.h, строка 207 · prototype

```
FReply SStatusBar::ToggleTabInPanelDrawer(FName TabId)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105292)

<a id="sym-1105339"></a>

## SStatusBar::ClosePanelDrawer

Source/Editor/StatusBar/Private/SStatusBar.h, строка 208 · prototype

```
FReply SStatusBar::ClosePanelDrawer()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105293)

<a id="sym-1105340"></a>

## SStatusBar::OnGetProgressBarMenuContent

Source/Editor/StatusBar/Private/SStatusBar.h, строка 210 · prototype

```
TSharedRef<SWidget> SStatusBar::OnGetProgressBarMenuContent()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105294)

<a id="sym-1105341"></a>

## SStatusBar::GetToolbarName

Source/Editor/StatusBar/Private/SStatusBar.h, строка 212 · prototype

```
FName SStatusBar::GetToolbarName() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105296)

<a id="sym-1105342"></a>

## FSourceControlCommands::ActionList

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 35 · prototype

```
TSharedRef<FUICommandList> FSourceControlCommands::ActionList(new FUICommandList ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1105343"></a>

## FSourceControlCommands::FSourceControlCommands

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 37 · function

```
FSourceControlCommands::FSourceControlCommands()
```

AST · строки 37–45

```
38 Инициализирует — : TCommands<FSourceControlCommands> ( "SourceControl", NSLOCTEXT("Contexts", "SourceControl", "Revision Control"), "LevelEditor", FAppStyle::GetAppStyleSetName() )
45 Пустое тело функции.
```

<a id="sym-1105344"></a>

## FSourceControlCommands::RegisterCommands

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 50 · function

```
void FSourceControlCommands::RegisterCommands()
```

AST · строки 50–129

```
52 Вызывает UI_COMMAND(ConnectToSourceControl, "Connect to Revision Control...", "Connect to a revision control system for tracking changes to your content and levels.", EUserInterfaceActionType::Button, FInputChord())
53 Вызывает UI_COMMAND(ChangeSourceControlSettings, "Change Revision Control Settings...", "Opens a dialog to change revision control settings.", EUserInterfaceActionType::Button, FInputChord())
54 Вызывает UI_COMMAND(ViewChangelists, "View Changes", "Opens a dialog displaying current changes.", EUserInterfaceActionType::Button, FInputChord())
55 Вызывает UI_COMMAND(SubmitContent, "Submit Content", "Opens a dialog with check in options for content and levels.", EUserInterfaceActionType::Button, FInputChord())
56 Вызывает UI_COMMAND(ViewSnapshotHistory, "Open Branch History", "See all the changes that have been made to this branch over time.", EUserInterfaceActionType::Button, FInputChord())
57 Вызывает UI_COMMAND(ViewBranchExplorer, "Open Branch Explorer (Beta)", "See all the branches which this project uses.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Alt, EKeys::B))
58 Вызывает UI_COMMAND(CheckOutModifiedFiles, "Check Out Modified Files", "Opens a dialog to check out any assets which have been modified.", EUserInterfaceActionType::Button, FInputChord())
59 Вызывает UI_COMMAND(RevertAll, "Revert All Files", "Opens a dialog to revert any assets which have been modified.", EUserInterfaceActionType::Button, FInputChord())
61 Вызывает ActionList->MapAction( ConnectToSourceControl, FExecuteAction::CreateStatic(&FSourceControlCommands::ConnectToSourceControl_Clicked) )
66 Вызывает ActionList->MapAction( ChangeSourceControlSettings, FExecuteAction::CreateStatic(&FSourceControlCommands::ConnectToSourceControl_Clicked) )
71 Вызывает ActionList->MapAction( SubmitContent, FExecuteAction::CreateStatic(&FSourceControlCommands::SubmitContent_Clicked), FCanExecuteAction::CreateStatic(&FSourceControlCommands::SubmitContent_CanExecute), FIsActionChecked::CreateLambda([]() { return false; }), FIsActionButtonVisible::CreateStatic(&FSourceControlCommands::SubmitContent_IsVisible) )
80 Вызывает ActionList->MapAction( ViewChangelists, FExecuteAction::CreateStatic(&FSourceControlCommands::ViewChangelists_Clicked), FCanExecuteAction::CreateStatic(&FSourceControlCommands::ViewChangelists_CanExecute), FIsActionChecked::CreateLambda([]() { return false; }), FIsActionButtonVisible::CreateStatic(&FSourceControlCommands::ViewChangelists_IsVisible) )
88 Вызывает ActionList->MapAction( ViewSnapshotHistory, FExecuteAction::CreateStatic(&FSourceControlCommands::ViewSnapshotHistory_Clicked), FCanExecuteAction::CreateStatic(&FSourceControlCommands::ViewSnapshotHistory_CanExecute), FIsActionChecked::CreateLambda([]() { return false; }), FIsActionButtonVisible::CreateStatic(&FSourceControlCommands::ViewSnapshotHistory_IsVisible) )
96 Вызывает ActionList->MapAction( ViewBranchExplorer, FExecuteAction::CreateStatic(&FSourceControlCommands::ViewBranchExplorer_Clicked), FCanExecuteAction::CreateStatic(&FSourceControlCommands::ViewBranchExplorer_CanExecute), FIsActionChecked::CreateLambda([]() { return false; }), FIsActionButtonVisible::CreateStatic(&FSourceControlCommands::ViewBranchExplorer_IsVisible) )
105 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
106 Объявляет — TSharedPtr<FUICommandList> CommandList = LevelEditorModule.GetGlobalLevelEditorActions();
107 Если (CommandList.IsValid())
109   Вызывает CommandList->MapAction( ViewBranchExplorer, FExecuteAction::CreateStatic(&FSourceControlCommands::ViewBranchExplorer_Clicked), FCanExecuteAction::CreateStatic(&FSourceControlCommands::ViewBranchExplorer_CanExecute) )
116 Вызывает ActionList->MapAction( CheckOutModifiedFiles, FExecuteAction::CreateStatic(&FSourceControlCommands::CheckOutModifiedFiles_Clicked), FCanExecuteAction::CreateStatic(&FSourceControlCommands::CheckOutModifiedFiles_CanExecute), FIsActionChecked::CreateLambda([]() { return false; }), FIsActionButtonVisible::CreateStatic(&FSourceControlCommands::CheckOutModifiedFiles_IsVisible) )
124 Вызывает ActionList->MapAction( RevertAll, FExecuteAction::CreateStatic(&FSourceControlCommands::RevertAllModifiedFiles_Clicked), FCanExecuteAction::CreateStatic(&FSourceControlCommands::RevertAllModifiedFiles_CanExecute) )
```

<a id="sym-1105345"></a>

## FSourceControlCommands::RegisterCommands::__anonbe3a6f180102

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 75 · function

```
FSourceControlCommands::RegisterCommands::__anonbe3a6f180102()
```

Лямбда AST · строки 75–75

```
75 Захват лямбды — []
75 Возвращает false
```

<a id="sym-1105346"></a>

## FSourceControlCommands::RegisterCommands::__anonbe3a6f180202

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 84 · function

```
FSourceControlCommands::RegisterCommands::__anonbe3a6f180202()
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — []
84 Возвращает false
```

<a id="sym-1105347"></a>

## FSourceControlCommands::RegisterCommands::__anonbe3a6f180302

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 92 · function

```
FSourceControlCommands::RegisterCommands::__anonbe3a6f180302()
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — []
92 Возвращает false
```

<a id="sym-1105348"></a>

## FSourceControlCommands::RegisterCommands::__anonbe3a6f180402

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 100 · function

```
FSourceControlCommands::RegisterCommands::__anonbe3a6f180402()
```

Лямбда AST · строки 100–100

```
100 Захват лямбды — []
100 Возвращает false
```

<a id="sym-1105349"></a>

## FSourceControlCommands::RegisterCommands::__anonbe3a6f180502

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 120 · function

```
FSourceControlCommands::RegisterCommands::__anonbe3a6f180502()
```

Лямбда AST · строки 120–120

```
120 Захват лямбды — []
120 Возвращает false
```

<a id="sym-1105350"></a>

## FSourceControlCommands::ConnectToSourceControl_Clicked

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 131 · function

```
void FSourceControlCommands::ConnectToSourceControl_Clicked()
```

AST · строки 131–136

```
134 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
135 Вызывает SourceControlModule.ShowLoginDialog(FSourceControlLoginClosed(), ELoginWindowMode::Modeless, EOnLoginWindowStartup::PreserveProvider)
```

<a id="sym-1105351"></a>

## FSourceControlCommands::ViewChangelists_CanExecute

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 138 · function

```
bool FSourceControlCommands::ViewChangelists_CanExecute()
```

AST · строки 138–141

```
140 Возвращает ISourceControlWindowsModule::Get().CanShowChangelistsTab()
```

<a id="sym-1105352"></a>

## FSourceControlCommands::ViewChangelists_IsVisible

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 143 · function

```
bool FSourceControlCommands::ViewChangelists_IsVisible()
```

AST · строки 143–146

```
145 Возвращает ISourceControlModule::Get().GetProvider().UsesChangelists() || ISourceControlModule::Get().GetProvider().UsesUncontrolledChangelists()
```

<a id="sym-1105353"></a>

## FSourceControlCommands::SubmitContent_CanExecute

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 148 · function

```
bool FSourceControlCommands::SubmitContent_CanExecute()
```

Возвращает результат FSourceControlWindows::CanChoosePackagesToCheckIn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает FSourceControlWindows::CanChoosePackagesToCheckIn()
```

<a id="sym-1105354"></a>

## FSourceControlCommands::SubmitContent_IsVisible

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 153 · function

```
bool FSourceControlCommands::SubmitContent_IsVisible()
```

AST · строки 153–168

```
157 Если (ISourceControlModule::Get().GetProvider().UsesChangelists())
159   Возвращает false
162 Если (ISourceControlModule::Get().GetProvider().GetName() == SourceControlProviders::GetUrcProviderName())
164   Возвращает false
167 Возвращает ISourceControlModule::Get().IsEnabled()
```

<a id="sym-1105355"></a>

## FSourceControlCommands::ViewSnapshotHistory_CanExecute

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 170 · function

```
bool FSourceControlCommands::ViewSnapshotHistory_CanExecute()
```

AST · строки 170–173

```
172 Возвращает ISourceControlWindowsModule::Get().CanShowSnapshotHistoryTab()
```

<a id="sym-1105356"></a>

## FSourceControlCommands::ViewSnapshotHistory_IsVisible

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 175 · function

```
bool FSourceControlCommands::ViewSnapshotHistory_IsVisible()
```

AST · строки 175–178

```
177 Возвращает ISourceControlModule::Get().GetProvider().GetName() == SourceControlProviders::GetUrcProviderName()
```

<a id="sym-1105357"></a>

## FSourceControlCommands::ViewBranchExplorer_CanExecute

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 180 · function

```
bool FSourceControlCommands::ViewBranchExplorer_CanExecute()
```

AST · строки 180–183

```
182 Возвращает ISourceControlWindowsModule::Get().CanShowBranchExplorerTab()
```

<a id="sym-1105358"></a>

## FSourceControlCommands::ViewBranchExplorer_IsVisible

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 185 · function

```
bool FSourceControlCommands::ViewBranchExplorer_IsVisible()
```

AST · строки 185–193

```
187 Если (IConsoleManager::Get().FindConsoleObject(TEXT("UnrealRevisionControl.FocusBranchExplorer")) == nullptr)
189   Возвращает false
192 Возвращает ISourceControlModule::Get().GetProvider().GetName() == SourceControlProviders::GetUrcProviderName()
```

<a id="sym-1105359"></a>

## FSourceControlCommands::ViewChangelists_Clicked

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 195 · function

```
void FSourceControlCommands::ViewChangelists_Clicked()
```

AST · строки 195–198

```
197 Вызывает ISourceControlWindowsModule::Get().ShowChangelistsTab()
```

<a id="sym-1105360"></a>

## FSourceControlCommands::SubmitContent_Clicked

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 200 · function

```
void FSourceControlCommands::SubmitContent_Clicked()
```

Передаёт управление FSourceControlWindows::ChoosePackagesToCheckIn без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 200–203

```
202 Вызывает FSourceControlWindows::ChoosePackagesToCheckIn()
```

<a id="sym-1105361"></a>

## FSourceControlCommands::ViewSnapshotHistory_Clicked

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 205 · function

```
void FSourceControlCommands::ViewSnapshotHistory_Clicked()
```

AST · строки 205–208

```
207 Вызывает ISourceControlWindowsModule::Get().ShowSnapshotHistoryTab()
```

<a id="sym-1105362"></a>

## FSourceControlCommands::ViewBranchExplorer_Clicked

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 210 · function

```
void FSourceControlCommands::ViewBranchExplorer_Clicked()
```

AST · строки 210–213

```
212 Вызывает ISourceControlWindowsModule::Get().ShowBranchExplorerTab()
```

<a id="sym-1105363"></a>

## FSourceControlCommands::CheckOutModifiedFiles_CanExecute

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 215 · function

```
bool FSourceControlCommands::CheckOutModifiedFiles_CanExecute()
```

AST · строки 215–225

```
217 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
218 Если (ISourceControlModule::Get().IsEnabled() && ISourceControlModule::Get().GetProvider().IsAvailable())
221   Возвращает FEditorFileUtils::HasDirtyPackages()
224 Возвращает false
```

<a id="sym-1105364"></a>

## FSourceControlCommands::CheckOutModifiedFiles_IsVisible

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 227 · function

```
bool FSourceControlCommands::CheckOutModifiedFiles_IsVisible()
```

AST · строки 227–230

```
229 Возвращает ISourceControlModule::Get().GetProvider().UsesCheckout()
```

<a id="sym-1105365"></a>

## FSourceControlCommands::CheckOutModifiedFiles_Clicked

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 232 · function

```
void FSourceControlCommands::CheckOutModifiedFiles_Clicked()
```

AST · строки 232–243

```
234 Объявляет — TArray<UPackage*> PackagesToSave;
235 Вызывает FEditorFileUtils::GetDirtyPackages(PackagesToSave)
237 Объявляет — FEditorFileUtils::FPromptForCheckoutAndSaveParams SaveParams;
238 Записывает в SaveParams.bCheckDirty значение true
239 Записывает в SaveParams.bPromptToSave значение false
240 Записывает в SaveParams.bIsExplicitSave значение true
242 Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, SaveParams)
```

<a id="sym-1105366"></a>

## FSourceControlCommands::RevertAllModifiedFiles_CanExecute

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 245 · function

```
bool FSourceControlCommands::RevertAllModifiedFiles_CanExecute()
```

AST · строки 245–260

```
249 Если (FUnsavedAssetsTrackerModule::Get().GetUnsavedAssetNum() > 0)
251   Возвращает true
254 Если (FSourceControlWindows::CanChoosePackagesToCheckIn())
256   Возвращает true
259 Возвращает false
```

<a id="sym-1105367"></a>

## FSourceControlCommands::RevertAllModifiedFiles_Clicked

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 262 · function

```
void FSourceControlCommands::RevertAllModifiedFiles_Clicked()
```

AST · строки 262–278

```
264 Объявляет — FText Message = LOCTEXT("RevertAllModifiedFiles", "Are you sure you want to revert all local changes? By proceeding, your local changes will be discarded, and the state of your last synced revision will be restored.");
265 Объявляет — FText Title = LOCTEXT("RevertAllModifiedFiles_Title", "Revert all local changes");
266 Если (FMessageDialog::Open(EAppMsgType::YesNo, EAppReturnType::No, Message, Title) == EAppReturnType::Yes)
268   Объявляет — const bool bPromptUserToSave = false;
269   Объявляет — const bool bSaveMapPackages = true;
270   Объявляет — const bool bSaveContentPackages = true;
271   Объявляет — const bool bFastSave = false;
272   Объявляет — const bool bNotifyNoPackagesSaved = false;
273   Объявляет — const bool bCanBeDeclined = false;
274   Вызывает FEditorFileUtils::SaveDirtyPackages(bPromptUserToSave, bSaveMapPackages, bSaveContentPackages, bFastSave, bNotifyNoPackagesSaved, bCanBeDeclined)
276   Вызывает FSourceControlWindows::RevertAllChangesAndReloadWorld()
```

<a id="sym-1105368"></a>

## FSourceControlMenuHelpers::CheckSourceControlStatus

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 282 · function

```
void FSourceControlMenuHelpers::CheckSourceControlStatus()
```

AST · строки 282–297

```
284 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
285 Если (SourceControlModule.IsEnabled())
287   Объявляет — TSharedRef<FConnect> Operation = ISourceControlOperation::Create<FConnect>();
289   Вызывает Operation->SetEnableInfoLogging(false)
290   Вызывает SourceControlModule.GetProvider().Execute( Operation, EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateStatic(&FSourceControlMenuHelpers::OnSourceControlOperationComplete) )
295   Записывает в QueryState значение EQueryState::Querying
```

<a id="sym-1105369"></a>

## FSourceControlMenuHelpers::OnSourceControlOperationComplete

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 299 · function

```
void FSourceControlMenuHelpers::OnSourceControlOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

Выполняет присваивание QueryState из EQueryState::Queried. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 299–302

```
301 Записывает в QueryState значение EQueryState::Queried
```

<a id="sym-1105370"></a>

## FSourceControlMenuHelpers::GenerateSourceControlMenuContent

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 304 · function

```
TSharedRef<SWidget> FSourceControlMenuHelpers::GenerateSourceControlMenuContent()
```

AST · строки 304–371

```
308 Объявляет — UToolMenu* SourceControlMenu = UToolMenus::Get()->RegisterMenu("StatusBar.ToolBar.SourceControl", NAME_None, EMultiBoxType::Menu, false);
310 Объявляет — FToolMenuSection& Section = SourceControlMenu->AddSection("SourceControlActions", LOCTEXT("SourceControlMenuHeadingActions", "Actions"));
312 Вызывает Section.AddMenuEntry( FSourceControlCommands::Get().ViewChangelists, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.ChangelistsTab") )
319 Вызывает Section.AddMenuEntry( FSourceControlCommands::Get().SubmitContent, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.Submit") )
326 Вызывает Section.AddMenuEntry( FSourceControlCommands::Get().ViewSnapshotHistory, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.Rewind") )
333 Вызывает Section.AddMenuEntry( FSourceControlCommands::Get().ViewBranchExplorer, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.BranchExplorerTab") )
340 Вызывает Section.AddMenuEntry( FSourceControlCommands::Get().CheckOutModifiedFiles, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.CheckOut") )
347 Вызывает Section.AddDynamicEntry("ConnectToSourceControl", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { ISourceControlModule& SourceControlModule = ISourceControlModule::Get(); if (ISourceControlModule::Get().IsEnabled() && ISourceControlModule::Get().GetProvider().IsAvailable()) { InSection.AddMenuEntry( FSourceControlCommands::Get().ChangeSourceControlSettings, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.ChangeSettings") ); } else { InSection.AddMenuEntry( FSourceControlCommands::Get().ConnectToSourceControl, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.Connect") ); } }))
370 Возвращает UToolMenus::Get()->GenerateWidget("StatusBar.ToolBar.SourceControl", FToolMenuContext(FSourceControlCommands::ActionList))
```

<a id="sym-1105371"></a>

## FSourceControlMenuHelpers::GenerateSourceControlMenuContent::__anonbe3a6f180602

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 348 · function

```
FSourceControlMenuHelpers::GenerateSourceControlMenuContent::__anonbe3a6f180602(FToolMenuSection& InSection)
```

Лямбда AST · строки 348–368

```
347 Захват лямбды — []
349 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
350 Если (ISourceControlModule::Get().IsEnabled() && ISourceControlModule::Get().GetProvider().IsAvailable())
352   Вызывает InSection.AddMenuEntry( FSourceControlCommands::Get().ChangeSourceControlSettings, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.ChangeSettings") )
359 Иначе
361   Вызывает InSection.AddMenuEntry( FSourceControlCommands::Get().ConnectToSourceControl, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.Connect") )
```

<a id="sym-1105372"></a>

## FSourceControlMenuHelpers::GenerateCheckInComboButtonContent

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 373 · function

```
TSharedRef<SWidget> FSourceControlMenuHelpers::GenerateCheckInComboButtonContent()
```

AST · строки 373–387

```
375 Объявляет — UToolMenu* SourceControlMenu = UToolMenus::Get()->RegisterMenu("StatusBar.ToolBar.SourceControl.CheckInCombo", NAME_None, EMultiBoxType::Menu, false);
377 Объявляет — FToolMenuSection& Section = SourceControlMenu->AddSection("SourceControlComboActions", LOCTEXT("SourceControlComboMenuHeadingActions", "Actions"));
379 Вызывает Section.AddMenuEntry( FSourceControlCommands::Get().RevertAll, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FRevisionControlStyleManager::Get().GetStyleSetName(), "RevisionControl.Actions.Revert") )
386 Возвращает UToolMenus::Get()->GenerateWidget("StatusBar.ToolBar.SourceControl.CheckInCombo", FToolMenuContext(FSourceControlCommands::ActionList))
```

<a id="sym-1105373"></a>

## FSourceControlMenuHelpers::GetSourceControlStatusText

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 389 · function

```
FText FSourceControlMenuHelpers::GetSourceControlStatusText()
```

AST · строки 389–414

```
391 Если (QueryState == EQueryState::Querying)
393   Возвращает LOCTEXT("SourceControlStatus_Querying", "Contacting Server....")
395 Иначе
397   Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
398   Если (SourceControlModule.IsEnabled())
400     Если (!SourceControlModule.GetProvider().IsAvailable())
402       Возвращает LOCTEXT("SourceControlStatus_Error_ServerUnavailable", "Server Unavailable")
404     Иначе
406       Возвращает LOCTEXT("SourceControlStatus_Available", "Revision Control")
409   Иначе
411     Возвращает LOCTEXT("SourceControlStatus_Error_Off", "Revision Control")
```

<a id="sym-1105374"></a>

## FSourceControlMenuHelpers::GetSourceControlTooltip

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 415 · function

```
FText FSourceControlMenuHelpers::GetSourceControlTooltip()
```

AST · строки 415–425

```
417 Если (QueryState == EQueryState::Querying)
419   Возвращает LOCTEXT("SourceControlUnknown", "Revision control status is unknown")
421 Иначе
423   Возвращает ISourceControlModule::Get().GetProvider().GetStatusText()
```

<a id="sym-1105375"></a>

## FSourceControlMenuHelpers::GetSourceControlIconBadge

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 427 · function

```
const FSlateBrush * FSourceControlMenuHelpers::GetSourceControlIconBadge()
```

AST · строки 427–455

```
429 Если (QueryState == EQueryState::Querying)
431   Возвращает nullptr
433 Иначе
435   Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
436   Если (SourceControlModule.IsEnabled())
438     Если (!SourceControlModule.GetProvider().IsAvailable())
440       Объявляет — static const FSlateBrush* ErrorBrush = FRevisionControlStyleManager::Get().GetBrush("RevisionControl.Icon.WarningBadge");
441       Возвращает ErrorBrush
443     Иначе
445       Объявляет — static const FSlateBrush* OnBrush = FRevisionControlStyleManager::Get().GetBrush("RevisionControl.Icon.ConnectedBadge");
446       Возвращает OnBrush
449   Иначе
451     Объявляет — static const FSlateBrush* OffBrush = nullptr;
452     Возвращает OffBrush
```

<a id="sym-1105376"></a>

## FSourceControlMenuHelpers::MakeSourceControlStatusWidget

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.cpp, строка 457 · function

```
TSharedRef<SWidget> FSourceControlMenuHelpers::MakeSourceControlStatusWidget()
```

AST · строки 457–522

```
459 Объявляет — TSharedRef<SLayeredImage> SourceControlIcon = SNew(SLayeredImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FRevisionControlStyleManager::Get().GetBrush("RevisionControl.Icon"));
464 Вызывает SourceControlIcon->AddLayer(TAttribute<const FSlateBrush*>::CreateStatic(&FSourceControlMenuHelpers::GetSourceControlIconBadge))
466 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ // NOTE: The unsaved can have its own menu extension in the status bar to decouple it from source control, but putting all the buttons in the right order // on the status bar is not deterministic, you need to know the name of the menu that is before or after and the menu is dynamic. Having it here // ensure its position with respect to the source control button. FUnsavedAssetsTrackerModule::Get().MakeUnsavedAssetsStatusBarWidget() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, -5.0f) // Intentional negative padding to make the separator cover the whole status bar vertically [ SNew(SSeparator) .Thickness(2.0f) .Orientation(EOrientation::Orient_Vertical) ] +SHorizontalBox::Slot() .Padding(0.f) [ SNew(SSourceControlControls) .OnGenerateKebabMenu_Static(&FSourceControlMenuHelpers::GenerateCheckInComboButtonContent) ] + SHorizontalBox::Slot() // Source Control Menu .VAlign(VAlign_Center) .AutoWidth() [ SNew(SComboButton) .ContentPadding(FMargin(6.0f, 0.0f)) .ToolTipText_Static(&FSourceControlMenuHelpers::GetSourceControlTooltip) .MenuPlacement(MenuPlacement_AboveAnchor) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SourceControlIcon ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(5, 0, 0, 0)) [ SNew(STextBlock) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) .Text_Static(&FSourceControlMenuHelpers::GetSourceControlStatusText) ] ] .OnGetMenuContent(FOnGetContent::CreateStatic(&FSourceControlMenuHelpers::GenerateSourceControlMenuContent)) ]
```

<a id="sym-1105377"></a>

## FSourceControlCommands::FSourceControlCommands

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.h, строка 17 · prototype

```
FSourceControlCommands::FSourceControlCommands()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105343)

<a id="sym-1105378"></a>

## FSourceControlCommands::RegisterCommands

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.h, строка 22 · prototype

```
void FSourceControlCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105344)

Комментарий исходника

```
Initialize commands
```

<a id="sym-1105379"></a>

## FSourceControlCommands::ConnectToSourceControl_Clicked

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.h, строка 26 · prototype

```
void FSourceControlCommands::ConnectToSourceControl_Clicked()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105350)

<a id="sym-1105380"></a>

## FSourceControlCommands::ViewChangelists_CanExecute

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.h, строка 27 · prototype

```
bool FSourceControlCommands::ViewChangelists_CanExecute()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105351)

<a id="sym-1105381"></a>

## FSourceControlCommands::ViewChangelists_IsVisible

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.h, строка 28 · prototype

```
bool FSourceControlCommands::ViewChangelists_IsVisible()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105352)

<a id="sym-1105382"></a>

## FSourceControlCommands::ViewChangelists_Clicked

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.h, строка 29 · prototype

```
void FSourceControlCommands::ViewChangelists_Clicked()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105359)

<a id="sym-1105383"></a>

## FSourceControlCommands::SubmitContent_CanExecute

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.h, строка 30 · prototype

```
bool FSourceControlCommands::SubmitContent_CanExecute()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105353)

<a id="sym-1105384"></a>

## FSourceControlCommands::SubmitContent_IsVisible

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.h, строка 31 · prototype

```
bool FSourceControlCommands::SubmitContent_IsVisible()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105354)

<a id="sym-1105385"></a>

## FSourceControlCommands::SubmitContent_Clicked

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.h, строка 32 · prototype

```
void FSourceControlCommands::SubmitContent_Clicked()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105360)

<a id="sym-1105386"></a>

## FSourceControlCommands::ViewSnapshotHistory_CanExecute

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.h, строка 33 · prototype

```
bool FSourceControlCommands::ViewSnapshotHistory_CanExecute()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105355)

<a id="sym-1105387"></a>

## FSourceControlCommands::ViewSnapshotHistory_IsVisible

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.h, строка 34 · prototype

```
bool FSourceControlCommands::ViewSnapshotHistory_IsVisible()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105356)

<a id="sym-1105388"></a>

## FSourceControlCommands::ViewSnapshotHistory_Clicked

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.h, строка 35 · prototype

```
void FSourceControlCommands::ViewSnapshotHistory_Clicked()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105361)

<a id="sym-1105389"></a>

## FSourceControlCommands::ViewBranchExplorer_CanExecute

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.h, строка 36 · prototype

```
bool FSourceControlCommands::ViewBranchExplorer_CanExecute()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105357)

<a id="sym-1105390"></a>

## FSourceControlCommands::ViewBranchExplorer_IsVisible

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.h, строка 37 · prototype

```
bool FSourceControlCommands::ViewBranchExplorer_IsVisible()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105358)

<a id="sym-1105391"></a>

## FSourceControlCommands::ViewBranchExplorer_Clicked

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.h, строка 38 · prototype

```
void FSourceControlCommands::ViewBranchExplorer_Clicked()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105362)

<a id="sym-1105392"></a>

## FSourceControlCommands::CheckOutModifiedFiles_CanExecute

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.h, строка 39 · prototype

```
bool FSourceControlCommands::CheckOutModifiedFiles_CanExecute()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105363)

<a id="sym-1105393"></a>

## FSourceControlCommands::CheckOutModifiedFiles_IsVisible

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.h, строка 40 · prototype

```
bool FSourceControlCommands::CheckOutModifiedFiles_IsVisible()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105364)

<a id="sym-1105394"></a>

## FSourceControlCommands::CheckOutModifiedFiles_Clicked

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.h, строка 41 · prototype

```
void FSourceControlCommands::CheckOutModifiedFiles_Clicked()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105365)

<a id="sym-1105395"></a>

## FSourceControlCommands::RevertAllModifiedFiles_CanExecute

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.h, строка 42 · prototype

```
bool FSourceControlCommands::RevertAllModifiedFiles_CanExecute()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105366)

<a id="sym-1105396"></a>

## FSourceControlCommands::RevertAllModifiedFiles_Clicked

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.h, строка 43 · prototype

```
void FSourceControlCommands::RevertAllModifiedFiles_Clicked()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105367)

<a id="sym-1105397"></a>

## FSourceControlMenuHelpers::FSourceControlMenuHelpers

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.h, строка 66 · function

```
FSourceControlMenuHelpers::FSourceControlMenuHelpers()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1105398"></a>

## FSourceControlMenuHelpers::CheckSourceControlStatus

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.h, строка 79 · prototype

```
void FSourceControlMenuHelpers::CheckSourceControlStatus()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105368)

<a id="sym-1105399"></a>

## FSourceControlMenuHelpers::MakeSourceControlStatusWidget

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.h, строка 80 · prototype

```
TSharedRef<SWidget> FSourceControlMenuHelpers::MakeSourceControlStatusWidget()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105376)

<a id="sym-1105400"></a>

## FSourceControlMenuHelpers::OnSourceControlOperationComplete

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.h, строка 83 · prototype

```
void FSourceControlMenuHelpers::OnSourceControlOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105369)

<a id="sym-1105401"></a>

## FSourceControlMenuHelpers::GenerateSourceControlMenuContent

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.h, строка 84 · prototype

```
TSharedRef<SWidget> FSourceControlMenuHelpers::GenerateSourceControlMenuContent()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105370)

<a id="sym-1105402"></a>

## FSourceControlMenuHelpers::GenerateCheckInComboButtonContent

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.h, строка 85 · prototype

```
TSharedRef<SWidget> FSourceControlMenuHelpers::GenerateCheckInComboButtonContent()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105372)

<a id="sym-1105403"></a>

## FSourceControlMenuHelpers::GetSourceControlStatusText

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.h, строка 86 · prototype

```
FText FSourceControlMenuHelpers::GetSourceControlStatusText()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105373)

<a id="sym-1105404"></a>

## FSourceControlMenuHelpers::GetSourceControlTooltip

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.h, строка 87 · prototype

```
FText FSourceControlMenuHelpers::GetSourceControlTooltip()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105374)

<a id="sym-1105405"></a>

## FSourceControlMenuHelpers::GetSourceControlIconBadge

Source/Editor/StatusBar/Private/SourceControlMenuHelpers.h, строка 88 · prototype

```
const FSlateBrush * FSourceControlMenuHelpers::GetSourceControlIconBadge()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105375)

<a id="sym-1105406"></a>

## FStatusBarModule::StartupModule

Source/Editor/StatusBar/Private/StatusBarModule.cpp, строка 9 · prototype

```
void FStatusBarModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-1105407"></a>

## FStatusBarModule::ShutdownModule

Source/Editor/StatusBar/Private/StatusBarModule.cpp, строка 10 · prototype

```
void FStatusBarModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105409)

<a id="sym-1105408"></a>

## IMPLEMENT_MODULE

Source/Editor/StatusBar/Private/StatusBarModule.cpp, строка 13 · function

```
IMPLEMENT_MODULE(FStatusBarModule,StatusBar)
```

Границы Ctags · строки 13–20

```
18 Пустое тело функции.
```

<a id="sym-1105409"></a>

## FStatusBarModule::ShutdownModule

Source/Editor/StatusBar/Private/StatusBarModule.cpp, строка 23 · function

```
void FStatusBarModule::ShutdownModule()
```

AST · строки 23–26

```
24 Пустое тело функции.
```

<a id="sym-1105410"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 37 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogStatusBar,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1105411"></a>

## UE::StatusBarSubsystem::Private::FindParentWindow

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 47 · function

```
TSharedPtr<SWindow> UE::StatusBarSubsystem::Private::FindParentWindow()
```

AST · строки 47–65

```
49 Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().GetActiveTopLevelWindow();
50 Если (!ParentWindow.IsValid())
52   Если (TSharedPtr<SDockTab> ActiveTab = FGlobalTabmanager::Get()->GetActiveTab())
54     Если (TSharedPtr<FTabManager> ActiveTabManager = ActiveTab->GetTabManagerPtr())
56       Если (TSharedPtr<SDockTab> ActiveMajorTab = FGlobalTabmanager::Get()->GetMajorTabForTabManager(ActiveTabManager.ToSharedRef()))
58         Записывает в ParentWindow значение ActiveMajorTab->GetParentWindow()
64 Возвращает ParentWindow
```

<a id="sym-1105412"></a>

## UE::StatusBarSubsystem::Private::FindParentWindowBehindNotification

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 67 · function

```
TSharedPtr<SWindow> UE::StatusBarSubsystem::Private::FindParentWindowBehindNotification()
```

AST · строки 67–90

```
69 Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().GetActiveTopLevelWindow();
70 Если (!ParentWindow.IsValid())
72   Если (TSharedPtr<SDockTab> ActiveTab = FGlobalTabmanager::Get()->GetActiveTab())
74     Если (TSharedPtr<FTabManager> ActiveTabManager = ActiveTab->GetTabManagerPtr())
76       Если (TSharedPtr<SDockTab> ActiveMajorTab = FGlobalTabmanager::Get()->GetMajorTabForTabManager(ActiveTabManager.ToSharedRef()))
78         Записывает в ParentWindow значение ActiveMajorTab->GetParentWindow()
83 Иначе
83   Если (ParentWindow->GetType() == EWindowType::Notification)
86     Записывает в ParentWindow значение FSlateApplication::Get().GetActiveTopLevelRegularWindow()
89 Возвращает ParentWindow
```

<a id="sym-1105413"></a>

## UE::StatusBarSubsystem::Private::CreatePanelDrawerSummonsData

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 92 · function

```
TArray<UStatusBarSubsystem::FTabIdAndButtonLabel> UE::StatusBarSubsystem::Private::CreatePanelDrawerSummonsData(const TSharedRef<SDockTab> & InParentDockTab,UStatusBarSubsystem::FRegisterPanelDrawerSummonDelegate & InPanelDrawerSummonsDelegate)
```

AST · строки 92–117

```
95 Если (TConsoleVariableData<bool>* EnablePanelDrawer = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("EnablePanelDrawer")))
97   Если (!EnablePanelDrawer->GetValueOnGameThread())
99     Возвращает {}
103 Объявляет — TSharedPtr<FTabManager> TabManager = InParentDockTab->GetTabManagerPtr();
104 Если (InParentDockTab->GetTabRole() == ETabRole::MajorTab)
106   Записывает в TabManager значение FGlobalTabmanager::Get()->GetTabManagerForMajorTab(InParentDockTab)
109 Если (!TabManager || !TabManager->HasPanelDrawer(InParentDockTab->GetParentWindow()))
111   Возвращает {}
114 Объявляет — TArray<UStatusBarSubsystem::FTabIdAndButtonLabel> PanelDrawerSummons;
115 Вызывает InPanelDrawerSummonsDelegate.Broadcast(PanelDrawerSummons, InParentDockTab)
116 Возвращает PanelDrawerSummons
```

<a id="sym-1105414"></a>

## SNewUserTipNotification::SLATE_BEGIN_ARGS

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 124 · function

```
SNewUserTipNotification::SLATE_BEGIN_ARGS(SNewUserTipNotification)
```

AST · строки 124–125

```
125 Пустое тело функции.
```

<a id="sym-1105415"></a>

## SNewUserTipNotification::SNewUserTipNotification

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 128 · function

```
SLATE_END_ARGS () SNewUserTipNotification::SNewUserTipNotification()
```

AST · строки 128–131

```
129 Инициализирует — : NewBadgeBrush(FStyleColors::Success) , KeybindBackgroundBrush(FLinearColor::Transparent, 6.0f, FStyleColors::ForegroundHover, 1.5f)
131 Пустое тело функции.
```

<a id="sym-1105416"></a>

## SNewUserTipNotification::Show

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 133 · function

```
void SNewUserTipNotification::Show(TSharedPtr<SWindow> InParentWindow)
```

AST · строки 133–151

```
135 Если (!ActiveNotification.IsValid())
137   Объявляет — TSharedRef<SNewUserTipNotification> ActiveNotificationRef = SNew(SNewUserTipNotification);
140   Записывает в ActiveNotification значение ActiveNotificationRef
141   Записывает в ParentWindow значение InParentWindow
142   Операция — InParentWindow->AddOverlaySlot() .VAlign(VAlign_Bottom) .HAlign(HAlign_Left) .Padding(FMargin(20.0f, 20.0f, 10.0f, 50.f)) [ ActiveNotificationRef ]
```

<a id="sym-1105417"></a>

## SNewUserTipNotification::Dismiss

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 153 · function

```
void SNewUserTipNotification::Dismiss()
```

AST · строки 153–164

```
155 Объявляет — TSharedPtr<SNewUserTipNotification> ActiveNotificationPin = ActiveNotification.Pin();
156 Если (ParentWindow.IsValid() && ActiveNotificationPin.IsValid())
158   Вызывает ParentWindow.Pin()->RemoveOverlaySlot(ActiveNotificationPin.ToSharedRef())
161 Вызывает ParentWindow.Reset()
163 Вызывает ActiveNotification.Reset()
```

<a id="sym-1105418"></a>

## SNewUserTipNotification::Construct

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 166 · function

```
void SNewUserTipNotification::Construct(const FArguments & InArgs)
```

AST · строки 166–275

```
168 Операция — ChildSlot [ SNew(SBox) .WidthOverride(350.0f) .HeightOverride(128.0f) [ SNew(SNotificationBackground) .Padding(FMargin(16, 8)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 6.0f, 0.0f, 0.0f) .VAlign(VAlign_Top) .AutoWidth() [ SNew(SBorder) .Padding(FMargin(11,4)) .BorderImage(&NewBadgeBrush) .ForegroundColor(FStyleColors::ForegroundInverted) [ SNew(STextBlock) .Text(LOCTEXT("NewBadge", "New")) .TextStyle(FAppStyle::Get(), "SmallButtonText") .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(16.0f, 8.0f, 0.0f, 0.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("NotificationList.FontBold")) .Text(LOCTEXT("ContentDrawerTipTitle", "Content Drawer")) .ColorAndOpacity(FStyleColors::ForegroundHover) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 12.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBorder) .Padding(FMargin(20, 4)) .BorderImage(&KeybindBackgroundBrush) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "DialogButtonText") .Text(FGlobalEditorCommonCommands::Get().OpenContentBrowserDrawer->GetActiveChord(EMultipleKeyBindingIndex::Primary)->GetModifierText(FText::GetEmpty())) .ColorAndOpacity(FStyleColors::ForegroundHover) ] ] + SHorizontalBox::Slot() .Padding(8.0f, 0.0f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Plus")) .ColorAndOpacity(FStyleColors::ForegroundHover) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBorder) .Padding(FMargin(20, 4)) .BorderImage(&KeybindBackgroundBrush) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "DialogButtonText") .Text(FGlobalEditorCommonCommands::Get().OpenContentBrowserDrawer->GetActiveChord(EMultipleKeyBindingIndex::Primary)->Key.GetDisplayName(false)) .ColorAndOpacity(FStyleColors::ForegroundHover) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 12.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("ContentDrawerTipDesc", "Summon the content browser in\ncollapsable drawer.")) .ColorAndOpacity(FStyleColors::Foreground) ] ] + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 0.0f, 0.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Top) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked_Lambda([]() { SNewUserTipNotification::Dismiss(); return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.X")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] ]
```

<a id="sym-1105419"></a>

## SNewUserTipNotification::Construct::__anon6e6573060102

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 265 · function

```
SNewUserTipNotification::Construct::__anon6e6573060102()
```

Лямбда AST · строки 265–265

```
265 Захват лямбды — []
265 Вызывает SNewUserTipNotification::Dismiss()
265 Возвращает FReply::Handled()
```

<a id="sym-1105420"></a>

## UStatusBarSubsystem::Initialize

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 288 · function

```
void UStatusBarSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 288–306

```
290 Вызывает FSourceControlCommands::Register()
292 Объявляет — IMainFrameModule& MainFrameModule = IMainFrameModule::Get();
293 Если (MainFrameModule.IsWindowInitialized())
295   Вызывает CreateAndShowNewUserTipIfNeeded(MainFrameModule.GetParentWindow(), false)
296   Вызывает CreateAndShowOneTimeIndustryQueryIfNeeded(MainFrameModule.GetParentWindow(), false)
298 Иначе
300   Вызывает MainFrameModule.OnMainFrameCreationFinished().AddUObject(this, &UStatusBarSubsystem::CreateAndShowNewUserTipIfNeeded)
301   Вызывает MainFrameModule.OnMainFrameCreationFinished().AddUObject(this, &UStatusBarSubsystem::CreateAndShowOneTimeIndustryQueryIfNeeded)
305 Вызывает FSlateNotificationManager::Get().SetProgressNotificationHandler(this)
```

<a id="sym-1105421"></a>

## UStatusBarSubsystem::Deinitialize

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 308 · function

```
void UStatusBarSubsystem::Deinitialize()
```

AST · строки 308–316

```
310 Вызывает FSourceControlCommands::Unregister()
312 Вызывает FSlateNotificationManager::Get().SetProgressNotificationHandler(nullptr)
314 Вызывает StatusBarContentBrowser.Reset()
315 Вызывает StatusBarOutputLog.Reset()
```

<a id="sym-1105422"></a>

## UStatusBarSubsystem::ToggleDebugConsole

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 318 · function

```
bool UStatusBarSubsystem::ToggleDebugConsole(TSharedRef<SWindow> ParentWindow,bool bAlwaysToggleDrawer)
```

AST · строки 318–384

```
320 Объявляет — bool bToggledSuccessfully = false;
322 Объявляет — FOutputLogModule& OutputLogModule = FModuleManager::Get().LoadModuleChecked<FOutputLogModule>("OutputLog");
326 Объявляет — TSharedPtr<SDockTab> MainOutputLogTab = OutputLogModule.GetOutputLogTab();
328 Объявляет — const bool bCycleToOutputLogDrawer = OutputLogModule.ShouldCycleToOutputLogDrawer() || bAlwaysToggleDrawer;
330 Перебор — for (const TPair<FName, FStatusBarData>& StatusBar : StatusBars)
332   Объявляет — const FStatusBarData& SBData = StatusBar.Value;
333   Если (TSharedPtr<SStatusBar> StatusBarPinned = SBData.StatusBarWidget.Pin())
335     Объявляет — TSharedPtr<SDockTab> ParentTab = StatusBarPinned->GetParentTab();
336     Если (ParentTab && ParentTab->IsForeground() && ParentTab->GetParentWindow() == ParentWindow)
338       Объявляет — FWidgetPath ConsoleEditBoxPath;
339       Если (FSlateApplication::Get().GeneratePathToWidgetUnchecked(SBData.ConsoleEditBox.ToSharedRef(), ConsoleEditBoxPath))
341         Если (bAlwaysToggleDrawer && MainOutputLogTab && MainOutputLogTab->GetTabManagerPtr() && MainOutputLogTab->GetTabManagerPtr()->GetOwnerTab() == ParentTab)
343           Вызывает OutputLogModule.FocusOutputLogConsoleBox(OutputLogModule.GetOutputLog().ToSharedRef())
345         Иначе
351           Если (StatusBarPinned->IsDrawerOpened(StatusBarDrawerIds::OutputLog))
353             Вызывает StatusBarPinned->DismissDrawer(nullptr)
355           Иначе
355             Если (SBData.ConsoleEditBox->HasKeyboardFocus() || bAlwaysToggleDrawer)
357               Если (bCycleToOutputLogDrawer)
359                 Вызывает StatusBarPinned->OpenDrawer(StatusBarDrawerIds::OutputLog)
361               Иначе
364                 Вызывает FSlateApplication::Get().SetKeyboardFocus(PreviousKeyboardFocusedWidget.Pin(), EFocusCause::SetDirectly)
365                 Вызывает PreviousKeyboardFocusedWidget.Reset()
368             Иначе
371               Записывает в PreviousKeyboardFocusedWidget значение FSlateApplication::Get().GetKeyboardFocusedWidget()
372               Вызывает FSlateApplication::Get().SetKeyboardFocus(ConsoleEditBoxPath, EFocusCause::SetDirectly)
376         Записывает в bToggledSuccessfully значение true
377         Выходит из ближайшего цикла или switch — break;
383 Возвращает bToggledSuccessfully
```

<a id="sym-1105423"></a>

## UStatusBarSubsystem::OpenContentBrowserDrawer

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 386 · function

```
bool UStatusBarSubsystem::OpenContentBrowserDrawer()
```

Возвращает результат TriggerContentBrowser с аргументами EDrawerTriggerMode::Open. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–389

```
388 Возвращает TriggerContentBrowser(EDrawerTriggerMode::Open)
```

<a id="sym-1105424"></a>

## UStatusBarSubsystem::ToggleContentBrowserDrawer

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 391 · function

```
bool UStatusBarSubsystem::ToggleContentBrowserDrawer()
```

Возвращает результат TriggerContentBrowser с аргументами EDrawerTriggerMode::Toggle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–394

```
393 Возвращает TriggerContentBrowser(EDrawerTriggerMode::Toggle)
```

<a id="sym-1105425"></a>

## UStatusBarSubsystem::DismissContentBrowserDrawer

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 396 · function

```
bool UStatusBarSubsystem::DismissContentBrowserDrawer()
```

Возвращает результат TriggerContentBrowser с аргументами EDrawerTriggerMode::Dismiss. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–399

```
398 Возвращает TriggerContentBrowser(EDrawerTriggerMode::Dismiss)
```

<a id="sym-1105426"></a>

## UStatusBarSubsystem::OpenOutputLogDrawer

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 401 · function

```
bool UStatusBarSubsystem::OpenOutputLogDrawer()
```

AST · строки 401–412

```
403 Объявляет — TSharedPtr<SWindow> ParentWindow = UE::StatusBarSubsystem::Private::FindParentWindowBehindNotification();
405 Если (ParentWindow.IsValid() && ParentWindow->GetType() == EWindowType::Normal)
407   Объявляет — constexpr bool bAlwaysToggleDrawer = true;
408   Возвращает ToggleDebugConsole(ParentWindow.ToSharedRef(), bAlwaysToggleDrawer)
411 Возвращает false
```

<a id="sym-1105427"></a>

## UStatusBarSubsystem::TryToggleDrawer

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 414 · function

```
bool UStatusBarSubsystem::TryToggleDrawer(const FName DrawerId)
```

AST · строки 414–447

```
416 Объявляет — bool bToggledSuccessfully = false;
418 Объявляет — TSharedPtr<SWindow> ParentWindow = UE::StatusBarSubsystem::Private::FindParentWindowBehindNotification();
420 Если (ParentWindow.IsValid() && ParentWindow->GetType() == EWindowType::Normal)
422   Перебор — for (const TPair<FName, FStatusBarData>& StatusBar : StatusBars)
424     Объявляет — const FStatusBarData& SBData = StatusBar.Value;
425     Если (TSharedPtr<SStatusBar> StatusBarPinned = SBData.StatusBarWidget.Pin())
427       Объявляет — TSharedPtr<SDockTab> ParentTab = StatusBarPinned->GetParentTab();
428       Если (ParentTab && ParentTab->IsForeground() && ParentTab->GetParentWindow() == ParentWindow)
430         Если (StatusBarPinned->IsDrawerOpened(DrawerId))
432           Вызывает StatusBarPinned->DismissDrawer(nullptr)
434         Иначе
436           Вызывает StatusBarPinned->OpenDrawer(DrawerId)
439         Записывает в bToggledSuccessfully значение true
440         Выходит из ближайшего цикла или switch — break;
446 Возвращает bToggledSuccessfully
```

<a id="sym-1105428"></a>

## UStatusBarSubsystem::ForceDismissDrawer

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 449 · function

```
bool UStatusBarSubsystem::ForceDismissDrawer()
```

AST · строки 449–461

```
451 Объявляет — bool bWasDismissed = false;
452 Перебор — for (const TPair<FName, FStatusBarData>& StatusBar : StatusBars)
454   Если (TSharedPtr<SStatusBar> StatusBarPinned = StatusBar.Value.StatusBarWidget.Pin())
456     Обновляет bWasDismissed операцией |= с StatusBarPinned->DismissDrawer(nullptr)
460 Возвращает bWasDismissed
```

<a id="sym-1105429"></a>

## UStatusBarSubsystem::TriggerContentBrowser

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 463 · function

```
bool UStatusBarSubsystem::TriggerContentBrowser(EDrawerTriggerMode DrawerTriggerMode)
```

AST · строки 463–509

```
465 Объявляет — TSharedPtr<SWindow> ParentWindow = UE::StatusBarSubsystem::Private::FindParentWindowBehindNotification();
467 Если (!ParentWindow)
469   Возвращает false
472 Объявляет — bool bWasAlreadyOpened = false;
474 Вызывает SNewUserTipNotification::Dismiss()
476 Перебор — for (const TPair<FName, FStatusBarData>& StatusBar : StatusBars)
478   Если (TSharedPtr<SStatusBar> StatusBarPinned = StatusBar.Value.StatusBarWidget.Pin())
480     Если (StatusBarPinned->IsDrawerOpened(StatusBarDrawerIds::ContentBrowser))
482       Объявляет — TSharedPtr<SDockTab> ParentTab = StatusBarPinned->GetParentTab();
483       Если (ParentTab && ParentTab->IsForeground() && ParentTab->GetParentWindow() == ParentWindow)
485         Если (EnumHasAllFlags(DrawerTriggerMode, EDrawerTriggerMode::Dismiss))
487           Вызывает StatusBarPinned->DismissDrawer(nullptr)
490         Записывает в bWasAlreadyOpened значение true
496 Если (!bWasAlreadyOpened && EnumHasAllFlags(DrawerTriggerMode, EDrawerTriggerMode::Open))
498   Объявляет — TWeakPtr<SWindow> WeakWindow = ParentWindow;
499   Вызывает GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateWeakLambda(this, [this, WeakWindow]() { if (TSharedPtr<SWindow> Window = WeakWindow.Pin()) { HandleDeferredOpenContentBrowser(Window); } }))
508 Возвращает true
```

<a id="sym-1105430"></a>

## UStatusBarSubsystem::TriggerContentBrowser::__anon6e6573060202

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 500 · function

```
UStatusBarSubsystem::TriggerContentBrowser::__anon6e6573060202()
```

Лямбда AST · строки 500–505

```
499 Захват лямбды — [this, WeakWindow]
501 Если (TSharedPtr<SWindow> Window = WeakWindow.Pin())
503   Вызывает HandleDeferredOpenContentBrowser(Window)
```

<a id="sym-1105431"></a>

## UStatusBarSubsystem::MakeStatusBarWidget

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 511 · function

```
TSharedRef<SWidget> UStatusBarSubsystem::MakeStatusBarWidget(FName StatusBarName,const TSharedRef<SDockTab> & InParentTab,UE::Editor::Toolbars::ECreateStatusBarOptions CreateStatusBarOptions)
```

AST · строки 511–621

```
513 Объявляет — using namespace UE::Editor::Toolbars;
515 Вызывает LLM_SCOPE(ELLMTag::UI)
517 Вызывает CreateContentBrowserIfNeeded()
519 Объявляет — TArray<UStatusBarSubsystem::FTabIdAndButtonLabel> PanelDrawerSummons = UE::StatusBarSubsystem::Private::CreatePanelDrawerSummonsData(InParentTab, RegisteredPanelDrawerSummons);
521 Объявляет — TSharedRef<SStatusBar> StatusBar = SNew(SStatusBar, StatusBarName, InParentTab, MoveTemp(PanelDrawerSummons)) .CreateSourceControlSection(!EnumHasAnyFlags(CreateStatusBarOptions, ECreateStatusBarOptions::HideSourceControl));
525 Если (!EnumHasAnyFlags(CreateStatusBarOptions, UE::Editor::Toolbars::ECreateStatusBarOptions::HideContentBrowser))
527   Объявляет — FWidgetDrawerConfig ContentBrowserDrawer(StatusBarDrawerIds::ContentBrowser);
528   Вызывает ContentBrowserDrawer.GetDrawerContentDelegate.BindUObject(this, &UStatusBarSubsystem::OnGetContentBrowser)
529   Вызывает ContentBrowserDrawer.OnDrawerOpenedDelegate.BindUObject(this, &UStatusBarSubsystem::OnContentBrowserOpened)
530   Вызывает ContentBrowserDrawer.OnDrawerDismissedDelegate.BindUObject(this, &UStatusBarSubsystem::OnContentBrowserDismissed)
531   Записывает в ContentBrowserDrawer.ButtonText значение LOCTEXT("StatusBar_ContentBrowserButton", "Content Drawer")
532   Записывает в ContentBrowserDrawer.ToolTipText значение FText::Format(LOCTEXT("StatusBar_ContentBrowserDrawerToolTip", "Opens a temporary content browser above this status which will dismiss when it loses focus ({0})"), FGlobalEditorCommonCommands::Get().OpenContentBrowserDrawer->GetInputText())
533   Записывает в ContentBrowserDrawer.Icon значение FAppStyle::Get().GetBrush("ContentBrowser.TabIcon")
535   Перебор — for (const TUniquePtr<IGlobalStatusBarExtension>& Extension : GlobalStatusBarExtensions)
537     Вызывает Extension->ExtendContentBrowserDrawer(ContentBrowserDrawer)
540   Вызывает StatusBar->RegisterDrawer(MoveTemp(ContentBrowserDrawer))
543 Объявляет — FOutputLogModule& OutputLogModule = FModuleManager::Get().LoadModuleChecked<FOutputLogModule>("OutputLog");
545 Объявляет — TWeakPtr<SStatusBar> StatusBarWeakPtr = StatusBar;
547 Объявляет — TSharedPtr<SMultiLineEditableTextBox> ConsoleEditBox;
548 Если (!EnumHasAnyFlags(CreateStatusBarOptions, UE::Editor::Toolbars::ECreateStatusBarOptions::HideOutputLog))
550   Объявляет — FSimpleDelegate OnConsoleClosed = FSimpleDelegate::CreateUObject(this, &UStatusBarSubsystem::OnDebugConsoleClosed, StatusBarWeakPtr);
551   Объявляет — FSimpleDelegate OnConsoleCommandExecuted;
554   Объявляет — TSharedPtr<SWidget> OutputLog;
556   Объявляет — TSharedRef<SWidget> ConsoleInputBox = OutputLogModule.MakeConsoleInputBox(ConsoleEditBox, OnConsoleClosed, OnConsoleCommandExecuted);
558   Объявляет — auto IsConsoleInputBoxBorderVisible = [ConsoleInputBoxWeak = ConsoleInputBox.ToWeakPtr()]() { if (TSharedPtr<SWidget> ConsoleInputBox = ConsoleInputBoxWeak.Pin()) { FSlateAttributeMetaData::UpdateOnlyVisibilityAttributes(*ConsoleInputBox, FSlateAttributeMetaData::EInvalidationPermission::AllowInvalidationIfConstructed); if (ConsoleInputBox->GetVisibility() == EVisibility::Collapsed) { return EVisibility::Collapsed; } } return EVisibility::Visible; };
571   Записывает в OutputLog значение SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .VAlign(VAlign_Center) .Padding(FMargin(6.0f, 0.0f)) .Visibility(MakeAttributeLambda(IsConsoleInputBoxBorderVisible)) [ SNew(SBox) [ ConsoleInputBox ] ]
585   Объявляет — FWidgetDrawerConfig OutputLogDrawer(StatusBarDrawerIds::OutputLog);
587   Вызывает OutputLogDrawer.GetDrawerContentDelegate.BindUObject(this, &UStatusBarSubsystem::OnGetOutputLog)
588   Вызывает OutputLogDrawer.OnDrawerOpenedDelegate.BindUObject(this, &UStatusBarSubsystem::OnOutputLogOpened)
589   Вызывает OutputLogDrawer.OnDrawerDismissedDelegate.BindUObject(this, &UStatusBarSubsystem::OnOutputLogDismised)
590   Записывает в OutputLogDrawer.CustomWidget значение OutputLog
592   Записывает в OutputLogDrawer.ButtonText значение LOCTEXT("StatusBar_OutputLogButton", "Output Log")
593   Записывает в OutputLogDrawer.ToolTipText значение FText::Format(LOCTEXT("StatusBar_OutputLogButtonTip", "Opens the output log drawer. ({0}) cycles between focusing the console command box, opening the output log drawer, and closing it.\nThe output log drawer may also be toggled directly with ({1})"), FGlobalEditorCommonCommands::Get().OpenConsoleCommandBox->GetInputText(), FGlobalEditorCommonCommands::Get().OpenOutputLogDrawer->GetInputText())
594   Записывает в OutputLogDrawer.Icon значение FAppStyle::Get().GetBrush("Log.TabIcon")
596   Перебор — for (const TUniquePtr<IGlobalStatusBarExtension>& Extension : GlobalStatusBarExtensions)
598     Вызывает Extension->ExtendOutputLogDrawer(OutputLogDrawer)
601   Вызывает StatusBar->RegisterDrawer(MoveTemp(OutputLogDrawer))
606 Цикл — for (auto It = StatusBars.CreateIterator(); It; ++It)
608   Если (!It.Value().StatusBarWidget.IsValid())
610     Вызывает It.RemoveCurrent()
614 Объявляет — FStatusBarData StatusBarData;
615 Записывает в StatusBarData.StatusBarWidget значение StatusBar
616 Записывает в StatusBarData.ConsoleEditBox значение ConsoleEditBox ? ConsoleEditBox : SNullWidget::NullWidget.ToSharedPtr()
618 Вызывает StatusBars.Add(StatusBarName, StatusBarData)
620 Возвращает StatusBar
```

<a id="sym-1105432"></a>

## UStatusBarSubsystem::MakeStatusBarWidget::__anon6e6573060302

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 559 · function

```
UStatusBarSubsystem::MakeStatusBarWidget::__anon6e6573060302()
```

Лямбда AST · строки 559–569

```
558 Захват лямбды — [ConsoleInputBoxWeak = ConsoleInputBox.ToWeakPtr()]
560 Если (TSharedPtr<SWidget> ConsoleInputBox = ConsoleInputBoxWeak.Pin())
562   Вызывает FSlateAttributeMetaData::UpdateOnlyVisibilityAttributes(*ConsoleInputBox, FSlateAttributeMetaData::EInvalidationPermission::AllowInvalidationIfConstructed)
563   Если (ConsoleInputBox->GetVisibility() == EVisibility::Collapsed)
565     Возвращает EVisibility::Collapsed
568 Возвращает EVisibility::Visible
```

<a id="sym-1105433"></a>

## UStatusBarSubsystem::ActiveWindowHasStatusBar

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 623 · function

```
bool UStatusBarSubsystem::ActiveWindowHasStatusBar() const
```

AST · строки 623–643

```
625 Объявляет — TSharedPtr<SWindow> ParentWindow = UE::StatusBarSubsystem::Private::FindParentWindow();
627 Если (ParentWindow.IsValid() && ParentWindow->GetType() == EWindowType::Normal)
629   Перебор — for (const TPair<FName, FStatusBarData>& StatusBar : StatusBars)
631     Если (TSharedPtr<SStatusBar> StatusBarPinned = StatusBar.Value.StatusBarWidget.Pin())
633       Объявляет — TSharedPtr<SDockTab> ParentTab = StatusBarPinned->GetParentTab();
634       Если (ParentTab && ParentTab->IsForeground() && ParentTab->GetParentWindow() == ParentWindow)
636         Возвращает true
642 Возвращает false
```

<a id="sym-1105434"></a>

## UStatusBarSubsystem::ActiveWindowBehindNotificationHasStatusBar

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 648 · function

```
bool UStatusBarSubsystem::ActiveWindowBehindNotificationHasStatusBar()
```

AST · строки 648–668

```
650 Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().GetActiveTopLevelRegularWindow();
653 Если (ParentWindow.IsValid() && ParentWindow->GetType() == EWindowType::Normal)
655   Перебор — for (const TPair<FName, FStatusBarData>& StatusBar : StatusBars)
657     Если (TSharedPtr<SStatusBar> StatusBarPinned = StatusBar.Value.StatusBarWidget.Pin())
659       Объявляет — TSharedPtr<SDockTab> ParentTab = StatusBarPinned->GetParentTab();
660       Если (ParentTab && ParentTab->IsForeground() && ParentTab->GetParentWindow() == ParentWindow)
662         Возвращает true
667 Возвращает false
```

<a id="sym-1105435"></a>

## UStatusBarSubsystem::RegisterDrawer

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 670 · function

```
void UStatusBarSubsystem::RegisterDrawer(FName StatusBarName,FWidgetDrawerConfig && Drawer,int32 SlotIndex)
```

AST · строки 670–676

```
672 Если (TSharedPtr<SStatusBar> StatusBar = GetStatusBar(StatusBarName))
674   Вызывает StatusBar->RegisterDrawer(MoveTemp(Drawer), SlotIndex)
```

<a id="sym-1105436"></a>

## UStatusBarSubsystem::UnregisterDrawer

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 678 · function

```
void UStatusBarSubsystem::UnregisterDrawer(FName StatusBarName,FName DrawerId)
```

AST · строки 678–684

```
680 Если (TSharedPtr<SStatusBar> StatusBar = GetStatusBar(StatusBarName))
682   Вызывает StatusBar->UnregisterDrawer(DrawerId)
```

<a id="sym-1105437"></a>

## UStatusBarSubsystem::PushStatusBarMessage

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 686 · function

```
FStatusBarMessageHandle UStatusBarSubsystem::PushStatusBarMessage(FName StatusBarName,const TAttribute<FText> & InMessage,const TAttribute<FText> & InHintText)
```

AST · строки 686–698

```
688 Если (TSharedPtr<SStatusBar> StatusBar = GetStatusBar(StatusBarName))
690   Объявляет — FStatusBarMessageHandle NewHandle(++MessageHandleCounter);
692   Вызывает StatusBar->PushMessage(NewHandle, InMessage, InHintText)
694   Возвращает NewHandle
697 Возвращает FStatusBarMessageHandle()
```

<a id="sym-1105438"></a>

## UStatusBarSubsystem::PushStatusBarMessage

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 700 · function

```
FStatusBarMessageHandle UStatusBarSubsystem::PushStatusBarMessage(FName StatusBarName,const TAttribute<FText> & InMessage)
```

AST · строки 700–703

```
702 Возвращает PushStatusBarMessage(StatusBarName, InMessage, TAttribute<FText>())
```

<a id="sym-1105439"></a>

## UStatusBarSubsystem::PushStatusBarMessage

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 705 · function

```
FStatusBarMessageHandle UStatusBarSubsystem::PushStatusBarMessage(FName StatusBarName,const TAttribute<FText> & InMessage,const TAttribute<FText> & InHintText,const TAttribute<const FSlateBrush * > & InIconBrush,const TAttribute<FSlateColor> & InIconColor)
```

AST · строки 705–718

```
708 Если (TSharedPtr<SStatusBar> StatusBar = GetStatusBar(StatusBarName))
710   Объявляет — FStatusBarMessageHandle NewHandle(++MessageHandleCounter);
712   Вызывает StatusBar->PushMessage(NewHandle, InMessage, InHintText, InIconBrush, InIconColor)
714   Возвращает NewHandle
717 Возвращает FStatusBarMessageHandle()
```

<a id="sym-1105440"></a>

## UStatusBarSubsystem::PopStatusBarMessage

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 720 · function

```
void UStatusBarSubsystem::PopStatusBarMessage(FName StatusBarName,FStatusBarMessageHandle InHandle)
```

AST · строки 720–726

```
722 Если (TSharedPtr<SStatusBar> StatusBar = GetStatusBar(StatusBarName))
724   Вызывает StatusBar->PopMessage(InHandle)
```

<a id="sym-1105441"></a>

## UStatusBarSubsystem::ClearStatusBarMessages

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 728 · function

```
void UStatusBarSubsystem::ClearStatusBarMessages(FName StatusBarName)
```

AST · строки 728–734

```
730 Если (TSharedPtr<SStatusBar> StatusBar = GetStatusBar(StatusBarName))
732   Вызывает StatusBar->ClearAllMessages()
```

<a id="sym-1105442"></a>

## UStatusBarSubsystem::RegisterGlobalStatusBarExtension

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 736 · function

```
IGlobalStatusBarExtension & UStatusBarSubsystem::RegisterGlobalStatusBarExtension(TUniquePtr<IGlobalStatusBarExtension> && Extension)
```

Границы Ctags · строки 736–742

```
738 Объявляет — int32 Index = GlobalStatusBarExtensions.Add(MoveTemp(Extension));
741 Возвращает *GlobalStatusBarExtensions[Index]
```

<a id="sym-1105443"></a>

## UStatusBarSubsystem::UnregisterGlobalStatusBarExtension

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 744 · function

```
TUniquePtr<IGlobalStatusBarExtension> UStatusBarSubsystem::UnregisterGlobalStatusBarExtension(IGlobalStatusBarExtension * Extension)
```

AST · строки 744–753

```
746 Объявляет — int32 Index = GlobalStatusBarExtensions.IndexOfByPredicate([Extension](const TUniquePtr<IGlobalStatusBarExtension>& Other) { return &*Other == Extension; });
750 Объявляет — TUniquePtr<IGlobalStatusBarExtension> RemovedExtension = MoveTemp(GlobalStatusBarExtensions[Index]);
751 Вызывает GlobalStatusBarExtensions.RemoveAtSwap(Index)
752 Возвращает RemovedExtension
```

<a id="sym-1105444"></a>

## UStatusBarSubsystem::UnregisterGlobalStatusBarExtension::__anon6e6573060402

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 747 · function

```
UStatusBarSubsystem::UnregisterGlobalStatusBarExtension::__anon6e6573060402(const TUniquePtr<IGlobalStatusBarExtension>& Other)
```

Лямбда AST · строки 747–749

```
746 Захват лямбды — [Extension]
748 Возвращает &*Other == Extension
```

<a id="sym-1105445"></a>

## UStatusBarSubsystem::RegisterPanelDrawerSummon

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 755 · function

```
FDelegateHandle UStatusBarSubsystem::RegisterPanelDrawerSummon(FRegisterPanelDrawerSummonDelegate::FDelegate && InRegistrationCallback)
```

AST · строки 755–758

```
757 Возвращает RegisteredPanelDrawerSummons.Add(MoveTemp(InRegistrationCallback))
```

<a id="sym-1105446"></a>

## UStatusBarSubsystem::UnregisterPanelDrawerSummon

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 759 · function

```
void UStatusBarSubsystem::UnregisterPanelDrawerSummon(FDelegateHandle InHandle)
```

Передаёт управление RegisteredPanelDrawerSummons.Remove с аргументами InHandle. Сам вызов записан как отдельная инструкция.

AST · строки 759–762

```
761 Вызывает RegisteredPanelDrawerSummons.Remove(InHandle)
```

<a id="sym-1105447"></a>

## UStatusBarSubsystem::StartProgressNotification

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 764 · function

```
void UStatusBarSubsystem::StartProgressNotification(FProgressNotificationHandle Handle,FText DisplayText,int32 TotalWorkToDo)
```

AST · строки 764–791

```
767 Если (FSlateApplication::IsInitialized())
770   Объявляет — TSharedPtr<SWindow> ActiveWindow = FSlateApplication::Get().GetActiveTopLevelRegularWindow();
771   Если (!ActiveWindow)
773     Объявляет — TSharedPtr<SWidget> FocusedWidget = FSlateApplication::Get().GetKeyboardFocusedWidget();
774     Записывает в ActiveWindow значение FocusedWidget ? FSlateApplication::Get().FindWidgetWindow(FocusedWidget.ToSharedRef()) : FGlobalTabmanager::Get()->GetRootWindow()
778   Перебор — for (const TPair<FName, FStatusBarData>& StatusBar : StatusBars)
780     Если (TSharedPtr<SStatusBar> StatusBarPinned = StatusBar.Value.StatusBarWidget.Pin())
782       Объявляет — TSharedPtr<SDockTab> ParentTab = StatusBarPinned->GetParentTab();
783       Если (ParentTab && ParentTab->IsForeground() && ParentTab->GetParentWindow() == ActiveWindow)
785         Вызывает StatusBarPinned->StartProgressNotification(Handle, DisplayText, TotalWorkToDo)
786         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1105448"></a>

## UStatusBarSubsystem::UpdateProgressNotification

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 793 · function

```
void UStatusBarSubsystem::UpdateProgressNotification(FProgressNotificationHandle Handle,int32 TotalWorkDone,int32 UpdatedTotalWorkToDo,FText UpdatedDisplayText)
```

AST · строки 793–806

```
795 Перебор — for (const TPair<FName, FStatusBarData>& StatusBar : StatusBars)
797   Если (TSharedPtr<SStatusBar> StatusBarPinned = StatusBar.Value.StatusBarWidget.Pin())
799     Если (StatusBarPinned->UpdateProgressNotification(Handle, TotalWorkDone, UpdatedTotalWorkToDo, UpdatedDisplayText))
801       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1105449"></a>

## UStatusBarSubsystem::CancelProgressNotification

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 808 · function

```
void UStatusBarSubsystem::CancelProgressNotification(FProgressNotificationHandle Handle)
```

AST · строки 808–820

```
810 Перебор — for (const TPair<FName, FStatusBarData>& StatusBar : StatusBars)
812   Если (TSharedPtr<SStatusBar> StatusBarPinned = StatusBar.Value.StatusBarWidget.Pin())
814     Если (StatusBarPinned->CancelProgressNotification(Handle))
816       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1105450"></a>

## UStatusBarSubsystem::OnDebugConsoleClosed

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 822 · function

```
void UStatusBarSubsystem::OnDebugConsoleClosed(TWeakPtr<SStatusBar> OwningStatusBar)
```

AST · строки 822–829

```
824 Если (TSharedPtr<SStatusBar> OwningStatusBarPinned = OwningStatusBar.Pin())
826   Объявляет — TSharedPtr<SWindow> OwningWindow = OwningStatusBarPinned->GetParentTab()->GetParentWindow();
827   Вызывает ToggleDebugConsole(OwningWindow.ToSharedRef())
```

<a id="sym-1105451"></a>

## UStatusBarSubsystem::CreateContentBrowserIfNeeded

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 831 · function

```
void UStatusBarSubsystem::CreateContentBrowserIfNeeded()
```

AST с фрагментами · строки 831–866

```
833 Если (!StatusBarContentBrowser.IsValid())
835   Объявляет — IContentBrowserSingleton& ContentBrowserSingleton = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
835   Операция — ;
837   Объявляет — FContentBrowserConfig Config;
838   Записывает в Config.bCanSetAsPrimaryBrowser значение true
840   Объявляет — TFunction<TSharedPtr<SDockTab>()> GetTab( [this]() -> TSharedPtr<SDockTab> { UE_LOGF(LogStatusBar, Log, "Looking status bar with open content browser drawer...") for (const TPair<FName, FStatusBarData>& StatusBar : StatusBars) { if (TSharedPtr<SStatusBar> StatusBarPinned = StatusBar.Value.StatusBarWidget.Pin()) { if (StatusBarPinned->IsDrawerOpened(StatusBarDrawerIds::ContentBrowser)) { UE_LOGF(LogStatusBar, Log, "Using status bar: %ls to dock content browser", *StatusBar.Key.ToString()); return StatusBarPinned->GetParentTab(); } else { UE_LOGF(LogStatusBar, Log, "StatusBar: %ls was content browser was not opened", *StatusBar.Key.ToString()); } } } ensureMsgf(false, TEXT("If we get here somehow a content browser drawer is opened but no status bar claims it")); return TSharedPtr<SDockTab>(); } );
864   Записывает в StatusBarContentBrowser значение ContentBrowserSingleton.CreateContentBrowserDrawer(Config, GetTab)
```

<a id="sym-1105452"></a>

## UStatusBarSubsystem::CreateContentBrowserIfNeeded::__anon6e6573060502

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 842 · function

```
TSharedPtr<SDockTab> UStatusBarSubsystem::CreateContentBrowserIfNeeded::__anon6e6573060502()
```

Лямбда AST с фрагментами · строки 842–862

```
841 Захват лямбды — [this]
843 Вызывает UE_LOGF(LogStatusBar, Log, "Looking status bar with open content browser drawer...")
844 Перебор — for (const TPair<FName, FStatusBarData>& StatusBar : StatusBars)
846   Если (TSharedPtr<SStatusBar> StatusBarPinned = StatusBar.Value.StatusBarWidget.Pin())
848     Если (StatusBarPinned->IsDrawerOpened(StatusBarDrawerIds::ContentBrowser))
850       Вызывает UE_LOGF(LogStatusBar, Log, "Using status bar: %ls to dock content browser", *StatusBar.Key.ToString())
851       Возвращает StatusBarPinned->GetParentTab()
853     Иначе
855       Вызывает UE_LOGF(LogStatusBar, Log, "StatusBar: %ls was content browser was not opened", *StatusBar.Key.ToString())
860 Вызывает ensureMsgf(false, TEXT("If we get here somehow a content browser drawer is opened but no status bar claims it"))
861 Возвращает TSharedPtr<SDockTab>()
```

<a id="sym-1105453"></a>

## UStatusBarSubsystem::CreateAndShowNewUserTipIfNeeded

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 868 · function

```
void UStatusBarSubsystem::CreateAndShowNewUserTipIfNeeded(TSharedPtr<SWindow> ParentWindow,bool bIsRunningStartupDialog)
```

AST · строки 868–891

```
870 Если (!bIsRunningStartupDialog)
872   Объявляет — FString CurrentState = GetNewUserTipState();
874   Если (CurrentState != TEXT("1"))
876     Вызывает SNewUserTipNotification::Show(ParentWindow)
878     Объявляет — const FString StoreId = TEXT("Epic Games");
879     Объявляет — const FString SectionName = TEXT("Unreal Engine/Editor");
880     Объявляет — const FString KeyName = TEXT("LaunchTipShown");
882     Объявляет — const FString FallbackIniLocation = TEXT("/Script/UnrealEd.EditorSettings");
883     Объявляет — const FString FallbackIniKey = TEXT("LaunchTipShownFallback");
885     Вызывает UStatusBarSubsystem::SetOneTimeStateWithFallback(StoreId, SectionName, KeyName, FallbackIniLocation, FallbackIniKey)
890 Вызывает IMainFrameModule::Get().OnMainFrameCreationFinished().RemoveAll(this)
```

<a id="sym-1105454"></a>

## UStatusBarSubsystem::GetNewUserTipState

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 893 · function

```
const FString UStatusBarSubsystem::GetNewUserTipState() const
```

AST · строки 893–905

```
895 Объявляет — const FString StoreId = TEXT("Epic Games");
896 Объявляет — const FString SectionName = TEXT("Unreal Engine/Editor");
897 Объявляет — const FString KeyName = TEXT("LaunchTipShown");
899 Объявляет — const FString FallbackIniLocation = TEXT("/Script/UnrealEd.EditorSettings");
900 Объявляет — const FString FallbackIniKey = TEXT("LaunchTipShownFallback");
902 Объявляет — FString CurrentState = UStatusBarSubsystem::GetOneTimeStateWithFallback(StoreId, SectionName, KeyName, FallbackIniLocation, FallbackIniKey);
904 Возвращает CurrentState
```

<a id="sym-1105455"></a>

## UStatusBarSubsystem::CreateAndShowOneTimeIndustryQueryIfNeeded

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 907 · function

```
void UStatusBarSubsystem::CreateAndShowOneTimeIndustryQueryIfNeeded(TSharedPtr<SWindow> ParentWindow,bool bIsRunningStartupDialog)
```

AST · строки 907–933

```
910 Если (SOneTimeIndustryQuery::ShouldShowIndustryQuery())
912   Объявляет — FString NewUserTipState = GetNewUserTipState();
913   Если (!bIsRunningStartupDialog && NewUserTipState == TEXT("1"))
915     Объявляет — const FString StoreId = TEXT("Epic Games");
916     Объявляет — const FString SectionName = TEXT("Unreal Engine/Editor");
917     Объявляет — const FString KeyName = TEXT("OneTimeIndustryQueryShown");
919     Объявляет — const FString FallbackIniLocation = TEXT("/Script/UnrealEd.EditorSettings");
920     Объявляет — const FString FallbackIniKey = TEXT("OneTimeIndustryQueryShownFallback");
922     Объявляет — FString CurrentState = UStatusBarSubsystem::GetOneTimeStateWithFallback(StoreId, SectionName, KeyName, FallbackIniLocation, FallbackIniKey);
924     Если (CurrentState != TEXT("1"))
926       Вызывает SOneTimeIndustryQuery::Show(ParentWindow)
927       Вызывает SetOneTimeStateWithFallback(StoreId, SectionName, KeyName, FallbackIniLocation, FallbackIniKey)
932 Вызывает IMainFrameModule::Get().OnMainFrameCreationFinished().RemoveAll(this)
```

<a id="sym-1105456"></a>

## UStatusBarSubsystem::GetOneTimeStateWithFallback

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 935 · function

```
const FString UStatusBarSubsystem::GetOneTimeStateWithFallback(const FString StoreId,const FString SectionName,const FString KeyName,const FString FallbackIniLocation,const FString FallbackIniKey)
```

AST · строки 935–946

```
938 Объявляет — FString CurrentState = TEXT("0");
939 Если (!FPlatformMisc::GetStoredValue(StoreId, SectionName, KeyName, CurrentState))
943   Вызывает GConfig->GetString(*FallbackIniLocation, *FallbackIniKey, CurrentState, GEditorSettingsIni)
945 Возвращает CurrentState
```

<a id="sym-1105457"></a>

## UStatusBarSubsystem::SetOneTimeStateWithFallback

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 948 · function

```
void UStatusBarSubsystem::SetOneTimeStateWithFallback(const FString StoreId,const FString SectionName,const FString KeyName,const FString FallbackIniLocation,const FString FallbackIniKey)
```

AST · строки 948–956

```
951 Если (!FPlatformMisc::SetStoredValue(StoreId, SectionName, KeyName, TEXT("1")))
954   Вызывает GConfig->SetString(*FallbackIniLocation, *FallbackIniKey, TEXT("1"), GEditorSettingsIni)
```

<a id="sym-1105458"></a>

## UStatusBarSubsystem::GetStatusBar

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 958 · function

```
TSharedPtr<SStatusBar> UStatusBarSubsystem::GetStatusBar(FName StatusBarName) const
```

AST · строки 958–961

```
960 Возвращает StatusBars.FindRef(StatusBarName).StatusBarWidget.Pin()
```

<a id="sym-1105459"></a>

## UStatusBarSubsystem::OnGetContentBrowser

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 963 · function

```
TSharedRef<SWidget> UStatusBarSubsystem::OnGetContentBrowser()
```

AST · строки 963–968

```
965 Вызывает CreateContentBrowserIfNeeded()
967 Возвращает StatusBarContentBrowser.ToSharedRef()
```

<a id="sym-1105460"></a>

## UStatusBarSubsystem::OnContentBrowserOpened

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 970 · function

```
void UStatusBarSubsystem::OnContentBrowserOpened(FName StatusBarWithDrawerName)
```

AST · строки 970–992

```
972 Вызывает SNewUserTipNotification::Dismiss()
975 Перебор — for (const TPair<FName, FStatusBarData>& StatusBar : StatusBars)
977   Если (TSharedPtr<SStatusBar> StatusBarPinned = StatusBar.Value.StatusBarWidget.Pin())
979     Если (StatusBarWithDrawerName != StatusBarPinned->GetStatusBarName() || StatusBarPinned->IsAnyOtherDrawerOpened(StatusBarDrawerIds::ContentBrowser))
981       Вызывает StatusBarPinned->CloseDrawerImmediately()
986 Объявляет — IContentBrowserSingleton& ContentBrowserSingleton = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
986 Операция — ;
989 Записывает в PreviousKeyboardFocusedWidget значение FSlateApplication::Get().GetKeyboardFocusedWidget()
991 Вызывает ContentBrowserSingleton.FocusContentBrowserSearchField(StatusBarContentBrowser)
```

<a id="sym-1105461"></a>

## UStatusBarSubsystem::OnContentBrowserDismissed

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 994 · function

```
void UStatusBarSubsystem::OnContentBrowserDismissed(const TSharedPtr<SWidget> & NewlyFocusedWidget)
```

AST · строки 994–1005

```
996 Если (PreviousKeyboardFocusedWidget.IsValid() && !NewlyFocusedWidget.IsValid())
998   Вызывает FSlateApplication::Get().SetKeyboardFocus(PreviousKeyboardFocusedWidget.Pin())
1001 Объявляет — IContentBrowserSingleton& ContentBrowserSingleton = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
1001 Операция — ;
1002 Вызывает ContentBrowserSingleton.SaveContentBrowserSettings(StatusBarContentBrowser)
1004 Вызывает PreviousKeyboardFocusedWidget.Reset()
```

<a id="sym-1105462"></a>

## UStatusBarSubsystem::HandleDeferredOpenContentBrowser

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 1007 · function

```
void UStatusBarSubsystem::HandleDeferredOpenContentBrowser(TSharedPtr<SWindow> ParentWindow)
```

AST · строки 1007–1021

```
1009 Перебор — for (const TPair<FName, FStatusBarData>& StatusBar : StatusBars)
1011   Если (TSharedPtr<SStatusBar> StatusBarPinned = StatusBar.Value.StatusBarWidget.Pin())
1013     Объявляет — TSharedPtr<SDockTab> ParentTab = StatusBarPinned->GetParentTab();
1014     Если (ParentTab && ParentTab->IsForeground() && ParentTab->GetParentWindow() == ParentWindow)
1016       Вызывает StatusBarPinned->OpenDrawer(StatusBarDrawerIds::ContentBrowser)
1017       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1105463"></a>

## UStatusBarSubsystem::OnGetOutputLog

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 1023 · function

```
TSharedRef<SWidget> UStatusBarSubsystem::OnGetOutputLog()
```

AST · строки 1023–1033

```
1025 Объявляет — FOutputLogModule& OutputLogModule = FModuleManager::Get().LoadModuleChecked<FOutputLogModule>("OutputLog");
1027 Если (!StatusBarOutputLog)
1029   Записывает в StatusBarOutputLog значение OutputLogModule.MakeOutputLogDrawerWidget(FSimpleDelegate::CreateUObject(this, &UStatusBarSubsystem::OnDebugConsoleDrawerClosed))
1032 Возвращает StatusBarOutputLog.ToSharedRef()
```

<a id="sym-1105464"></a>

## UStatusBarSubsystem::OnOutputLogOpened

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 1035 · function

```
void UStatusBarSubsystem::OnOutputLogOpened(FName StatusBarWithDrawerName)
```

AST · строки 1035–1050

```
1038 Перебор — for (const TPair<FName, FStatusBarData>& StatusBar : StatusBars)
1040   Если (TSharedPtr<SStatusBar> StatusBarPinned = StatusBar.Value.StatusBarWidget.Pin())
1042     Если (StatusBarWithDrawerName != StatusBarPinned->GetStatusBarName() || StatusBarPinned->IsAnyOtherDrawerOpened(StatusBarDrawerIds::OutputLog))
1044       Вызывает StatusBarPinned->CloseDrawerImmediately()
1048 Объявляет — FOutputLogModule& OutputLogModule = FModuleManager::Get().LoadModuleChecked<FOutputLogModule>("OutputLog");
1049 Вызывает OutputLogModule.FocusOutputLogConsoleBox(StatusBarOutputLog.ToSharedRef())
```

<a id="sym-1105465"></a>

## UStatusBarSubsystem::OnOutputLogDismised

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 1052 · function

```
void UStatusBarSubsystem::OnOutputLogDismised(const TSharedPtr<SWidget> & NewlyFocusedWidget)
```

AST · строки 1052–1061

```
1054 Если (PreviousKeyboardFocusedWidget.IsValid() && !NewlyFocusedWidget.IsValid())
1056   Вызывает FSlateApplication::Get().SetKeyboardFocus(PreviousKeyboardFocusedWidget.Pin())
1059 Вызывает PreviousKeyboardFocusedWidget.Reset()
```

<a id="sym-1105466"></a>

## UStatusBarSubsystem::OnDebugConsoleDrawerClosed

Source/Editor/StatusBar/Private/StatusBarSubsystem.cpp, строка 1063 · function

```
void UStatusBarSubsystem::OnDebugConsoleDrawerClosed()
```

AST · строки 1063–1076

```
1065 Перебор — for (const TPair<FName, FStatusBarData>& StatusBar : StatusBars)
1067   Если (TSharedPtr<SStatusBar> StatusBarPinned = StatusBar.Value.StatusBarWidget.Pin())
1069     Если (StatusBarPinned->IsDrawerOpened(StatusBarDrawerIds::OutputLog))
1071       Вызывает ToggleDebugConsole(StatusBarPinned->GetParentTab()->GetParentWindow().ToSharedRef())
1072       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1105467"></a>

## IGlobalStatusBarExtension::~IGlobalStatusBarExtension

Source/Editor/StatusBar/Public/GlobalStatusBarExtension.h, строка 13 · prototype

```
IGlobalStatusBarExtension::~IGlobalStatusBarExtension()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1105468"></a>

## IGlobalStatusBarExtension::ExtendContentBrowserDrawer

Source/Editor/StatusBar/Public/GlobalStatusBarExtension.h, строка 16 · function

```
void IGlobalStatusBarExtension::ExtendContentBrowserDrawer(FWidgetDrawerConfig & WidgetDrawerConfig)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1105469"></a>

## IGlobalStatusBarExtension::ExtendOutputLogDrawer

Source/Editor/StatusBar/Public/GlobalStatusBarExtension.h, строка 19 · function

```
void IGlobalStatusBarExtension::ExtendOutputLogDrawer(FWidgetDrawerConfig & WidgetDrawerConfig)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1105470"></a>

## IStatusBarModule::Get

Source/Editor/StatusBar/Public/StatusBarModule.h, строка 17 · function

```
IStatusBarModule & IStatusBarModule::Get()
```

Границы Ctags · строки 17–20

```
19 Возвращает FModuleManager::LoadModuleChecked<IStatusBarModule>( "StatusBar" )
```

<a id="sym-1105471"></a>

## IStatusBarModule::IsAvailable

Source/Editor/StatusBar/Public/StatusBarModule.h, строка 22 · function

```
bool IStatusBarModule::IsAvailable()
```

AST · строки 22–25

```
24 Возвращает FModuleManager::Get().IsModuleLoaded("StatusBar")
```

<a id="sym-1105472"></a>

## FStatusBarMessageHandle::FStatusBarMessageHandle

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 34 · function

```
FStatusBarMessageHandle::FStatusBarMessageHandle()
```

AST · строки 34–36

```
35 Инициализирует — : Id(INDEX_NONE)
36 Пустое тело функции.
```

<a id="sym-1105473"></a>

## FStatusBarMessageHandle::IsValid

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 38 · function

```
bool FStatusBarMessageHandle::IsValid()
```

Результат определяет оператор != для левого операнда Id и правого операнда INDEX_NONE.

AST · строки 38–41

```
40 Возвращает Id != INDEX_NONE
```

<a id="sym-1105474"></a>

## FStatusBarMessageHandle::Reset

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 43 · function

```
void FStatusBarMessageHandle::Reset()
```

Выполняет присваивание Id из INDEX_NONE. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в Id значение INDEX_NONE
```

<a id="sym-1105475"></a>

## FStatusBarMessageHandle::operator ==

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 48 · function

```
bool FStatusBarMessageHandle::operator ==(const FStatusBarMessageHandle & OtherHandle) const
```

Результат определяет оператор == для левого операнда Id и правого операнда OtherHandle.Id.

AST · строки 48–51

```
50 Возвращает Id == OtherHandle.Id
```

<a id="sym-1105476"></a>

## FStatusBarMessageHandle::FStatusBarMessageHandle

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 53 · function

```
FStatusBarMessageHandle::FStatusBarMessageHandle(int32 InId)
```

AST · строки 53–55

```
54 Инициализирует — : Id(InId)
55 Пустое тело функции.
```

<a id="sym-1105477"></a>

## UE::Editor::Toolbars::ENUM_CLASS_FLAGS

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 70 · prototype

```
UE::Editor::Toolbars::ENUM_CLASS_FLAGS(ECreateStatusBarOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1105478"></a>

## UStatusBarSubsystem::Initialize

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 89 · prototype

```
UE_API void UStatusBarSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105420)

Комментарий исходника

```
Prepares for use
```

<a id="sym-1105479"></a>

## UStatusBarSubsystem::Deinitialize

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 94 · prototype

```
UE_API void UStatusBarSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105421)

Комментарий исходника

```
Internal cleanup
```

<a id="sym-1105480"></a>

## UStatusBarSubsystem::ToggleDebugConsole

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 103 · prototype

```
UE_API bool UStatusBarSubsystem::ToggleDebugConsole(TSharedRef<SWindow> ParentWindow,bool bAlwaysToggleDrawer=false)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105422)

Комментарий исходника

```
Focuses the debug console or opens the output log drawer on the status bar for status bar residing in the passed in parent window 

@param ParentWindow			The parent window of the status bar 
@param bAlwaysToggleDrawer	If true, the output log drawer will be toggled without focusing the debug console first
@return true if a status bar debug console was found and focused
```

<a id="sym-1105481"></a>

## UStatusBarSubsystem::OpenOutputLogDrawer

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 110 · prototype

```
UE_API bool UStatusBarSubsystem::OpenOutputLogDrawer()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105426)

Комментарий исходника

```
Opens the output log drawer for a status bar residing in the active window

@return true if the output log was opened
```

<a id="sym-1105482"></a>

## UStatusBarSubsystem::OpenContentBrowserDrawer

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 117 · prototype

```
UE_API bool UStatusBarSubsystem::OpenContentBrowserDrawer()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105423)

Комментарий исходника

```
Opens the content browser drawer for a status bar residing in the active window 

@return true if the content browser was opened
```

<a id="sym-1105483"></a>

## UStatusBarSubsystem::ToggleContentBrowserDrawer

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 124 · prototype

```
UE_API bool UStatusBarSubsystem::ToggleContentBrowserDrawer()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105424)

Комментарий исходника

```
Opens or closes the content browser drawer for a status bar residing in the active window 

@return true if the content browser was toggled or false if no status bar in the active window was found
```

<a id="sym-1105484"></a>

## UStatusBarSubsystem::DismissContentBrowserDrawer

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 131 · prototype

```
UE_API bool UStatusBarSubsystem::DismissContentBrowserDrawer()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105425)

Комментарий исходника

```
Closes the content browser drawer for a status bar residing in the active window 

@return true if the content browser was dismissed
```

<a id="sym-1105485"></a>

## UStatusBarSubsystem::TryToggleDrawer

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 136 · prototype

```
UE_API bool UStatusBarSubsystem::TryToggleDrawer(const FName DrawerId)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105427)

Комментарий исходника

```
Tries to toggle the given drawer
```

<a id="sym-1105486"></a>

## UStatusBarSubsystem::ForceDismissDrawer

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 141 · prototype

```
UE_API bool UStatusBarSubsystem::ForceDismissDrawer()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105428)

Комментарий исходника

```
Forces all drawers to dismiss. Usually it dismisses with focus. Only call this if there is some reason an open drawer would be invalid for the current state of the editor.
```

<a id="sym-1105487"></a>

## UStatusBarSubsystem::MakeStatusBarWidget

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 149 · prototype

```
UE_API TSharedRef<SWidget> UStatusBarSubsystem::MakeStatusBarWidget(FName UniqueStatusBarName,const TSharedRef<SDockTab> & InParentTab,UE::Editor::Toolbars::ECreateStatusBarOptions CreateStatusBarOptions=UE::Editor::Toolbars::ECreateStatusBarOptions::Default)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105431)

Комментарий исходника

```
Creates a new instance of a status bar widget

@param StatusBarName	The name of the status bar for updating it later. This name must be unique. You can use the instance number of an fname to generate a unique fname for comparison but a non-unique one for serialization of status bar data. I.E all asset editors of a specific type will be saved the same but at runtime will be indentified uniquely. This is usally what you want.
@param ParentTab	Parent tab of the status bar.
```

<a id="sym-1105488"></a>

## UStatusBarSubsystem::ActiveWindowHasStatusBar

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 154 · prototype

```
UE_API bool UStatusBarSubsystem::ActiveWindowHasStatusBar() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105433)

Комментарий исходника

```
@return true if a status bar was found for the active window
```

<a id="sym-1105489"></a>

## UStatusBarSubsystem::ActiveWindowBehindNotificationHasStatusBar

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 159 · prototype

```
UE_API bool UStatusBarSubsystem::ActiveWindowBehindNotificationHasStatusBar()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105434)

Комментарий исходника

```
@return true if a status bar was found for the active window immediately behind a Notification Window
```

<a id="sym-1105490"></a>

## UStatusBarSubsystem::RegisterDrawer

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 168 · prototype

```
UE_API void UStatusBarSubsystem::RegisterDrawer(FName StatusBarName,FWidgetDrawerConfig && Drawer,int32 SlotIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105435)

Комментарий исходника

```
Creates a new instance of a status bar widget

@param StatusBarName	The name of the status bar to add the drawer to
@param Drawer		The drawer to add to the status bar
@param SlotIndex		The position at which to add the new drawer
```

<a id="sym-1105491"></a>

## UStatusBarSubsystem::UnregisterDrawer

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 176 · prototype

```
UE_API void UStatusBarSubsystem::UnregisterDrawer(FName StatusBarName,FName DrawerId)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105436)

Комментарий исходника

```
Unregisters and destroys the drawer with the given DrawerId 

@param StatusBarName	The name of the status bar to unregister the drawer from
@param DrawerId		the unique name id of the drawer to unregister
```

<a id="sym-1105492"></a>

## UStatusBarSubsystem::PushStatusBarMessage

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 186 · prototype

```
UE_API FStatusBarMessageHandle UStatusBarSubsystem::PushStatusBarMessage(FName StatusBarName,const TAttribute<FText> & InMessage,const TAttribute<FText> & InHintText)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105437)

Комментарий исходника

```
Pushes a new status bar message

@param StatusBarName	The name of the status bar to push messages to
@param InMessage		The message to display
@param InHintText	Optional hint text message.  This message will be highlighted to make it stand out
@return	A handle to the message for clearing it later
```

<a id="sym-1105493"></a>

## UStatusBarSubsystem::PushStatusBarMessage

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 187 · prototype

```
UE_API FStatusBarMessageHandle UStatusBarSubsystem::PushStatusBarMessage(FName StatusBarName,const TAttribute<FText> & InMessage)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105438)

<a id="sym-1105494"></a>

## UStatusBarSubsystem::PushStatusBarMessage

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 200 · prototype

```
UE_API FStatusBarMessageHandle UStatusBarSubsystem::PushStatusBarMessage(FName StatusBarName,const TAttribute<FText> & InMessage,const TAttribute<FText> & InHintText,const TAttribute<const FSlateBrush * > & InIconBrush,const TAttribute<FSlateColor> & InIconColor)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105439)

Комментарий исходника

```
Pushes a new status bar message with a custom icon brush and color.
Useful for contextual indicators (e.g. a red record icon during recording).

@param StatusBarName The name of the status bar to push messages to
@param InMessage The message to display
@param InHintText Optional hint text. Highlighted to stand out
@param InIconBrush Custom icon brush. Pass nullptr to use the default help icon
@param InIconColor Color/opacity for the icon, supports dynamic attributes for pulsing effects
@return A handle to the message for clearing it later
```

<a id="sym-1105495"></a>

## UStatusBarSubsystem::PopStatusBarMessage

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 209 · prototype

```
UE_API void UStatusBarSubsystem::PopStatusBarMessage(FName StatusBarName,FStatusBarMessageHandle InHandle)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105440)

Комментарий исходника

```
Removes a message from the status bar.  When messages are removed the previous message on the stack (if any) is displayed

@param StatusBarName	The name of the status bar to remove from
@param InHandle		Handle to the status bar message to remove
```

<a id="sym-1105496"></a>

## UStatusBarSubsystem::ClearStatusBarMessages

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 216 · prototype

```
UE_API void UStatusBarSubsystem::ClearStatusBarMessages(FName StatusBarName)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105441)

Комментарий исходника

```
Removes all messages from the status bar

@param StatusBarName	The name of the status bar to remove from
```

<a id="sym-1105497"></a>

## UStatusBarSubsystem::RegisterGlobalStatusBarExtension

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 224 · prototype

```
UE_API IGlobalStatusBarExtension & UStatusBarSubsystem::RegisterGlobalStatusBarExtension(TUniquePtr<IGlobalStatusBarExtension> && Extension)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105442)

Комментарий исходника

```
Registers a new global status bar extension.

@param Extension The extension to register
@return A reference to the extension interface, which can be later used to unregister the extension
```

<a id="sym-1105498"></a>

## UStatusBarSubsystem::UnregisterGlobalStatusBarExtension

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 232 · prototype

```
UE_API TUniquePtr<IGlobalStatusBarExtension> UStatusBarSubsystem::UnregisterGlobalStatusBarExtension(IGlobalStatusBarExtension * Extension)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105443)

Комментарий исходника

```
Unregisters an existing status bar extension.

@param Extension Reference returned by RegisterGlobalStatusBarExtension containing the extension to unregister
@return An owned instance of the extension that was registered, or null if the extension was not found
```

<a id="sym-1105499"></a>

## UStatusBarSubsystem::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 240 · prototype

```
PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS UE_EXPERIMENTAL (5.7,"The panel drawer is still in development and might be removed. The api, implementation details and its form may change in near releases.") UStatusBarSubsystem::DECLARE_MULTICAST_DELEGATE_TwoParams(FRegisterPanelDrawerSummonDelegate,TArray<FTabIdAndButtonLabel> &,const TSharedRef<SDockTab> &)
```

Явное объявление · строки 240–240

```
Объявляет многоадресный делегат. Аргументы объявления — (FRegisterPanelDrawerSummonDelegate,TArray<FTabIdAndButtonLabel> &,const TSharedRef<SDockTab> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1105500"></a>

## UStatusBarSubsystem::RegisterPanelDrawerSummon

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 243 · prototype

```
UStatusBarSubsystem::RegisterPanelDrawerSummon(FRegisterPanelDrawerSummonDelegate::FDelegate && InRegistrationCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1105501"></a>

## UStatusBarSubsystem::UnregisterPanelDrawerSummon

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 247 · prototype

```
UStatusBarSubsystem::UnregisterPanelDrawerSummon(FDelegateHandle ResgistrationHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1105502"></a>

## UStatusBarSubsystem::StartProgressNotification

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 251 · prototype

```
UE_API void UStatusBarSubsystem::StartProgressNotification(FProgressNotificationHandle Handle,FText DisplayText,int32 TotalWorkToDo)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105447)

Комментарий исходника

```
IProgressNotificationHandler interface
```

<a id="sym-1105503"></a>

## UStatusBarSubsystem::UpdateProgressNotification

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 252 · prototype

```
UE_API void UStatusBarSubsystem::UpdateProgressNotification(FProgressNotificationHandle Handle,int32 TotalWorkDone,int32 UpdatedTotalWorkToDo,FText UpdatedDisplayText)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105448)

<a id="sym-1105504"></a>

## UStatusBarSubsystem::CancelProgressNotification

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 253 · prototype

```
UE_API void UStatusBarSubsystem::CancelProgressNotification(FProgressNotificationHandle Handle)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105449)

<a id="sym-1105505"></a>

## UStatusBarSubsystem::FRIEND_ENUM_CLASS_FLAGS

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 264 · prototype

```
UStatusBarSubsystem::FRIEND_ENUM_CLASS_FLAGS(EDrawerTriggerMode)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-1105506"></a>

## UStatusBarSubsystem::TriggerContentBrowser

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 266 · prototype

```
UE_API bool UStatusBarSubsystem::TriggerContentBrowser(EDrawerTriggerMode DrawerTriggerMode)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105429)

<a id="sym-1105507"></a>

## UStatusBarSubsystem::OnDebugConsoleClosed

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 268 · prototype

```
UE_API void UStatusBarSubsystem::OnDebugConsoleClosed(TWeakPtr<SStatusBar> OwningStatusBar)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105450)

<a id="sym-1105508"></a>

## UStatusBarSubsystem::CreateContentBrowserIfNeeded

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 269 · prototype

```
UE_API void UStatusBarSubsystem::CreateContentBrowserIfNeeded()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105451)

<a id="sym-1105509"></a>

## UStatusBarSubsystem::CreateAndShowNewUserTipIfNeeded

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 270 · prototype

```
UE_API void UStatusBarSubsystem::CreateAndShowNewUserTipIfNeeded(TSharedPtr<SWindow> ParentWindow,bool bIsRunningStartupDialog)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105453)

<a id="sym-1105510"></a>

## UStatusBarSubsystem::GetNewUserTipState

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 271 · prototype

```
UE_API const FString UStatusBarSubsystem::GetNewUserTipState() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105454)

<a id="sym-1105511"></a>

## UStatusBarSubsystem::CreateAndShowOneTimeIndustryQueryIfNeeded

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 272 · prototype

```
UE_API void UStatusBarSubsystem::CreateAndShowOneTimeIndustryQueryIfNeeded(TSharedPtr<SWindow> ParentWindow,bool bIsRunningStartupDialog)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105455)

<a id="sym-1105512"></a>

## UStatusBarSubsystem::GetOneTimeStateWithFallback

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 273 · prototype

```
UE_API const FString UStatusBarSubsystem::GetOneTimeStateWithFallback(const FString StoreId,const FString SectionName,const FString KeyName,const FString FallbackIniLocation,const FString FallbackIniKey)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105456)

<a id="sym-1105513"></a>

## UStatusBarSubsystem::SetOneTimeStateWithFallback

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 274 · prototype

```
UE_API void UStatusBarSubsystem::SetOneTimeStateWithFallback(const FString StoreId,const FString SectionName,const FString KeyName,const FString FallbackIniLocation,const FString FallbackIniKey)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105457)

<a id="sym-1105514"></a>

## UStatusBarSubsystem::GetStatusBar

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 276 · prototype

```
UE_API TSharedPtr<SStatusBar> UStatusBarSubsystem::GetStatusBar(FName StatusBarName) const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105458)

<a id="sym-1105515"></a>

## UStatusBarSubsystem::OnGetContentBrowser

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 277 · prototype

```
UE_API TSharedRef<SWidget> UStatusBarSubsystem::OnGetContentBrowser()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105459)

<a id="sym-1105516"></a>

## UStatusBarSubsystem::OnContentBrowserOpened

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 278 · prototype

```
UE_API void UStatusBarSubsystem::OnContentBrowserOpened(FName StatusBarWithDrawerName)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105460)

<a id="sym-1105517"></a>

## UStatusBarSubsystem::OnContentBrowserDismissed

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 279 · prototype

```
UE_API void UStatusBarSubsystem::OnContentBrowserDismissed(const TSharedPtr<SWidget> & NewlyFocusedWidget)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105461)

<a id="sym-1105518"></a>

## UStatusBarSubsystem::HandleDeferredOpenContentBrowser

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 280 · prototype

```
UE_API void UStatusBarSubsystem::HandleDeferredOpenContentBrowser(TSharedPtr<SWindow> ParentWindow)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105462)

<a id="sym-1105519"></a>

## UStatusBarSubsystem::OnGetOutputLog

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 282 · prototype

```
UE_API TSharedRef<SWidget> UStatusBarSubsystem::OnGetOutputLog()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105463)

<a id="sym-1105520"></a>

## UStatusBarSubsystem::OnOutputLogOpened

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 283 · prototype

```
UE_API void UStatusBarSubsystem::OnOutputLogOpened(FName StatusBarWithDrawerName)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105464)

<a id="sym-1105521"></a>

## UStatusBarSubsystem::OnOutputLogDismised

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 284 · prototype

```
UE_API void UStatusBarSubsystem::OnOutputLogDismised(const TSharedPtr<SWidget> & NewlyFocusedWidget)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105465)

<a id="sym-1105522"></a>

## UStatusBarSubsystem::OnDebugConsoleDrawerClosed

Source/Editor/StatusBar/Public/StatusBarSubsystem.h, строка 286 · prototype

```
UE_API void UStatusBarSubsystem::OnDebugConsoleDrawerClosed()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105466)

<a id="sym-1105523"></a>

## UE::BuildSelection::Internal::ConformSelection

Source/Editor/StorageServerWidgets/Internal/BuildSelectionInternal.h, строка 18 · prototype

```
void UE::BuildSelection::Internal::ConformSelection(TSharedPtr<FString> & SelectedItem,const TArray<TSharedPtr<FString>> & SelectionList)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105676)

<a id="sym-1105524"></a>

## UE::BuildSelection::Internal::WriteSetting

Source/Editor/StorageServerWidgets/Internal/BuildSelectionInternal.h, строка 20 · prototype

```
bool UE::BuildSelection::Internal::WriteSetting(FStringView InSectionName,FStringView InKeyName,FStringView InValue)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105678)

<a id="sym-1105525"></a>

## UE::BuildSelection::Internal::WriteSetting

Source/Editor/StorageServerWidgets/Internal/BuildSelectionInternal.h, строка 21 · prototype

```
bool UE::BuildSelection::Internal::WriteSetting(FStringView InKeyName,FStringView InValue)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105679)

<a id="sym-1105526"></a>

## UE::BuildSelection::Internal::ReadSetting

Source/Editor/StorageServerWidgets/Internal/BuildSelectionInternal.h, строка 22 · prototype

```
bool UE::BuildSelection::Internal::ReadSetting(FStringView InSectionName,FStringView InKeyName,FString & OutValue)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105680)

<a id="sym-1105527"></a>

## UE::BuildSelection::Internal::ReadSetting

Source/Editor/StorageServerWidgets/Internal/BuildSelectionInternal.h, строка 23 · prototype

```
bool UE::BuildSelection::Internal::ReadSetting(FStringView InKeyName,FString & OutValue)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105681)

<a id="sym-1105528"></a>

## UE::Zen::Build::FServiceInstanceManager::GetBuildServiceInstance

Source/Editor/StorageServerWidgets/Internal/BuildServiceInstanceManager.h, строка 17 · prototype

```
UE_API TSharedPtr<FBuildServiceInstance> UE::Zen::Build::FServiceInstanceManager::GetBuildServiceInstance() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105682)

<a id="sym-1105529"></a>

## SBuildActivity::SLATE_BEGIN_ARGS

Source/Editor/StorageServerWidgets/Internal/SBuildActivity.h, строка 23 · function

```
SBuildActivity::SLATE_BEGIN_ARGS(SBuildActivity)
```

AST · строки 23–26

```
24 Инициализирует — : _ZenServiceInstance(nullptr) , _BuildServiceInstance(nullptr)
26 Пустое тело функции.
```

<a id="sym-1105530"></a>

## SBuildActivity::SLATE_ATTRIBUTE

Source/Editor/StorageServerWidgets/Internal/SBuildActivity.h, строка 28 · prototype

```
SBuildActivity::SLATE_ATTRIBUTE(TSharedPtr<UE::Zen::FZenServiceInstance>,ZenServiceInstance)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1105531"></a>

## SBuildActivity::SLATE_ATTRIBUTE

Source/Editor/StorageServerWidgets/Internal/SBuildActivity.h, строка 29 · prototype

```
SBuildActivity::SLATE_ATTRIBUTE(TSharedPtr<UE::Zen::Build::FBuildServiceInstance>,BuildServiceInstance)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1105532"></a>

## SBuildActivity::Construct

Source/Editor/StorageServerWidgets/Internal/SBuildActivity.h, строка 40 · prototype

```
UE_API void SBuildActivity::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105683)

<a id="sym-1105533"></a>

## SBuildActivity::AddBuildTransfer

Source/Editor/StorageServerWidgets/Internal/SBuildActivity.h, строка 42 · function

```
void SBuildActivity::AddBuildTransfer(UE::Zen::Build::FBuildServiceInstance::FBuildTransfer Transfer,FStringView Name,FStringView Platform)
```

AST · строки 42–49

```
44 Объявляет — TSharedPtr<SBuildActivity::FBuildActivity, ESPMode::ThreadSafe> NewActivity = MakeShared<FBuildActivity>();
45 Записывает в NewActivity->Name значение Name
46 Записывает в NewActivity->Platform значение Platform
47 Записывает в NewActivity->Transfer значение Transfer
48 Вызывает BuildActivities.Add(NewActivity)
```

<a id="sym-1105534"></a>

## SBuildActivity::GenerateBuildActivityRow

Source/Editor/StorageServerWidgets/Internal/SBuildActivity.h, строка 54 · prototype

```
TSharedRef<ITableRow> SBuildActivity::GenerateBuildActivityRow(TSharedPtr<FBuildActivity> InItem,const TSharedRef<STableViewBase> & InOwningTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1105535"></a>

## SBuildActivity::GetGridPanel

Source/Editor/StorageServerWidgets/Internal/SBuildActivity.h, строка 55 · prototype

```
TSharedRef<SWidget> SBuildActivity::GetGridPanel()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105685)

<a id="sym-1105536"></a>

## SBuildActivity::OnItemDoubleClicked

Source/Editor/StorageServerWidgets/Internal/SBuildActivity.h, строка 56 · prototype

```
void SBuildActivity::OnItemDoubleClicked(TSharedPtr<FBuildActivity,ESPMode::ThreadSafe> Item)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105687)

<a id="sym-1105537"></a>

## SBuildActivity::OnGetBuildActivityContextMenuContent

Source/Editor/StorageServerWidgets/Internal/SBuildActivity.h, строка 57 · prototype

```
TSharedPtr<SWidget> SBuildActivity::OnGetBuildActivityContextMenuContent()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105688)

<a id="sym-1105538"></a>

## SBuildActivity::CanCancelBuildActivity

Source/Editor/StorageServerWidgets/Internal/SBuildActivity.h, строка 59 · prototype

```
bool SBuildActivity::CanCancelBuildActivity() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105689)

<a id="sym-1105539"></a>

## SBuildActivity::CancelBuildActivity

Source/Editor/StorageServerWidgets/Internal/SBuildActivity.h, строка 60 · prototype

```
void SBuildActivity::CancelBuildActivity() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105690)

<a id="sym-1105540"></a>

## SBuildActivity::CanRetryBuildActivity

Source/Editor/StorageServerWidgets/Internal/SBuildActivity.h, строка 61 · prototype

```
bool SBuildActivity::CanRetryBuildActivity() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105691)

<a id="sym-1105541"></a>

## SBuildActivity::RetryBuildActivity

Source/Editor/StorageServerWidgets/Internal/SBuildActivity.h, строка 62 · prototype

```
void SBuildActivity::RetryBuildActivity()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105692)

<a id="sym-1105542"></a>

## SBuildActivity::OpenDestinationForBuildActivity

Source/Editor/StorageServerWidgets/Internal/SBuildActivity.h, строка 63 · prototype

```
void SBuildActivity::OpenDestinationForBuildActivity()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105693)

<a id="sym-1105543"></a>

## SBuildActivity::OpenDestinationForBuildActivity

Source/Editor/StorageServerWidgets/Internal/SBuildActivity.h, строка 64 · prototype

```
void SBuildActivity::OpenDestinationForBuildActivity(TSharedPtr<UE::Zen::Build::FBuildServiceInstance> ServiceInstance,TSharedPtr<FBuildActivity> Item)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105694)

<a id="sym-1105544"></a>

## SBuildActivity::CanClearBuildActivity

Source/Editor/StorageServerWidgets/Internal/SBuildActivity.h, строка 65 · prototype

```
bool SBuildActivity::CanClearBuildActivity() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105695)

<a id="sym-1105545"></a>

## SBuildActivity::ClearBuildActivity

Source/Editor/StorageServerWidgets/Internal/SBuildActivity.h, строка 66 · prototype

```
void SBuildActivity::ClearBuildActivity()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105696)

<a id="sym-1105546"></a>

## SBuildActivity::CanViewLogForBuildActivity

Source/Editor/StorageServerWidgets/Internal/SBuildActivity.h, строка 67 · prototype

```
bool SBuildActivity::CanViewLogForBuildActivity() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105697)

<a id="sym-1105547"></a>

## SBuildActivity::ViewLogForBuildActivity

Source/Editor/StorageServerWidgets/Internal/SBuildActivity.h, строка 68 · prototype

```
void SBuildActivity::ViewLogForBuildActivity() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105698)

<a id="sym-1105548"></a>

## SBuildActivity::ClearAllCompleted

Source/Editor/StorageServerWidgets/Internal/SBuildActivity.h, строка 69 · prototype

```
void SBuildActivity::ClearAllCompleted()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105699)

<a id="sym-1105549"></a>

## SBuildActivityTableRow::SLATE_BEGIN_ARGS

Source/Editor/StorageServerWidgets/Internal/SBuildActivity.h, строка 84 · function

```
SBuildActivityTableRow::SLATE_BEGIN_ARGS(SBuildActivityTableRow)
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1105550"></a>

## SBuildActivityTableRow::SLATE_END_ARGS

Source/Editor/StorageServerWidgets/Internal/SBuildActivity.h, строка 85 · prototype

```
SBuildActivityTableRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1105551"></a>

## SBuildActivityTableRow::GenerateWidgetForColumn

Source/Editor/StorageServerWidgets/Internal/SBuildActivity.h, строка 91 · prototype

```
TSharedRef<SWidget> SBuildActivityTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105701)

<a id="sym-1105552"></a>

## SBuildActivityTableRow::GetBorder

Source/Editor/StorageServerWidgets/Internal/SBuildActivity.h, строка 92 · prototype

```
const FSlateBrush * SBuildActivityTableRow::GetBorder() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105712)

<a id="sym-1105553"></a>

## SBuildActivityTableRow::OnBrowseClicked

Source/Editor/StorageServerWidgets/Internal/SBuildActivity.h, строка 93 · prototype

```
FReply SBuildActivityTableRow::OnBrowseClicked()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105713)

<a id="sym-1105554"></a>

## DECLARE_DELEGATE_FourParams

Source/Editor/StorageServerWidgets/Internal/SBuildArtifactSelection.h, строка 21 · prototype

```
DECLARE_DELEGATE_FourParams(FOnDownloadWithSpec,const FString &,const UE::BuildSelection::Internal::FArtifact &,const FString &,const TArray<FString> &)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDownloadWithSpec,const FString &,const UE::BuildSelection::Internal::FArtifact &,const FString &,const TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1105555"></a>

## SBuildArtifactSelection::SLATE_BEGIN_ARGS

Source/Editor/StorageServerWidgets/Internal/SBuildArtifactSelection.h, строка 26 · function

```
SBuildArtifactSelection::SLATE_BEGIN_ARGS(SBuildArtifactSelection)
```

AST · строки 26–30

```
27 Инициализирует — : _ZenServiceInstance(nullptr) , _BuildServiceInstance(nullptr)
30 Пустое тело функции.
```

<a id="sym-1105556"></a>

## SBuildArtifactSelection::SLATE_ATTRIBUTE

Source/Editor/StorageServerWidgets/Internal/SBuildArtifactSelection.h, строка 32 · prototype

```
SBuildArtifactSelection::SLATE_ATTRIBUTE(TSharedPtr<UE::Zen::FZenServiceInstance>,ZenServiceInstance)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1105557"></a>

## SBuildArtifactSelection::SLATE_ATTRIBUTE

Source/Editor/StorageServerWidgets/Internal/SBuildArtifactSelection.h, строка 33 · prototype

```
SBuildArtifactSelection::SLATE_ATTRIBUTE(TSharedPtr<UE::Zen::Build::FBuildServiceInstance>,BuildServiceInstance)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1105558"></a>

## SBuildArtifactSelection::SLATE_EVENT

Source/Editor/StorageServerWidgets/Internal/SBuildArtifactSelection.h, строка 35 · prototype

```
SBuildArtifactSelection::SLATE_EVENT(FOnDownloadWithSpec,OnDownloadWithSpec)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1105559"></a>

## SBuildArtifactSelection::HasArtifactConfigurations

Source/Editor/StorageServerWidgets/Internal/SBuildArtifactSelection.h, строка 41 · prototype

```
bool SBuildArtifactSelection::HasArtifactConfigurations() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105825)

<a id="sym-1105560"></a>

## SBuildArtifactSelection::GetSelectedConfiguration

Source/Editor/StorageServerWidgets/Internal/SBuildArtifactSelection.h, строка 42 · prototype

```
TSharedPtr<FString> SBuildArtifactSelection::GetSelectedConfiguration() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105826)

<a id="sym-1105561"></a>

## SBuildArtifactSelection::GetSelectedArtifacts

Source/Editor/StorageServerWidgets/Internal/SBuildArtifactSelection.h, строка 43 · prototype

```
const TArray<FString> & SBuildArtifactSelection::GetSelectedArtifacts() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105827)

<a id="sym-1105562"></a>

## SBuildArtifactSelection::SetAvailableConfigurations

Source/Editor/StorageServerWidgets/Internal/SBuildArtifactSelection.h, строка 44 · prototype

```
UE_API void SBuildArtifactSelection::SetAvailableConfigurations(TSet<FString> && InArtifactConfigurationSet,TMultiMap<FString,FString> && InArtifactNameMap)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105828)

<a id="sym-1105563"></a>

## SBuildArtifactSelection::Refresh

Source/Editor/StorageServerWidgets/Internal/SBuildArtifactSelection.h, строка 48 · prototype

```
UE_API void SBuildArtifactSelection::Refresh(FStringView InNamespace,FStringView InGroupDisplayName,const TMap<FString,UE::BuildSelection::Internal::FArtifact> * InNamedArtifacts,FCbObjectId InHighlightBuildId={},bool bInCanViewContents=false)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105829)

<a id="sym-1105564"></a>

## SBuildArtifactSelection::RebuildSelectedGroupArtifactHeader

Source/Editor/StorageServerWidgets/Internal/SBuildArtifactSelection.h, строка 50 · prototype

```
void SBuildArtifactSelection::RebuildSelectedGroupArtifactHeader()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105830)

<a id="sym-1105565"></a>

## SBuildArtifactSelection::RebuildSelectedGroupArtifactContents

Source/Editor/StorageServerWidgets/Internal/SBuildArtifactSelection.h, строка 51 · prototype

```
void SBuildArtifactSelection::RebuildSelectedGroupArtifactContents()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105834)

<a id="sym-1105566"></a>

## SBuildArtifactSelection::SetSelectedConfiguration

Source/Editor/StorageServerWidgets/Internal/SBuildArtifactSelection.h, строка 52 · prototype

```
void SBuildArtifactSelection::SetSelectedConfiguration(const TSharedPtr<FString> InSelectedConfiguration)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105845)

<a id="sym-1105567"></a>

## SBuildArtifactSelection::CreateArtifactMenuWidget

Source/Editor/StorageServerWidgets/Internal/SBuildArtifactSelection.h, строка 53 · prototype

```
TSharedRef<SWidget> SBuildArtifactSelection::CreateArtifactMenuWidget(UE::BuildSelection::Internal::FArtifact * Artifact,const FString & ArtifactName)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105846)

<a id="sym-1105568"></a>

## SBuildLogin::SLATE_BEGIN_ARGS

Source/Editor/StorageServerWidgets/Internal/SBuildLogin.h, строка 17 · function

```
SBuildLogin::SLATE_BEGIN_ARGS(SBuildLogin)
```

AST · строки 17–20

```
18 Инициализирует — : _ZenServiceInstance(nullptr) , _BuildServiceInstance(nullptr)
20 Пустое тело функции.
```

<a id="sym-1105569"></a>

## SBuildLogin::SLATE_ATTRIBUTE

Source/Editor/StorageServerWidgets/Internal/SBuildLogin.h, строка 22 · prototype

```
SBuildLogin::SLATE_ATTRIBUTE(TSharedPtr<UE::Zen::FZenServiceInstance>,ZenServiceInstance)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1105570"></a>

## SBuildLogin::SLATE_ATTRIBUTE

Source/Editor/StorageServerWidgets/Internal/SBuildLogin.h, строка 23 · prototype

```
SBuildLogin::SLATE_ATTRIBUTE(TSharedPtr<UE::Zen::Build::FBuildServiceInstance>,BuildServiceInstance)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1105571"></a>

## SBuildLogin::SLATE_END_ARGS

Source/Editor/StorageServerWidgets/Internal/SBuildLogin.h, строка 25 · prototype

```
SBuildLogin::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1105572"></a>

## SBuildLogin::GetEffectiveConnectionState

Source/Editor/StorageServerWidgets/Internal/SBuildLogin.h, строка 30 · prototype

```
UE::Zen::Build::FBuildServiceInstance::EConnectionState SBuildLogin::GetEffectiveConnectionState(TSharedPtr<UE::Zen::Build::FBuildServiceInstance> ServiceInstance) const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105857)

<a id="sym-1105573"></a>

## SBuildLogin::GetGridPanel

Source/Editor/StorageServerWidgets/Internal/SBuildLogin.h, строка 31 · prototype

```
TSharedRef<SWidget> SBuildLogin::GetGridPanel()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105858)

<a id="sym-1105574"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 34 · prototype

```
DECLARE_DELEGATE_TwoParams(FPreBuildTransfer,FString &,UE::Zen::Build::EBuildTransferRequestFlags &)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (FPreBuildTransfer,FString &,UE::Zen::Build::EBuildTransferRequestFlags &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1105575"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 36 · prototype

```
DECLARE_DELEGATE_TwoParams(FPreOplogBuildTransfer,FString &,UE::Zen::Build::EBuildTransferRequestFlags &)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (FPreOplogBuildTransfer,FString &,UE::Zen::Build::EBuildTransferRequestFlags &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1105576"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 38 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnBuildTransferStarted,UE::Zen::Build::FBuildServiceInstance::FBuildTransfer,FStringView,FStringView)
```

Явное объявление · строки 38–38

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBuildTransferStarted,UE::Zen::Build::FBuildServiceInstance::FBuildTransfer,FStringView,FStringView). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1105577"></a>

## SBuildSelection::SLATE_BEGIN_ARGS

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 44 · function

```
SBuildSelection::SLATE_BEGIN_ARGS(SBuildSelection)
```

AST · строки 44–47

```
45 Инициализирует — : _ZenServiceInstance(nullptr) , _BuildServiceInstance(nullptr)
47 Пустое тело функции.
```

<a id="sym-1105578"></a>

## SBuildSelection::SLATE_ATTRIBUTE

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 49 · prototype

```
SBuildSelection::SLATE_ATTRIBUTE(TSharedPtr<UE::Zen::FZenServiceInstance>,ZenServiceInstance)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1105579"></a>

## SBuildSelection::SLATE_ATTRIBUTE

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 50 · prototype

```
SBuildSelection::SLATE_ATTRIBUTE(TSharedPtr<UE::Zen::Build::FBuildServiceInstance>,BuildServiceInstance)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1105580"></a>

## SBuildSelection::Construct

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 69 · prototype

```
UE_API void SBuildSelection::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105866)

<a id="sym-1105581"></a>

## SBuildSelection::ActOnBuildArtifact

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 77 · prototype

```
UE_API void SBuildSelection::ActOnBuildArtifact(EBuildArtifactAction Action,const UE::Zen::Build::FBuildReference & BuildReference,bool bRebuildLists=true)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105869)

<a id="sym-1105582"></a>

## SBuildSelection::MakeKnownBuildTypePattern

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 95 · prototype

```
TPair<FRegexPattern,FKnownBuildType> SBuildSelection::MakeKnownBuildTypePattern(const FStringView InPattern,EBuildType Type,FText && InText,int InDefaultSelectionOrdering=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1105583"></a>

## SBuildSelection::GetSelectedBuildType

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 96 · prototype

```
EBuildType SBuildSelection::GetSelectedBuildType() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105874)

<a id="sym-1105584"></a>

## SBuildSelection::RebuildLists

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 97 · prototype

```
void SBuildSelection::RebuildLists()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105875)

<a id="sym-1105585"></a>

## SBuildSelection::RegenerateBuildGroups

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 98 · prototype

```
void SBuildSelection::RegenerateBuildGroups(UE::Zen::Build::FListBuildsState & ListBuildsState)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105884)

<a id="sym-1105586"></a>

## SBuildSelection::RefreshPresentedBuildGroups

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 99 · prototype

```
void SBuildSelection::RefreshPresentedBuildGroups()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105886)

<a id="sym-1105587"></a>

## SBuildSelection::RegenerateActivePlatformFilters

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 100 · prototype

```
void SBuildSelection::RegenerateActivePlatformFilters()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105895)

<a id="sym-1105588"></a>

## SBuildSelection::ValidateBuildGroupSelection

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 101 · prototype

```
void SBuildSelection::ValidateBuildGroupSelection()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105896)

<a id="sym-1105589"></a>

## SBuildSelection::OnGenerateTextBlockFromString

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 102 · prototype

```
TSharedRef<SWidget> SBuildSelection::OnGenerateTextBlockFromString(TSharedPtr<FString> Item)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105897)

<a id="sym-1105590"></a>

## SBuildSelection::OnGenerateBuildTypeTextBlockFromString

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 103 · prototype

```
TSharedRef<SWidget> SBuildSelection::OnGenerateBuildTypeTextBlockFromString(TSharedPtr<FString> Item)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105898)

<a id="sym-1105591"></a>

## SBuildSelection::DoesPassAllViewFilters

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 104 · prototype

```
bool SBuildSelection::DoesPassAllViewFilters(TSharedPtr<FBuildGroup> InItem) const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105899)

<a id="sym-1105592"></a>

## SBuildSelection::PostViewFilterChange

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 105 · prototype

```
void SBuildSelection::PostViewFilterChange()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105900)

<a id="sym-1105593"></a>

## SBuildSelection::BuildGroupIsSelectableOrNavigable

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 106 · prototype

```
bool SBuildSelection::BuildGroupIsSelectableOrNavigable(TSharedPtr<FBuildGroup> InItem) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1105594"></a>

## SBuildSelection::GenerateBuildGroupRow

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 107 · prototype

```
TSharedRef<ITableRow> SBuildSelection::GenerateBuildGroupRow(TSharedPtr<FBuildGroup> InItem,const TSharedRef<STableViewBase> & InOwningTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1105595"></a>

## SBuildSelection::OnGetBuildGroupContextMenuContent

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 108 · prototype

```
TSharedPtr<SWidget> SBuildSelection::OnGetBuildGroupContextMenuContent() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105903)

<a id="sym-1105596"></a>

## SBuildSelection::OnChooseDestinationDirectoryClicked

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 109 · prototype

```
void SBuildSelection::OnChooseDestinationDirectoryClicked()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105933)

<a id="sym-1105597"></a>

## SBuildSelection::OnChooseTransferFilterClicked

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 110 · prototype

```
void SBuildSelection::OnChooseTransferFilterClicked()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105934)

<a id="sym-1105598"></a>

## SBuildSelection::GetBuildDestinationPanel

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 111 · prototype

```
TSharedRef<SWidget> SBuildSelection::GetBuildDestinationPanel()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105935)

<a id="sym-1105599"></a>

## SBuildSelection::GetGridPanel

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 112 · prototype

```
TSharedRef<SWidget> SBuildSelection::GetGridPanel()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105950)

<a id="sym-1105600"></a>

## SBuildSelection::RefreshArtifactSelectionWidget

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 113 · prototype

```
void SBuildSelection::RefreshArtifactSelectionWidget(TSharedPtr<FBuildGroup> Item)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1133](symbols-1106.md#sym-1105907)

<a id="sym-1105601"></a>

## SBuildSelection::BuildGroupSelectionChanged

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 114 · prototype

```
void SBuildSelection::BuildGroupSelectionChanged(TSharedPtr<FBuildGroup> Item,ESelectInfo::Type SelectInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1105602"></a>

## SBuildSelection::GetColumnSortMode

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 115 · prototype

```
EColumnSortMode::Type SBuildSelection::GetColumnSortMode(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105908)

<a id="sym-1105603"></a>

## SBuildSelection::OnColumnSortModeChanged

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 116 · prototype

```
void SBuildSelection::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105909)

<a id="sym-1105604"></a>

## SBuildSelection::EnforceTargetedBuildActionOnGroup

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 117 · prototype

```
void SBuildSelection::EnforceTargetedBuildActionOnGroup()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105873)

<a id="sym-1105605"></a>

## SBuildSelection::ConvertBuildTypeToText

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 119 · prototype

```
FText SBuildSelection::ConvertBuildTypeToText(const FString & InBuildType)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105911)

<a id="sym-1105606"></a>

## SBuildSelection::ConvertBuildTypeToDefaultSelectionOrdering

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 120 · prototype

```
int SBuildSelection::ConvertBuildTypeToDefaultSelectionOrdering(const FString & InBuildType)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105912)

<a id="sym-1105607"></a>

## SBuildSelection::SetUserSelectedDestination

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 122 · prototype

```
void SBuildSelection::SetUserSelectedDestination(const FStringView InDestination)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105913)

<a id="sym-1105608"></a>

## SBuildSelection::GetUserSelectedDestination

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 123 · prototype

```
FString SBuildSelection::GetUserSelectedDestination() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105916)

<a id="sym-1105609"></a>

## SBuildSelection::GetDefaultDestination

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 124 · prototype

```
FString SBuildSelection::GetDefaultDestination() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105917)

<a id="sym-1105610"></a>

## SBuildSelection::GetEffectiveDestination

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 125 · prototype

```
FString SBuildSelection::GetEffectiveDestination() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105918)

<a id="sym-1105611"></a>

## SBuildSelection::SetUserSelectedAppendBuildNameToDestination

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 127 · prototype

```
void SBuildSelection::SetUserSelectedAppendBuildNameToDestination(bool bAppendBuildNameToDestination)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105914)

<a id="sym-1105612"></a>

## SBuildSelection::SetUserSelectedTransferFilter

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 128 · prototype

```
void SBuildSelection::SetUserSelectedTransferFilter(const FStringView InIncludeFilter,const FStringView InExcludeFilter)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105915)

<a id="sym-1105613"></a>

## SBuildSelection::SetSelectedStream

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 130 · prototype

```
void SBuildSelection::SetSelectedStream(const TSharedPtr<FString> InSelectedStream)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105919)

<a id="sym-1105614"></a>

## SBuildSelection::SetSelectedProject

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 131 · prototype

```
void SBuildSelection::SetSelectedProject(const TSharedPtr<FString> InSelectedProject)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105920)

<a id="sym-1105615"></a>

## SBuildSelection::SetSelectedBuildType

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 132 · prototype

```
void SBuildSelection::SetSelectedBuildType(const TSharedPtr<FString> InBuildType)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105921)

<a id="sym-1105616"></a>

## SBuildSelection::SetIncludePreflights

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 133 · prototype

```
void SBuildSelection::SetIncludePreflights(const bool bInIncludePreflights)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105922)

<a id="sym-1105617"></a>

## SBuildSelection::SetUserSelectedProjectDictionaryRoot

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 135 · prototype

```
void SBuildSelection::SetUserSelectedProjectDictionaryRoot(FStringView InRoot)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105923)

<a id="sym-1105618"></a>

## SBuildSelection::SetFallbackProjectDictionaryRoot

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 136 · prototype

```
void SBuildSelection::SetFallbackProjectDictionaryRoot(FStringView InRoot)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105924)

<a id="sym-1105619"></a>

## SBuildSelection::SanitizeForPath

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 138 · prototype

```
FString SBuildSelection::SanitizeForPath(const FString & InString)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105925)

<a id="sym-1105620"></a>

## SBuildSelection::SanitizeForZenId

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 139 · prototype

```
FString SBuildSelection::SanitizeForZenId(const FString & InString)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105926)

<a id="sym-1105621"></a>

## SBuildSelection::SanitizeBranch

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 140 · prototype

```
FString SBuildSelection::SanitizeBranch(const FString & InString)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105927)

<a id="sym-1105622"></a>

## SBuildSelection::SanitizeBucket

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 141 · prototype

```
FString SBuildSelection::SanitizeBucket(const FString & InString)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105928)

<a id="sym-1105623"></a>

## SBuildSelection::LexToString

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 143 · prototype

```
const TCHAR * SBuildSelection::LexToString(EBuildType BuildType)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105929)

<a id="sym-1105624"></a>

## SBuildSelection::ExploreDestination_OnClicked

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 145 · prototype

```
FReply SBuildSelection::ExploreDestination_OnClicked()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105930)

<a id="sym-1105625"></a>

## SBuildSelection::DownloadSelectedArtifactsInSelectedBuildGroup

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 146 · prototype

```
void SBuildSelection::DownloadSelectedArtifactsInSelectedBuildGroup()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105931)

<a id="sym-1105626"></a>

## SBuildSelection::DownloadItem

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 147 · prototype

```
bool SBuildSelection::DownloadItem(const FBuildGroup & Group,const FString & ArtifactName,const UE::BuildSelection::Internal::FArtifact & Artifact,FString && DownloadSpecJSONContents=FString (),TArray<FString> && PartNames=TArray<FString> ())
```

[Разбор связанной реализации](symbols-1106.md#sym-1105932)

<a id="sym-1105627"></a>

## SBuildGroupTableRow::SLATE_BEGIN_ARGS

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 217 · function

```
SBuildGroupTableRow::SLATE_BEGIN_ARGS(SBuildGroupTableRow)
```

AST · строки 217–217

```
217 Пустое тело функции.
```

<a id="sym-1105628"></a>

## SBuildGroupTableRow::SLATE_END_ARGS

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 218 · prototype

```
SBuildGroupTableRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1105629"></a>

## SBuildGroupTableRow::GenerateWidgetForColumn

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 221 · prototype

```
TSharedRef<SWidget> SBuildGroupTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105972)

<a id="sym-1105630"></a>

## SBuildGroupTableRow::GetBorder

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 222 · prototype

```
const FSlateBrush * SBuildGroupTableRow::GetBorder() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105973)

<a id="sym-1105631"></a>

## SBuildGroupTableRow::OnBrowseClicked

Source/Editor/StorageServerWidgets/Internal/SBuildSelection.h, строка 223 · prototype

```
FReply SBuildGroupTableRow::OnBrowseClicked()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105974)

<a id="sym-1105632"></a>

## SBuildTransferFilters::SLATE_BEGIN_ARGS

Source/Editor/StorageServerWidgets/Internal/SBuildTransferFilters.h, строка 19 · function

```
SBuildTransferFilters::SLATE_BEGIN_ARGS(SBuildTransferFilters)
```

AST · строки 19–22

```
20 Инициализирует — : _IncludeFilter(nullptr) , _ExcludeFilter(nullptr)
22 Пустое тело функции.
```

<a id="sym-1105633"></a>

## SBuildTransferFilters::SLATE_ATTRIBUTE

Source/Editor/StorageServerWidgets/Internal/SBuildTransferFilters.h, строка 24 · prototype

```
SBuildTransferFilters::SLATE_ATTRIBUTE(TSharedPtr<FString>,IncludeFilter)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1105634"></a>

## SBuildTransferFilters::SLATE_ATTRIBUTE

Source/Editor/StorageServerWidgets/Internal/SBuildTransferFilters.h, строка 25 · prototype

```
SBuildTransferFilters::SLATE_ATTRIBUTE(TSharedPtr<FString>,ExcludeFilter)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1105635"></a>

## SBuildTransferFilters::SLATE_END_ARGS

Source/Editor/StorageServerWidgets/Internal/SBuildTransferFilters.h, строка 27 · prototype

```
SBuildTransferFilters::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1105636"></a>

## SBuildTransferFilters::GetIncludeFilter

Source/Editor/StorageServerWidgets/Internal/SBuildTransferFilters.h, строка 31 · function

```
FString SBuildTransferFilters::GetIncludeFilter() const
```

AST · строки 31–31

```
31 Возвращает IncludeFilter
```

<a id="sym-1105637"></a>

## SBuildTransferFilters::GetExcludeFilter

Source/Editor/StorageServerWidgets/Internal/SBuildTransferFilters.h, строка 32 · function

```
FString SBuildTransferFilters::GetExcludeFilter() const
```

AST · строки 32–32

```
32 Возвращает ExcludeFilter
```

<a id="sym-1105638"></a>

## SBuildTransferFilters::GetGridPanel

Source/Editor/StorageServerWidgets/Internal/SBuildTransferFilters.h, строка 35 · prototype

```
TSharedRef<SWidget> SBuildTransferFilters::GetGridPanel()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105976)

<a id="sym-1105639"></a>

## SZenCacheStatistics::SLATE_BEGIN_ARGS

Source/Editor/StorageServerWidgets/Internal/SZenCacheStatistics.h, строка 17 · function

```
SZenCacheStatistics::SLATE_BEGIN_ARGS(SZenCacheStatistics)
```

AST · строки 17–19

```
18 Инициализирует — : _ZenServiceInstance(nullptr)
19 Пустое тело функции.
```

<a id="sym-1105640"></a>

## SZenCacheStatistics::SLATE_ATTRIBUTE

Source/Editor/StorageServerWidgets/Internal/SZenCacheStatistics.h, строка 21 · prototype

```
SZenCacheStatistics::SLATE_ATTRIBUTE(TSharedPtr<UE::Zen::FZenServiceInstance>,ZenServiceInstance)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1105641"></a>

## SZenCacheStatistics::SLATE_END_ARGS

Source/Editor/StorageServerWidgets/Internal/SZenCacheStatistics.h, строка 23 · prototype

```
SZenCacheStatistics::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1105642"></a>

## SZenCacheStatistics::GetGridPanel

Source/Editor/StorageServerWidgets/Internal/SZenCacheStatistics.h, строка 29 · prototype

```
UE_API TSharedRef<SWidget> SZenCacheStatistics::GetGridPanel()
```

[Разбор связанной реализации](symbols-1106.md#sym-1106000)

<a id="sym-1105643"></a>

## SZenCacheStatistics::UpdateGridPanels

Source/Editor/StorageServerWidgets/Internal/SZenCacheStatistics.h, строка 31 · prototype

```
UE_API EActiveTimerReturnType SZenCacheStatistics::UpdateGridPanels(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105999)

<a id="sym-1105644"></a>

## SZenCidStoreStatistics::SLATE_BEGIN_ARGS

Source/Editor/StorageServerWidgets/Internal/SZenCidStoreStatistics.h, строка 17 · function

```
SZenCidStoreStatistics::SLATE_BEGIN_ARGS(SZenCidStoreStatistics)
```

AST · строки 17–19

```
18 Инициализирует — : _ZenServiceInstance(nullptr)
19 Пустое тело функции.
```

<a id="sym-1105645"></a>

## SZenCidStoreStatistics::SLATE_ATTRIBUTE

Source/Editor/StorageServerWidgets/Internal/SZenCidStoreStatistics.h, строка 21 · prototype

```
SZenCidStoreStatistics::SLATE_ATTRIBUTE(TSharedPtr<UE::Zen::FZenServiceInstance>,ZenServiceInstance)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1105646"></a>

## SZenCidStoreStatistics::SLATE_END_ARGS

Source/Editor/StorageServerWidgets/Internal/SZenCidStoreStatistics.h, строка 23 · prototype

```
SZenCidStoreStatistics::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1105647"></a>

## SZenCidStoreStatistics::GetGridPanel

Source/Editor/StorageServerWidgets/Internal/SZenCidStoreStatistics.h, строка 29 · prototype

```
UE_API TSharedRef<SWidget> SZenCidStoreStatistics::GetGridPanel()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106014)

<a id="sym-1105648"></a>

## SZenCidStoreStatistics::UpdateGridPanels

Source/Editor/StorageServerWidgets/Internal/SZenCidStoreStatistics.h, строка 31 · prototype

```
UE_API EActiveTimerReturnType SZenCidStoreStatistics::UpdateGridPanels(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106013)

<a id="sym-1105649"></a>

## SZenStoreStausDialog::SLATE_BEGIN_ARGS

Source/Editor/StorageServerWidgets/Internal/SZenDialogs.h, строка 17 · function

```
SZenStoreStausDialog::SLATE_BEGIN_ARGS(SZenStoreStausDialog)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1105650"></a>

## SZenStoreStausDialog::SLATE_END_ARGS

Source/Editor/StorageServerWidgets/Internal/SZenDialogs.h, строка 18 · prototype

```
SZenStoreStausDialog::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1105651"></a>

## SZenProjectStatistics::SLATE_BEGIN_ARGS

Source/Editor/StorageServerWidgets/Internal/SZenProjectStatistics.h, строка 17 · function

```
SZenProjectStatistics::SLATE_BEGIN_ARGS(SZenProjectStatistics)
```

AST · строки 17–19

```
18 Инициализирует — : _ZenServiceInstance(nullptr)
19 Пустое тело функции.
```

<a id="sym-1105652"></a>

## SZenProjectStatistics::SLATE_ATTRIBUTE

Source/Editor/StorageServerWidgets/Internal/SZenProjectStatistics.h, строка 21 · prototype

```
SZenProjectStatistics::SLATE_ATTRIBUTE(TSharedPtr<UE::Zen::FZenServiceInstance>,ZenServiceInstance)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1105653"></a>

## SZenProjectStatistics::SLATE_END_ARGS

Source/Editor/StorageServerWidgets/Internal/SZenProjectStatistics.h, строка 23 · prototype

```
SZenProjectStatistics::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1105654"></a>

## SZenProjectStatistics::GetGridPanel

Source/Editor/StorageServerWidgets/Internal/SZenProjectStatistics.h, строка 29 · prototype

```
UE_API TSharedRef<SWidget> SZenProjectStatistics::GetGridPanel()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106023)

<a id="sym-1105655"></a>

## SZenProjectStatistics::UpdateGridPanels

Source/Editor/StorageServerWidgets/Internal/SZenProjectStatistics.h, строка 31 · prototype

```
UE_API EActiveTimerReturnType SZenProjectStatistics::UpdateGridPanels(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106022)

<a id="sym-1105656"></a>

## SZenServiceStatus::SLATE_BEGIN_ARGS

Source/Editor/StorageServerWidgets/Internal/SZenServiceStatus.h, строка 17 · function

```
SZenServiceStatus::SLATE_BEGIN_ARGS(SZenServiceStatus)
```

AST · строки 17–19

```
18 Инициализирует — : _ZenServiceInstance(nullptr)
19 Пустое тело функции.
```

<a id="sym-1105657"></a>

## SZenServiceStatus::SLATE_ATTRIBUTE

Source/Editor/StorageServerWidgets/Internal/SZenServiceStatus.h, строка 21 · prototype

```
SZenServiceStatus::SLATE_ATTRIBUTE(TSharedPtr<UE::Zen::FZenServiceInstance>,ZenServiceInstance)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1105658"></a>

## SZenServiceStatus::SLATE_END_ARGS

Source/Editor/StorageServerWidgets/Internal/SZenServiceStatus.h, строка 23 · prototype

```
SZenServiceStatus::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1105659"></a>

## SZenServiceStatus::GetCurrentState

Source/Editor/StorageServerWidgets/Internal/SZenServiceStatus.h, строка 45 · prototype

```
UE_API const FState & SZenServiceStatus::GetCurrentState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1105660"></a>

## SZenServiceStatus::GetGridPanel

Source/Editor/StorageServerWidgets/Internal/SZenServiceStatus.h, строка 46 · prototype

```
UE_API TSharedRef<SWidget> SZenServiceStatus::GetGridPanel()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106035)

<a id="sym-1105661"></a>

## SZenServiceStatus::ExploreDataPath_OnClicked

Source/Editor/StorageServerWidgets/Internal/SZenServiceStatus.h, строка 47 · prototype

```
UE_API FReply SZenServiceStatus::ExploreDataPath_OnClicked()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106032)

<a id="sym-1105662"></a>

## SZenServiceStatus::ExploreExecutablePath_OnClicked

Source/Editor/StorageServerWidgets/Internal/SZenServiceStatus.h, строка 48 · prototype

```
UE_API FReply SZenServiceStatus::ExploreExecutablePath_OnClicked()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106033)

<a id="sym-1105663"></a>

## SZenServiceStatus::UpdateState

Source/Editor/StorageServerWidgets/Internal/SZenServiceStatus.h, строка 50 · prototype

```
UE_API EActiveTimerReturnType SZenServiceStatus::UpdateState(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106031)

<a id="sym-1105664"></a>

## SZenWorkspaces::SLATE_BEGIN_ARGS

Source/Editor/StorageServerWidgets/Internal/SZenWorkspaces.h, строка 19 · function

```
SZenWorkspaces::SLATE_BEGIN_ARGS(SZenWorkspaces)
```

AST · строки 19–22

```
20 Инициализирует — : _ZenServiceInstance(nullptr)
21 Пустое тело функции.
```

<a id="sym-1105665"></a>

## SZenWorkspaces::SLATE_ATTRIBUTE

Source/Editor/StorageServerWidgets/Internal/SZenWorkspaces.h, строка 24 · prototype

```
SZenWorkspaces::SLATE_ATTRIBUTE(TSharedPtr<UE::Zen::FZenServiceInstance>,ZenServiceInstance)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1105666"></a>

## SZenWorkspaces::SLATE_ATTRIBUTE

Source/Editor/StorageServerWidgets/Internal/SZenWorkspaces.h, строка 25 · prototype

```
SZenWorkspaces::SLATE_ATTRIBUTE(float,UpdateFrequency)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1105667"></a>

## SZenWorkspaces::SLATE_END_ARGS

Source/Editor/StorageServerWidgets/Internal/SZenWorkspaces.h, строка 27 · prototype

```
SZenWorkspaces::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1105668"></a>

## SZenWorkspaces::GetWorkspaceCount

Source/Editor/StorageServerWidgets/Internal/SZenWorkspaces.h, строка 31 · function

```
int32 SZenWorkspaces::GetWorkspaceCount() const
```

Возвращает результат Workspaces.ZenWorkspaces.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает Workspaces.ZenWorkspaces.Num()
```

<a id="sym-1105669"></a>

## SZenWorkspaces::UpdateWorkspaces

Source/Editor/StorageServerWidgets/Internal/SZenWorkspaces.h, строка 32 · prototype

```
void SZenWorkspaces::UpdateWorkspaces(float InDeltaTime,bool bForce=false)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106079)

<a id="sym-1105670"></a>

## SZenWorkspaces::GetWorkspaceList

Source/Editor/StorageServerWidgets/Internal/SZenWorkspaces.h, строка 35 · prototype

```
TSharedRef<SWidget> SZenWorkspaces::GetWorkspaceList()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106074)

<a id="sym-1105671"></a>

## SZenWorkspaces::ZenWorkspacesArea_Toggle

Source/Editor/StorageServerWidgets/Internal/SZenWorkspaces.h, строка 37 · prototype

```
FReply SZenWorkspaces::ZenWorkspacesArea_Toggle() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106075)

<a id="sym-1105672"></a>

## SZenWorkspaces::OnBackToMainWidget

Source/Editor/StorageServerWidgets/Internal/SZenWorkspaces.h, строка 39 · prototype

```
FReply SZenWorkspaces::OnBackToMainWidget()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106076)

<a id="sym-1105673"></a>

## SZenWorkspaces::OnCreateNewWorkspaceClicked

Source/Editor/StorageServerWidgets/Internal/SZenWorkspaces.h, строка 40 · prototype

```
FReply SZenWorkspaces::OnCreateNewWorkspaceClicked()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106077)

<a id="sym-1105674"></a>

## SZenWorkspaces::ZenWorkspacesArea_Icon

Source/Editor/StorageServerWidgets/Internal/SZenWorkspaces.h, строка 42 · prototype

```
const FSlateBrush * SZenWorkspaces::ZenWorkspacesArea_Icon() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106078)

<a id="sym-1105675"></a>

## UE::Zen::FServiceInstanceManager::GetZenServiceInstance

Source/Editor/StorageServerWidgets/Internal/ZenServiceInstanceManager.h, строка 17 · prototype

```
UE_API TSharedPtr<FZenServiceInstance> UE::Zen::FServiceInstanceManager::GetZenServiceInstance() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106080)

<a id="sym-1105676"></a>

## UE::BuildSelection::Internal::ConformSelection

Source/Editor/StorageServerWidgets/Private/BuildSelectionInternal.cpp, строка 9 · function

```
void UE::BuildSelection::Internal::ConformSelection(TSharedPtr<FString> & SelectedItem,const TArray<TSharedPtr<FString>> & SelectionList)
```

AST · строки 9–23

```
11 Если (!SelectedItem)
13   Записывает в SelectedItem значение SelectionList.IsEmpty() ? nullptr : SelectionList[0]
14   Завершает вызов без значения
17 Объявляет — const TSharedPtr<FString>* FoundSelectionListItem = SelectionList.FindByPredicate([&SelectedItem](const TSharedPtr<FString>& Item) { return *Item == *SelectedItem; });
22 Записывает в SelectedItem значение FoundSelectionListItem ? *FoundSelectionListItem : SelectionList.IsEmpty() ? nullptr : SelectionList[0]
```

<a id="sym-1105677"></a>

## UE::BuildSelection::Internal::ConformSelection::__anonb6cc4d9b0102

Source/Editor/StorageServerWidgets/Private/BuildSelectionInternal.cpp, строка 18 · function

```
UE::BuildSelection::Internal::ConformSelection::__anonb6cc4d9b0102(const TSharedPtr<FString>& Item)
```

Лямбда AST · строки 18–20

```
17 Захват лямбды — [&SelectedItem]
19 Возвращает *Item == *SelectedItem
```

<a id="sym-1105678"></a>

## UE::BuildSelection::Internal::WriteSetting

Source/Editor/StorageServerWidgets/Private/BuildSelectionInternal.cpp, строка 25 · function

```
bool UE::BuildSelection::Internal::WriteSetting(const FStringView InSectionName,const FStringView InKeyName,const FStringView InValue)
```

AST · строки 25–32

```
27 Объявляет — static const FString SectionName = TEXT("Unreal Engine/Build Storage");
28 Объявляет — const FString FinalSectionName = InSectionName.IsEmpty() ? SectionName : FPaths::Combine(SectionName, InSectionName);
29 Объявляет — const FString FinalKeyName(InKeyName);
30 Объявляет — FString Value(InValue);
31 Возвращает FPlatformMisc::SetStoredValue(TEXT("Epic Games"), FinalSectionName, FinalKeyName, Value)
```

<a id="sym-1105679"></a>

## UE::BuildSelection::Internal::WriteSetting

Source/Editor/StorageServerWidgets/Private/BuildSelectionInternal.cpp, строка 34 · function

```
bool UE::BuildSelection::Internal::WriteSetting(const FStringView InKeyName,const FStringView InValue)
```

AST · строки 34–37

```
36 Возвращает WriteSetting(TEXT(""), InKeyName, InValue)
```

<a id="sym-1105680"></a>

## UE::BuildSelection::Internal::ReadSetting

Source/Editor/StorageServerWidgets/Private/BuildSelectionInternal.cpp, строка 39 · function

```
bool UE::BuildSelection::Internal::ReadSetting(const FStringView InSectionName,const FStringView InKeyName,FString & OutValue)
```

AST · строки 39–45

```
41 Объявляет — static const FString SectionName = TEXT("Unreal Engine/Build Storage");
42 Объявляет — const FString FinalSectionName = InSectionName.IsEmpty() ? SectionName : FPaths::Combine(SectionName, InSectionName);
43 Объявляет — const FString FinalKeyName(InKeyName);
44 Возвращает FPlatformMisc::GetStoredValue(TEXT("Epic Games"), FinalSectionName, FinalKeyName, OutValue)
```

<a id="sym-1105681"></a>

## UE::BuildSelection::Internal::ReadSetting

Source/Editor/StorageServerWidgets/Private/BuildSelectionInternal.cpp, строка 47 · function

```
bool UE::BuildSelection::Internal::ReadSetting(const FStringView InKeyName,FString & OutValue)
```

AST · строки 47–50

```
49 Возвращает ReadSetting(TEXT(""), InKeyName, OutValue)
```

<a id="sym-1105682"></a>

## UE::Zen::Build::FServiceInstanceManager::GetBuildServiceInstance

Source/Editor/StorageServerWidgets/Private/BuildServiceInstanceManager.cpp, строка 10 · function

```
TSharedPtr<FBuildServiceInstance> UE::Zen::Build::FServiceInstanceManager::GetBuildServiceInstance() const
```

AST · строки 10–17

```
12 Если (!CurrentInstance)
14   Записывает в CurrentInstance значение MakeShared<FBuildServiceInstance>()
16 Возвращает CurrentInstance
```

<a id="sym-1105683"></a>

## SBuildActivity::Construct

Source/Editor/StorageServerWidgets/Private/SBuildActivity.cpp, строка 35 · function

```
void SBuildActivity::Construct(const FArguments & InArgs)
```

AST · строки 35–52

```
37 Записывает в ZenServiceInstance значение InArgs._ZenServiceInstance
38 Записывает в BuildServiceInstance значение InArgs._BuildServiceInstance
40 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0, 0, 0, 0) .Expose(GridSlot) [ GetGridPanel() ] ]
```

<a id="sym-1105684"></a>

## SBuildActivity::GenerateBuildActivityRow

Source/Editor/StorageServerWidgets/Private/SBuildActivity.cpp, строка 54 · function

```
TSharedRef<ITableRow> SBuildActivity::GenerateBuildActivityRow(FBuildActivityPtr InItem,const TSharedRef<STableViewBase> & InOwningTable)
```

AST · строки 54–57

```
56 Возвращает SNew(SBuildActivityTableRow, InOwningTable, InItem, BuildServiceInstance.Get())
```

<a id="sym-1105685"></a>

## SBuildActivity::GetGridPanel

Source/Editor/StorageServerWidgets/Private/SBuildActivity.cpp, строка 59 · function

```
TSharedRef<SWidget> SBuildActivity::GetGridPanel()
```

AST · строки 59–114

```
61 Объявляет — using namespace UE::BuildActivity::Internal;
63 Объявляет — TSharedRef<SVerticalBox> Panel = SNew(SVerticalBox) .Visibility_Lambda([this]() { return BuildActivities.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible; });
69 Объявляет — const float RowMargin = 0.0f;
70 Объявляет — const float ColumnMargin = 10.0f;
71 Объявляет — const FSlateColor TitleColor = FStyleColors::AccentWhite;
72 Объявляет — const FSlateFontInfo TitleFont = FCoreStyle::GetDefaultFontStyle("Bold", 10);
74 Операция — Panel->AddSlot() .AutoHeight() [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("BuildActivity_Activity", "Activity")) ]
84 Операция — Panel->AddSlot() .AutoHeight() .Padding(FMargin(ColumnMargin, RowMargin)) [ SAssignNew(BuildActivityListView, SListView<FBuildActivityPtr>) .ListItemsSource(&BuildActivities) .OnGenerateRow(this, &SBuildActivity::GenerateBuildActivityRow) .OnMouseButtonDoubleClick(this, &SBuildActivity::OnItemDoubleClicked) .OnContextMenuOpening(this, &SBuildActivity::OnGetBuildActivityContextMenuContent) .HeaderRow ( SNew(SHeaderRow) .Visibility(EVisibility::Collapsed) + SHeaderRow::Column(FBuildActivityIds::ColStatus).DefaultLabel(LOCTEXT("BuildActivity_ActivityStatus", "Status")) .FillWidth(0.05f) + SHeaderRow::Column(FBuildActivityIds::ColName).DefaultLabel(LOCTEXT("BuildActivity_ActivityName", "Name")) .FillWidth(0.2f).HAlignCell(HAlign_Left).HAlignHeader(HAlign_Left).VAlignCell(VAlign_Center) + SHeaderRow::Column(FBuildActivityIds::ColPlatform).DefaultLabel(LOCTEXT("BuildActivity_ActivityPlatform", "Platform")) .FillWidth(0.15f).HAlignCell(HAlign_Left).HAlignHeader(HAlign_Left).VAlignCell(VAlign_Center) + SHeaderRow::Column(FBuildActivityIds::ColDuration).DefaultLabel(LOCTEXT("BuildActivity_ActivityDuration", "Duration")) .FillWidth(0.05f).HAlignCell(HAlign_Left).HAlignHeader(HAlign_Left).VAlignCell(VAlign_Center) + SHeaderRow::Column(FBuildActivityIds::ColDescription).DefaultLabel(LOCTEXT("BuildActivity_ActivityDescription", "Description")) .FillWidth(0.49f).HAlignCell(HAlign_Fill).HAlignHeader(HAlign_Center).VAlignCell(VAlign_Center) + SHeaderRow::Column(FBuildActivityIds::ColActions).DefaultLabel(LOCTEXT("BuildActivity_ActivityActions", "Actions")) .FillWidth(0.06f).HAlignCell(HAlign_Fill).HAlignHeader(HAlign_Center).VAlignCell(VAlign_Center) ) ]
113 Возвращает Panel
```

<a id="sym-1105686"></a>

## SBuildActivity::GetGridPanel::__anon302ec5780102

Source/Editor/StorageServerWidgets/Private/SBuildActivity.cpp, строка 65 · function

```
SBuildActivity::GetGridPanel::__anon302ec5780102()
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — [this]
66 Возвращает BuildActivities.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1105687"></a>

## SBuildActivity::OnItemDoubleClicked

Source/Editor/StorageServerWidgets/Private/SBuildActivity.cpp, строка 116 · function

```
void SBuildActivity::OnItemDoubleClicked(TSharedPtr<FBuildActivity,ESPMode::ThreadSafe> Item)
```

AST · строки 116–119

```
118 Вызывает OpenDestinationForBuildActivity(BuildServiceInstance.Get(), Item)
```

<a id="sym-1105688"></a>

## SBuildActivity::OnGetBuildActivityContextMenuContent

Source/Editor/StorageServerWidgets/Private/SBuildActivity.cpp, строка 121 · function

```
TSharedPtr<SWidget> SBuildActivity::OnGetBuildActivityContextMenuContent()
```

AST · строки 121–214

```
123 Объявляет — TArray<FBuildActivityPtr> SelectedItems = BuildActivityListView->GetSelectedItems();
125 Если (SelectedItems.IsEmpty())
127   Возвращает nullptr
130 Объявляет — const bool bCloseAfterSelection = true;
131 Объявляет — const bool bCloseSelfOnly = false;
132 Объявляет — const bool bSearchable = false;
133 Объявляет — const bool bRecursivelySearchable = false;
134 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, nullptr, TSharedPtr<FExtender>(), bCloseSelfOnly, &FCoreStyle::Get(), bSearchable, NAME_None, bRecursivelySearchable);
143 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("BuildActivity_OpenDestination", "Open destination"), LOCTEXT("BuildActivity_OpenDestinationTooltip", "Open the destination directory or page for the activity"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &SBuildActivity::OpenDestinationForBuildActivity) ), NAME_None, EUserInterfaceActionType::Button )
154 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("BuildActivity_ViewLog", "View log"), LOCTEXT("BuildActivity_ViewLogTooltip", "View log file for the activity"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &SBuildActivity::ViewLogForBuildActivity), FCanExecuteAction::CreateRaw(this, &SBuildActivity::CanViewLogForBuildActivity) ), NAME_None, EUserInterfaceActionType::Button )
166 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("BuildActivity_Cancel", "Cancel"), LOCTEXT("BuildActivity_CancelTooltip", "Cancel the pending or in progress activity"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &SBuildActivity::CancelBuildActivity), FCanExecuteAction::CreateRaw(this, &SBuildActivity::CanCancelBuildActivity) ), NAME_None, EUserInterfaceActionType::Button )
178 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("BuildActivity_Retry", "Retry"), LOCTEXT("BuildActivity_RetryTooltip", "Retry the failed or canceled activity"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &SBuildActivity::RetryBuildActivity), FCanExecuteAction::CreateRaw(this, &SBuildActivity::CanRetryBuildActivity) ), NAME_None, EUserInterfaceActionType::Button )
190 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("BuildActivity_Clear", "Clear"), LOCTEXT("BuildActivity_ClearTooltip", "Clear this activity if it is completed"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &SBuildActivity::ClearBuildActivity), FCanExecuteAction::CreateRaw(this, &SBuildActivity::CanClearBuildActivity) ), NAME_None, EUserInterfaceActionType::Button )
202 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("BuildActivity_ClearAllCompleted", "Clear all completed"), LOCTEXT("BuildActivity_ClearAllCompletedTooltip", "Clear all completed items"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &SBuildActivity::ClearAllCompleted) ), NAME_None, EUserInterfaceActionType::Button )
213 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1105689"></a>

## SBuildActivity::CanCancelBuildActivity

Source/Editor/StorageServerWidgets/Private/SBuildActivity.cpp, строка 216 · function

```
bool SBuildActivity::CanCancelBuildActivity() const
```

AST · строки 216–227

```
218 Объявляет — using namespace UE::Zen::Build;
220 Объявляет — TArray<FBuildActivityPtr> SelectedItems = BuildActivityListView->GetSelectedItems();
221 Если (SelectedItems.Num() != 1)
223   Возвращает false
225 Объявляет — FBuildServiceInstance::EBuildTransferStatus Status = SelectedItems[0]->Transfer.GetStatus();
226 Возвращает (Status == FBuildServiceInstance::EBuildTransferStatus::Queued) || (Status == FBuildServiceInstance::EBuildTransferStatus::Active)
```

<a id="sym-1105690"></a>

## SBuildActivity::CancelBuildActivity

Source/Editor/StorageServerWidgets/Private/SBuildActivity.cpp, строка 229 · function

```
void SBuildActivity::CancelBuildActivity() const
```

AST · строки 229–239

```
231 Объявляет — using namespace UE::Zen::Build;
233 Объявляет — TArray<FBuildActivityPtr> SelectedItems = BuildActivityListView->GetSelectedItems();
234 Если (SelectedItems.Num() != 1)
236   Завершает вызов без значения
238 Вызывает SelectedItems[0]->Transfer.RequestCancel()
```

<a id="sym-1105691"></a>

## SBuildActivity::CanRetryBuildActivity

Source/Editor/StorageServerWidgets/Private/SBuildActivity.cpp, строка 241 · function

```
bool SBuildActivity::CanRetryBuildActivity() const
```

AST · строки 241–252

```
243 Объявляет — using namespace UE::Zen::Build;
245 Объявляет — TArray<FBuildActivityPtr> SelectedItems = BuildActivityListView->GetSelectedItems();
246 Если (SelectedItems.Num() != 1)
248   Возвращает false
250 Объявляет — FBuildServiceInstance::EBuildTransferStatus Status = SelectedItems[0]->Transfer.GetStatus();
251 Возвращает (Status == FBuildServiceInstance::EBuildTransferStatus::Canceled) || (Status == FBuildServiceInstance::EBuildTransferStatus::Failed)
```

<a id="sym-1105692"></a>

## SBuildActivity::RetryBuildActivity

Source/Editor/StorageServerWidgets/Private/SBuildActivity.cpp, строка 254 · function

```
void SBuildActivity::RetryBuildActivity()
```

AST · строки 254–268

```
256 Объявляет — using namespace UE::Zen::Build;
258 Объявляет — TArray<FBuildActivityPtr> SelectedItems = BuildActivityListView->GetSelectedItems();
259 Если (SelectedItems.Num() != 1)
261   Завершает вызов без значения
263 Если (TSharedPtr<FBuildServiceInstance> ServiceInstance = BuildServiceInstance.Get())
265   Вызывает AddBuildTransfer(ServiceInstance->RepeatBuildTransfer(SelectedItems[0]->Transfer), SelectedItems[0]->Name, SelectedItems[0]->Platform)
```

<a id="sym-1105693"></a>

## SBuildActivity::OpenDestinationForBuildActivity

Source/Editor/StorageServerWidgets/Private/SBuildActivity.cpp, строка 270 · function

```
void SBuildActivity::OpenDestinationForBuildActivity()
```

AST · строки 270–278

```
272 Объявляет — TArray<FBuildActivityPtr> SelectedItems = BuildActivityListView->GetSelectedItems();
273 Если (SelectedItems.Num() != 1)
275   Завершает вызов без значения
277 Вызывает OpenDestinationForBuildActivity(BuildServiceInstance.Get(), SelectedItems[0])
```

<a id="sym-1105694"></a>

## SBuildActivity::OpenDestinationForBuildActivity

Source/Editor/StorageServerWidgets/Private/SBuildActivity.cpp, строка 280 · function

```
void SBuildActivity::OpenDestinationForBuildActivity(TSharedPtr<UE::Zen::Build::FBuildServiceInstance> ServiceInstance,TSharedPtr<FBuildActivity> Item)
```

AST · строки 280–328

```
282 Объявляет — using namespace UE::Zen::Build;
284 Если (ServiceInstance)
286   Выбор ветви — switch (Item->Transfer.GetType())
288     Ветка FBuildServiceInstance::FBuildTransfer::EType::Oplog
290       Объявляет — const FString Separator(TEXT("/"));
291       Объявляет — FString ProjectId;
292       Объявляет — FString OplogId;
293       Если (Item->Transfer.GetDestination().Split(Separator, &ProjectId, &OplogId, ESearchCase::IgnoreCase, ESearchDir::FromEnd))
295         Объявляет — UE::Zen::FZenLocalServiceRunContext RunContext;
296         Объявляет — uint16 LocalPort = 8558;
297         Если (UE::Zen::TryGetLocalServiceRunContext(RunContext))
299           Если (!UE::Zen::IsLocalServiceRunning(*RunContext.GetDataPath(), &LocalPort))
301             Вызывает UE::Zen::StartLocalService(RunContext)
302             Вызывает UE::Zen::IsLocalServiceRunning(*RunContext.GetDataPath(), &LocalPort)
305         Вызывает FPlatformProcess::LaunchURL(*FString::Printf(TEXT("http://localhost:%d/dashboard/?page=oplog&project=%s&oplog=%s"), LocalPort, *ProjectId, *OplogId), nullptr, nullptr)
308       Выходит из ближайшего цикла или switch — break;
309     Ветка FBuildServiceInstance::FBuildTransfer::EType::Files
311       Объявляет — FString FolderToExplore = Item->Transfer.GetDestination();
312       Цикл — for (int Index = 0; Index < 3; ++Index)
314         Если (FolderToExplore.IsEmpty() || FPaths::DirectoryExists(FolderToExplore))
316           Выходит из ближайшего цикла или switch — break;
318         Записывает в FolderToExplore значение FPaths::GetPath(FolderToExplore)
320       Если (!FolderToExplore.IsEmpty() && FPaths::DirectoryExists(FolderToExplore))
322         Вызывает FPlatformProcess::ExploreFolder(*FolderToExplore)
325       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1105695"></a>

## SBuildActivity::CanClearBuildActivity

Source/Editor/StorageServerWidgets/Private/SBuildActivity.cpp, строка 330 · function

```
bool SBuildActivity::CanClearBuildActivity() const
```

AST · строки 330–341

```
332 Объявляет — using namespace UE::Zen::Build;
334 Объявляет — TArray<FBuildActivityPtr> SelectedItems = BuildActivityListView->GetSelectedItems();
335 Если (SelectedItems.Num() != 1)
337   Возвращает false
339 Объявляет — FBuildServiceInstance::EBuildTransferStatus Status = SelectedItems[0]->Transfer.GetStatus();
340 Возвращает (Status != FBuildServiceInstance::EBuildTransferStatus::Queued) && (Status != FBuildServiceInstance::EBuildTransferStatus::Active)
```

<a id="sym-1105696"></a>

## SBuildActivity::ClearBuildActivity

Source/Editor/StorageServerWidgets/Private/SBuildActivity.cpp, строка 343 · function

```
void SBuildActivity::ClearBuildActivity()
```

AST · строки 343–353

```
345 Объявляет — using namespace UE::Zen::Build;
347 Объявляет — TArray<FBuildActivityPtr> SelectedItems = BuildActivityListView->GetSelectedItems();
348 Если (SelectedItems.Num() != 1)
350   Завершает вызов без значения
352 Вызывает BuildActivities.Remove(SelectedItems[0])
```

<a id="sym-1105697"></a>

## SBuildActivity::CanViewLogForBuildActivity

Source/Editor/StorageServerWidgets/Private/SBuildActivity.cpp, строка 355 · function

```
bool SBuildActivity::CanViewLogForBuildActivity() const
```

AST · строки 355–366

```
357 Объявляет — using namespace UE::Zen::Build;
359 Объявляет — TArray<FBuildActivityPtr> SelectedItems = BuildActivityListView->GetSelectedItems();
360 Если (SelectedItems.Num() != 1)
362   Возвращает false
364 Объявляет — FString LogFilename = SelectedItems[0]->Transfer.GetLogFilename();
365 Возвращает !LogFilename.IsEmpty() && FPaths::FileExists(LogFilename)
```

<a id="sym-1105698"></a>

## SBuildActivity::ViewLogForBuildActivity

Source/Editor/StorageServerWidgets/Private/SBuildActivity.cpp, строка 368 · function

```
void SBuildActivity::ViewLogForBuildActivity() const
```

AST · строки 368–382

```
370 Объявляет — using namespace UE::Zen::Build;
372 Объявляет — TArray<FBuildActivityPtr> SelectedItems = BuildActivityListView->GetSelectedItems();
373 Если (SelectedItems.Num() != 1)
375   Завершает вызов без значения
377 Объявляет — FString LogFilename = SelectedItems[0]->Transfer.GetLogFilename();
378 Если (!LogFilename.IsEmpty() && FPaths::FileExists(LogFilename))
380   Вызывает FPlatformProcess::LaunchFileInDefaultExternalApplication(*LogFilename)
```

<a id="sym-1105699"></a>

## SBuildActivity::ClearAllCompleted

Source/Editor/StorageServerWidgets/Private/SBuildActivity.cpp, строка 384 · function

```
void SBuildActivity::ClearAllCompleted()
```

AST · строки 384–404

```
386 Объявляет — using namespace UE::Zen::Build;
388 Объявляет — TArray<FBuildActivityPtr> ActivitiesToRemove;
389 Перебор — for (FBuildActivityPtr BuildActivity : BuildActivities)
391   Объявляет — FBuildServiceInstance::EBuildTransferStatus Status = BuildActivity->Transfer.GetStatus();
392   Если ((Status == FBuildServiceInstance::EBuildTransferStatus::Failed) || (Status == FBuildServiceInstance::EBuildTransferStatus::Canceled) || (Status == FBuildServiceInstance::EBuildTransferStatus::Succeeded))
396     Вызывает ActivitiesToRemove.AddUnique(BuildActivity)
400 Перебор — for (FBuildActivityPtr BuildActivity : ActivitiesToRemove)
402   Вызывает BuildActivities.Remove(BuildActivity)
```

<a id="sym-1105700"></a>

## SBuildActivityTableRow::Construct

Source/Editor/StorageServerWidgets/Private/SBuildActivity.cpp, строка 407 · function

```
void SBuildActivityTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const FBuildActivityPtr InBuildActivity,TSharedPtr<UE::Zen::Build::FBuildServiceInstance> InBuildServiceInstance)
```

AST · строки 407–416

```
412 Записывает в BuildActivity значение InBuildActivity
413 Записывает в BuildServiceInstance значение InBuildServiceInstance
415 Вызывает SMultiColumnTableRow<FBuildActivityPtr>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-1105701"></a>

## SBuildActivityTableRow::GenerateWidgetForColumn

Source/Editor/StorageServerWidgets/Private/SBuildActivity.cpp, строка 419 · function

```
TSharedRef<SWidget> SBuildActivityTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 419–602

```
421 Объявляет — using namespace UE::Zen::Build;
422 Объявляет — using namespace UE::BuildActivity::Internal;
424 Если (ColumnName == FBuildActivityIds::ColStatus)
426   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(1.f,1.f) [ SNew(STextBlock) .TextStyle(&FAppStyle::GetWidgetStyle<FTextBlockStyle>(TEXT("SmallText"))) .Text_Lambda([this]() { FString Status; if (BuildServiceInstance) { switch(BuildActivity->Transfer.GetStatus()) { case FBuildServiceInstance::EBuildTransferStatus::Invalid: return LOCTEXT("BuildActivity_TransferStatusInvalid", "Invalid"); case FBuildServiceInstance::EBuildTransferStatus::Queued: return LOCTEXT("BuildActivity_TransferStatusQueued", "Queued"); case FBuildServiceInstance::EBuildTransferStatus::Active: return LOCTEXT("BuildActivity_TransferStatusActive", "Active"); case FBuildServiceInstance::EBuildTransferStatus::Failed: return LOCTEXT("BuildActivity_TransferStatusFailed", "Failed"); case FBuildServiceInstance::EBuildTransferStatus::Canceled: return LOCTEXT("BuildActivity_TransferStatusCanceled", "Canceled"); case FBuildServiceInstance::EBuildTransferStatus::Succeeded: return LOCTEXT("BuildActivity_TransferStatusSucceeded", "Succeeded"); } } return LOCTEXT("BuildActivity_TransferStatusUnknown", "Unknown"); }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f,1.f,1.f,1.f) [ SNew(SCircularThrobber) .Radius(6.f) .Visibility_Lambda([this]() { return BuildActivity->Transfer.GetStatus() == FBuildServiceInstance::EBuildTransferStatus::Active ? EVisibility::Visible : EVisibility::Collapsed; }) ]
472 Иначе
472   Если (ColumnName == FBuildActivityIds::ColName)
474     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(1.f,1.f) [ SNew(STextBlock) .TextStyle(&FAppStyle::GetWidgetStyle<FTextBlockStyle>(TEXT("SmallText"))) .Text(FText::FromString(BuildActivity->Name)) ]
483   Иначе
483     Если (ColumnName == FBuildActivityIds::ColPlatform)
485       Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(1.f,1.f) [ SNew(STextBlock) .TextStyle(&FAppStyle::GetWidgetStyle<FTextBlockStyle>(TEXT("SmallText"))) .Text(FText::FromString(BuildActivity->Platform)) ]
494     Иначе
494       Если (ColumnName == FBuildActivityIds::ColDuration)
496         Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(1.f, 1.f) [ SNew(STextBlock) .TextStyle(&FAppStyle::GetWidgetStyle<FTextBlockStyle>(TEXT("SmallText"))) .Text_Lambda([this]() { UE::FMonotonicTimeSpan Span(BuildActivity->Transfer.GetTransferDuration()); if (Span.IsZero()) { return FText::FromString(FString()); } else { return FText::AsTimespan(FTimespan::FromSeconds(Span.ToSeconds())); } }) ]
516       Иначе
516         Если (ColumnName == FBuildActivityIds::ColDescription)
518           Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(1.f,1.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([this]() { FString Label; FString Detail; float Percent; if (BuildActivity->Transfer.GetCurrentProgress(Label, Detail, Percent)) { return FText::FromString(Detail.IsEmpty() ? Label : Detail); } return FText::FromString(FString()); }) .TextStyle(&FAppStyle::GetWidgetStyle<FTextBlockStyle>(TEXT("SmallText"))) .Justification(ETextJustify::Type::Left) .WrapTextAt(0.f) .ToolTipText_Lambda([this]() { return FText::FromString(BuildActivity->Transfer.GetRecentOutput()); }) .Visibility_Lambda([this]() { return BuildActivity->Transfer.GetStatus() == FBuildServiceInstance::EBuildTransferStatus::Active ? EVisibility::Visible : EVisibility::Collapsed; }) ]
548         Иначе
548           Если (ColumnName == FBuildActivityIds::ColActions)
550             Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(1.f,1.f) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ToolTipText(LOCTEXT("BuildActivity_OpenDestinationButtonTooltip", "Open the destination directory or page for the activity")) .OnClicked_Lambda([this] { SBuildActivity::OpenDestinationForBuildActivity(BuildServiceInstance, BuildActivity); return FReply::Handled(); }) [ SNew(SImage) .Image_Lambda([this] { return BuildActivity->Transfer.GetType() == FBuildServiceInstance::FBuildTransfer::EType::Oplog ? FAppStyle::Get().GetBrush("Zen.BrowserView") : FAppStyle::Get().GetBrush("Zen.FolderView"); }) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(1.f,1.f) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ToolTipText(LOCTEXT("BuildActivity_CancelButtonTooltip", "Cancel the pending or in progress activity")) .IsEnabled_Lambda([this] { FBuildServiceInstance::EBuildTransferStatus Status = BuildActivity->Transfer.GetStatus(); if (Status == FBuildServiceInstance::EBuildTransferStatus::Active || Status == FBuildServiceInstance::EBuildTransferStatus::Queued) { return true; } return false; }) .OnClicked_Lambda([this] { BuildActivity->Transfer.RequestCancel(); return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Zen.Cancel")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
601 Возвращает SNullWidget::NullWidget
```

<a id="sym-1105702"></a>

## SBuildActivityTableRow::GenerateWidgetForColumn::__anon302ec5780202

Source/Editor/StorageServerWidgets/Private/SBuildActivity.cpp, строка 435 · function

```
SBuildActivityTableRow::GenerateWidgetForColumn::__anon302ec5780202()
```

Лямбда AST · строки 435–456

```
434 Захват лямбды — [this]
436 Объявляет — FString Status;
437 Если (BuildServiceInstance)
439   Выбор ветви — switch(BuildActivity->Transfer.GetStatus())
441     Ветка FBuildServiceInstance::EBuildTransferStatus::Invalid
442       Возвращает LOCTEXT("BuildActivity_TransferStatusInvalid", "Invalid")
443     Ветка FBuildServiceInstance::EBuildTransferStatus::Queued
444       Возвращает LOCTEXT("BuildActivity_TransferStatusQueued", "Queued")
445     Ветка FBuildServiceInstance::EBuildTransferStatus::Active
446       Возвращает LOCTEXT("BuildActivity_TransferStatusActive", "Active")
447     Ветка FBuildServiceInstance::EBuildTransferStatus::Failed
448       Возвращает LOCTEXT("BuildActivity_TransferStatusFailed", "Failed")
449     Ветка FBuildServiceInstance::EBuildTransferStatus::Canceled
450       Возвращает LOCTEXT("BuildActivity_TransferStatusCanceled", "Canceled")
451     Ветка FBuildServiceInstance::EBuildTransferStatus::Succeeded
452       Возвращает LOCTEXT("BuildActivity_TransferStatusSucceeded", "Succeeded")
455 Возвращает LOCTEXT("BuildActivity_TransferStatusUnknown", "Unknown")
```

<a id="sym-1105703"></a>

## SBuildActivityTableRow::GenerateWidgetForColumn::__anon302ec5780302

Source/Editor/StorageServerWidgets/Private/SBuildActivity.cpp, строка 466 · function

```
SBuildActivityTableRow::GenerateWidgetForColumn::__anon302ec5780302()
```

Лямбда AST · строки 466–469

```
465 Захват лямбды — [this]
467 Возвращает BuildActivity->Transfer.GetStatus() == FBuildServiceInstance::EBuildTransferStatus::Active ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1105704"></a>

## SBuildActivityTableRow::GenerateWidgetForColumn::__anon302ec5780402

Source/Editor/StorageServerWidgets/Private/SBuildActivity.cpp, строка 503 · function

```
SBuildActivityTableRow::GenerateWidgetForColumn::__anon302ec5780402()
```

Лямбда AST · строки 503–513

```
502 Захват лямбды — [this]
504 Объявляет — UE::FMonotonicTimeSpan Span(BuildActivity->Transfer.GetTransferDuration());
505 Если (Span.IsZero())
507   Возвращает FText::FromString(FString())
509 Иначе
511   Возвращает FText::AsTimespan(FTimespan::FromSeconds(Span.ToSeconds()))
```

<a id="sym-1105705"></a>

## SBuildActivityTableRow::GenerateWidgetForColumn::__anon302ec5780502

Source/Editor/StorageServerWidgets/Private/SBuildActivity.cpp, строка 525 · function

```
SBuildActivityTableRow::GenerateWidgetForColumn::__anon302ec5780502()
```

Лямбда AST · строки 525–534

```
524 Захват лямбды — [this]
526 Объявляет — FString Label;
527 Объявляет — FString Detail;
528 Объявляет — float Percent;
529 Если (BuildActivity->Transfer.GetCurrentProgress(Label, Detail, Percent))
531   Возвращает FText::FromString(Detail.IsEmpty() ? Label : Detail)
533 Возвращает FText::FromString(FString())
```

<a id="sym-1105706"></a>

## SBuildActivityTableRow::GenerateWidgetForColumn::__anon302ec5780602

Source/Editor/StorageServerWidgets/Private/SBuildActivity.cpp, строка 539 · function

```
SBuildActivityTableRow::GenerateWidgetForColumn::__anon302ec5780602()
```

Лямбда AST · строки 539–541

```
538 Захват лямбды — [this]
540 Возвращает FText::FromString(BuildActivity->Transfer.GetRecentOutput())
```

<a id="sym-1105707"></a>

## SBuildActivityTableRow::GenerateWidgetForColumn::__anon302ec5780702

Source/Editor/StorageServerWidgets/Private/SBuildActivity.cpp, строка 543 · function

```
SBuildActivityTableRow::GenerateWidgetForColumn::__anon302ec5780702()
```

Лямбда AST · строки 543–545

```
542 Захват лямбды — [this]
544 Возвращает BuildActivity->Transfer.GetStatus() == FBuildServiceInstance::EBuildTransferStatus::Active ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1105708"></a>

## SBuildActivityTableRow::GenerateWidgetForColumn::__anon302ec5780802

Source/Editor/StorageServerWidgets/Private/SBuildActivity.cpp, строка 559 · function

```
SBuildActivityTableRow::GenerateWidgetForColumn::__anon302ec5780802
```

Лямбда AST · строки 559–562

```
558 Захват лямбды — [this]
560 Вызывает SBuildActivity::OpenDestinationForBuildActivity(BuildServiceInstance, BuildActivity)
561 Возвращает FReply::Handled()
```

<a id="sym-1105709"></a>

## SBuildActivityTableRow::GenerateWidgetForColumn::__anon302ec5780902

Source/Editor/StorageServerWidgets/Private/SBuildActivity.cpp, строка 566 · function

```
SBuildActivityTableRow::GenerateWidgetForColumn::__anon302ec5780902
```

Лямбда AST · строки 566–568

```
565 Захват лямбды — [this]
567 Возвращает BuildActivity->Transfer.GetType() == FBuildServiceInstance::FBuildTransfer::EType::Oplog ? FAppStyle::Get().GetBrush("Zen.BrowserView") : FAppStyle::Get().GetBrush("Zen.FolderView")
```

<a id="sym-1105710"></a>

## SBuildActivityTableRow::GenerateWidgetForColumn::__anon302ec5780a02

Source/Editor/StorageServerWidgets/Private/SBuildActivity.cpp, строка 580 · function

```
SBuildActivityTableRow::GenerateWidgetForColumn::__anon302ec5780a02
```

Лямбда AST · строки 580–587

```
579 Захват лямбды — [this]
581 Объявляет — FBuildServiceInstance::EBuildTransferStatus Status = BuildActivity->Transfer.GetStatus();
582 Если (Status == FBuildServiceInstance::EBuildTransferStatus::Active || Status == FBuildServiceInstance::EBuildTransferStatus::Queued)
584   Возвращает true
586 Возвращает false
```

<a id="sym-1105711"></a>

## SBuildActivityTableRow::GenerateWidgetForColumn::__anon302ec5780b02

Source/Editor/StorageServerWidgets/Private/SBuildActivity.cpp, строка 589 · function

```
SBuildActivityTableRow::GenerateWidgetForColumn::__anon302ec5780b02
```

Лямбда AST · строки 589–592

```
588 Захват лямбды — [this]
590 Вызывает BuildActivity->Transfer.RequestCancel()
591 Возвращает FReply::Handled()
```

<a id="sym-1105712"></a>

## SBuildActivityTableRow::GetBorder

Source/Editor/StorageServerWidgets/Private/SBuildActivity.cpp, строка 605 · function

```
const FSlateBrush * SBuildActivityTableRow::GetBorder() const
```

AST · строки 605–608

```
607 Возвращает STableRow<FBuildActivityPtr>::GetBorder()
```

<a id="sym-1105713"></a>

## SBuildActivityTableRow::OnBrowseClicked

Source/Editor/StorageServerWidgets/Private/SBuildActivity.cpp, строка 611 · function

```
FReply SBuildActivityTableRow::OnBrowseClicked()
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 611–614

```
613 Возвращает FReply::Unhandled()
```

<a id="sym-1105714"></a>

## FPartTab::GetCheckState

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 32 · function

```
ECheckBoxState FPartTab::GetCheckState() const
```

AST · строки 32–43

```
34 Если (MarkedFileCount == 0)
36   Возвращает ECheckBoxState::Unchecked
38 Если (MarkedFileCount == TotalFileCount)
40   Возвращает ECheckBoxState::Checked
42 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1105715"></a>

## FPartTab::IsFullyMarked

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 45 · function

```
bool FPartTab::IsFullyMarked() const
```

AST · строки 45–48

```
47 Возвращает TotalFileCount > 0 && MarkedFileCount == TotalFileCount
```

<a id="sym-1105716"></a>

## SContentsEntryRow::Construct

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 54 · function

```
void SContentsEntryRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,TSharedPtr<FContentsEntry> InEntry)
```

AST · строки 54–59

```
56 Записывает в Entry значение InEntry
57 Записывает в OnMarkChanged значение InArgs._OnMarkChanged
58 Вызывает SMultiColumnTableRow<TSharedPtr<FContentsEntry>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-1105717"></a>

## SContentsEntryRow::GenerateWidgetForColumn

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 61 · function

```
TSharedRef<SWidget> SContentsEntryRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 61–113

```
63 Объявляет — using namespace UE::BuildArtifactContents::Internal;
65 Если (ColumnName == ColMark)
67   Возвращает SNew(SCheckBox) .IsChecked_Lambda([this]() { return Entry->bIsMarked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { Entry->bIsMarked = (NewState == ECheckBoxState::Checked); OnMarkChanged.ExecuteIfBound(); })
78 Иначе
78   Если (ColumnName == ColName)
80     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(STextBlock) .Text(FText::FromString(Entry->Name)) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 9)) .Margin(FMargin(4.0f, 2.0f)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(SCircularThrobber) .Radius(7.f) .NumPieces(6) .Period(0.75f) .Visibility_Lambda([this]() { return Entry->bIsDownloading ? EVisibility::Visible : EVisibility::Collapsed; }) ]
104   Иначе
104     Если (ColumnName == ColSize)
106       Возвращает SNew(STextBlock) .Text(FText::FromString(SBuildArtifactContentsViewer::FormatSize(Entry->RawSize))) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 9)) .Justification(ETextJustify::Right) .Margin(FMargin(4.0f, 2.0f))
112 Возвращает SNullWidget::NullWidget
```

<a id="sym-1105718"></a>

## SContentsEntryRow::GenerateWidgetForColumn::__anon4e79d4390102

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 69 · function

```
SContentsEntryRow::GenerateWidgetForColumn::__anon4e79d4390102()
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [this]
70 Возвращает Entry->bIsMarked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1105719"></a>

## SContentsEntryRow::GenerateWidgetForColumn::__anon4e79d4390202

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 73 · function

```
SContentsEntryRow::GenerateWidgetForColumn::__anon4e79d4390202(ECheckBoxState NewState)
```

Лямбда AST · строки 73–76

```
72 Захват лямбды — [this]
74 Записывает в Entry->bIsMarked значение (NewState == ECheckBoxState::Checked)
75 Вызывает OnMarkChanged.ExecuteIfBound()
```

<a id="sym-1105720"></a>

## SContentsEntryRow::GenerateWidgetForColumn::__anon4e79d4390302

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 99 · function

```
SContentsEntryRow::GenerateWidgetForColumn::__anon4e79d4390302()
```

Лямбда AST · строки 99–101

```
98 Захват лямбды — [this]
100 Возвращает Entry->bIsDownloading ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1105721"></a>

## SBuildArtifactContentsViewer::~SBuildArtifactContentsViewer

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 119 · function

```
SBuildArtifactContentsViewer::~SBuildArtifactContentsViewer()
```

AST · строки 119–125

```
121 Перебор — for (FPendingFileOpen& Pending : PendingFileOpens)
123   Вызывает Pending.Transfer.RequestCancel()
```

<a id="sym-1105722"></a>

## SBuildArtifactContentsViewer::Construct

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 127 · function

```
void SBuildArtifactContentsViewer::Construct(const FArguments & InArgs)
```

AST · строки 127–276

```
129 Объявляет — using namespace UE::BuildArtifactContents::Internal;
131 Записывает в OnStartFileDownload значение InArgs._OnStartFileDownload
135 Объявляет — const FDockTabStyle& DockTabStyle = FCoreStyle::Get().GetWidgetStyle<FDockTabStyle>("Docking.Tab");
137 Записывает в InactiveTabButtonStyle значение FButtonStyle() .SetNormal(DockTabStyle.NormalBrush) .SetHovered(DockTabStyle.HoveredBrush) .SetPressed(DockTabStyle.ForegroundBrush) .SetNormalForeground(DockTabStyle.NormalForegroundColor) .SetHoveredForeground(DockTabStyle.HoveredForegroundColor) .SetPressedForeground(DockTabStyle.ActiveForegroundColor) .SetNormalPadding(DockTabStyle.TabPadding) .SetPressedPadding(DockTabStyle.TabPadding)
147 Записывает в ActiveTabButtonStyle значение FButtonStyle() .SetNormal(DockTabStyle.ForegroundBrush) .SetHovered(DockTabStyle.ForegroundBrush) .SetPressed(DockTabStyle.ForegroundBrush) .SetNormalForeground(DockTabStyle.ActiveForegroundColor) .SetHoveredForeground(DockTabStyle.ActiveForegroundColor) .SetPressedForeground(DockTabStyle.ActiveForegroundColor) .SetNormalPadding(DockTabStyle.TabPadding) .SetPressedPadding(DockTabStyle.TabPadding)
158 Операция — ChildSlot [ SNew(SVerticalBox) // Header + SVerticalBox::Slot() .AutoHeight() .Padding(8.0f) [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("ContentsHeader", "Contents for: {0}"), FText::FromString(InArgs._ArtifactName))) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 12)) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) ] // Search box + Mark All / Clear All buttons + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SSearchBox) .HintText(LOCTEXT("SearchHint", "Filter files (wildcards: * ? ; separated)")) .OnTextChanged(this, &SBuildArtifactContentsViewer::OnSearchTextChanged) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("MarkAll", "Mark All")) .IsEnabled_Lambda([this]() { return MarkedFileCount < TotalFileCount; }) .OnClicked_Lambda([this]() { MarkAllFiles(); return FReply::Handled(); }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("ClearAll", "Clear All")) .IsEnabled_Lambda([this]() { return MarkedFileCount > 0; }) .OnClicked_Lambda([this]() { ClearAllMarkedFiles(); return FReply::Handled(); }) ] ] // Tab bar + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 0.0f) [ SAssignNew(TabBarScrollBox, SScrollBox) .Orientation(EOrientation::Orient_Horizontal) ] // Contents area with widget switcher + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(4.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(0.0f) [ SAssignNew(ContentSwitcher, SWidgetSwitcher) ] ] // Status bar + SVerticalBox::Slot() .AutoHeight() .Padding(8.0f, 4.0f) [ SAssignNew(StatusText, STextBlock) .Text(LOCTEXT("Loading", "Loading...")) .Font(FCoreStyle::GetDefaultFontStyle("Italic", 9)) .ColorAndOpacity(FStyleColors::Foreground.GetSpecifiedColor() * 0.6f) ] // Marked files status + SVerticalBox::Slot() .AutoHeight() .Padding(8.0f, 0.0f, 8.0f, 4.0f) [ SAssignNew(MarkedStatusText, STextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Italic", 9)) .ColorAndOpacity(FStyleColors::AccentYellow) .Visibility_Lambda([this]() { return MarkedFileCount > 0 ? EVisibility::Visible : EVisibility::Collapsed; }) ] ]
275 Вызывает RegisterActiveTimer(0.1f, FWidgetActiveTimerDelegate::CreateSP(this, &SBuildArtifactContentsViewer::PollPendingContents))
```

<a id="sym-1105723"></a>

## SBuildArtifactContentsViewer::Construct::__anon4e79d4390402

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 199 · function

```
SBuildArtifactContentsViewer::Construct::__anon4e79d4390402()
```

Лямбда AST · строки 199–201

```
198 Захват лямбды — [this]
200 Возвращает MarkedFileCount < TotalFileCount
```

<a id="sym-1105724"></a>

## SBuildArtifactContentsViewer::Construct::__anon4e79d4390502

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 203 · function

```
SBuildArtifactContentsViewer::Construct::__anon4e79d4390502()
```

Лямбда AST · строки 203–206

```
202 Захват лямбды — [this]
204 Вызывает MarkAllFiles()
205 Возвращает FReply::Handled()
```

<a id="sym-1105725"></a>

## SBuildArtifactContentsViewer::Construct::__anon4e79d4390602

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 216 · function

```
SBuildArtifactContentsViewer::Construct::__anon4e79d4390602()
```

Лямбда AST · строки 216–218

```
215 Захват лямбды — [this]
217 Возвращает MarkedFileCount > 0
```

<a id="sym-1105726"></a>

## SBuildArtifactContentsViewer::Construct::__anon4e79d4390702

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 220 · function

```
SBuildArtifactContentsViewer::Construct::__anon4e79d4390702()
```

Лямбда AST · строки 220–223

```
219 Захват лямбды — [this]
221 Вызывает ClearAllMarkedFiles()
222 Возвращает FReply::Handled()
```

<a id="sym-1105727"></a>

## SBuildArtifactContentsViewer::Construct::__anon4e79d4390802

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 269 · function

```
SBuildArtifactContentsViewer::Construct::__anon4e79d4390802()
```

Лямбда AST · строки 269–271

```
268 Захват лямбды — [this]
270 Возвращает MarkedFileCount > 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1105728"></a>

## SBuildArtifactContentsViewer::QueueContents

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 278 · function

```
void SBuildArtifactContentsViewer::QueueContents(TMap<FString,UE::Zen::Build::FBuildServiceInstance::FBuildPart> && BuildContents)
```

AST · строки 278–282

```
280 Объявляет — FScopeLock Lock(&PendingContentsMutex);
281 Вызывает PendingContents.Emplace(MoveTemp(BuildContents))
```

<a id="sym-1105729"></a>

## SBuildArtifactContentsViewer::PollPendingContents

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 284 · function

```
EActiveTimerReturnType SBuildArtifactContentsViewer::PollPendingContents(double InCurrentTime,float InDeltaTime)
```

AST · строки 284–303

```
286 Объявляет — TOptional<TMap<FString, UE::Zen::Build::FBuildServiceInstance::FBuildPart>> Contents;
288 Объявляет — FScopeLock Lock(&PendingContentsMutex);
289 Если (PendingContents.IsSet())
291   Вызывает Contents.Emplace(MoveTemp(PendingContents.GetValue()))
292   Вызывает PendingContents.Reset()
296 Если (Contents.IsSet())
298   Вызывает SetContents(Contents.GetValue())
299   Возвращает EActiveTimerReturnType::Stop
302 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1105730"></a>

## SBuildArtifactContentsViewer::SetContents

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 305 · function

```
void SBuildArtifactContentsViewer::SetContents(TMap<FString,UE::Zen::Build::FBuildServiceInstance::FBuildPart> & BuildContents)
```

AST · строки 305–406

```
307 Объявляет — using namespace UE::BuildArtifactContents::Internal;
309 Вызывает PartTabs.Empty()
310 Записывает в TotalFileCount значение 0
311 Записывает в TotalFileSize значение 0
314 Объявляет — TArray<FString> PartNames;
315 Вызывает BuildContents.GetKeys(PartNames)
316 Вызывает PartNames.Sort()
320 Вызывает PartTabs.Reserve(PartNames.Num())
322 Перебор — for (const FString& PartName : PartNames)
324   Объявляет — UE::Zen::Build::FBuildServiceInstance::FBuildPart& Part = BuildContents[PartName];
325   Объявляет — FPartTab& Tab = PartTabs.AddDefaulted_GetRef();
326   Записывает в Tab.PartName значение PartName
327   Записывает в Tab.PartId значение Part.Id
330   Вызывает Part.Files.Sort([](const UE::Zen::Build::FBuildServiceInstance::FBuildFile& A, const UE::Zen::Build::FBuildServiceInstance::FBuildFile& B) { return A.Name < B.Name; })
335   Перебор — for (const UE::Zen::Build::FBuildServiceInstance::FBuildFile& File : Part.Files)
337     Объявляет — TSharedPtr<FContentsEntry> FileEntry = MakeShared<FContentsEntry>();
338     Записывает в FileEntry->Name значение File.Name
339     Записывает в FileEntry->PartName значение Tab.PartName
340     Записывает в FileEntry->PartId значение Part.Id
341     Записывает в FileEntry->RawSize значение File.RawSize
342     Вызывает Tab.AllFiles.Add(FileEntry)
344     Обновляет Tab.TotalFileSize операцией += с File.RawSize
345     Операция — Tab.TotalFileCount++
348   Обновляет TotalFileSize операцией += с Tab.TotalFileSize
349   Обновляет TotalFileCount операцией += с Tab.TotalFileCount
353 Если (ContentSwitcher.IsValid())
355   Цикл — for (int32 TabIndex = 0; TabIndex < PartTabs.Num(); ++TabIndex)
357     Объявляет — FPartTab& Tab = PartTabs[TabIndex];
358     Записывает в Tab.FilteredFiles значение Tab.AllFiles
360     Операция — ContentSwitcher->AddSlot() [ SAssignNew(Tab.ListView, SListView<TSharedPtr<FContentsEntry>>) .ListItemsSource(&Tab.FilteredFiles) .OnGenerateRow(this, &SBuildArtifactContentsViewer::OnGenerateRow) .OnContextMenuOpening(this, &SBuildArtifactContentsViewer::OnContextMenuOpening) .SelectionMode(ESelectionMode::Multi) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(ColMark) .DefaultLabel(FText::GetEmpty()) .FixedWidth(24.0f) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center) + SHeaderRow::Column(ColName) .DefaultLabel(LOCTEXT("NameColumn", "Name")) .FillWidth(0.85f) .SortMode(this, &SBuildArtifactContentsViewer::GetColumnSortMode, ColName) .OnSort(this, &SBuildArtifactContentsViewer::OnColumnSortModeChanged) + SHeaderRow::Column(ColSize) .DefaultLabel(LOCTEXT("SizeColumn", "Size")) .FillWidth(0.15f) .HAlignCell(HAlign_Right) .SortMode(this, &SBuildArtifactContentsViewer::GetColumnSortMode, ColSize) .OnSort(this, &SBuildArtifactContentsViewer::OnColumnSortModeChanged) ) ]
394 Вызывает RebuildTabBar()
397 Записывает в ActiveTabIndex значение 0
398 Если (ContentSwitcher.IsValid() && PartTabs.Num() > 0)
400   Вызывает ContentSwitcher->SetActiveWidgetIndex(0)
403 Записывает в bIsLoading значение false
405 Вызывает SortAndRefreshList()
```

<a id="sym-1105731"></a>

## SBuildArtifactContentsViewer::SetContents::__anon4e79d4390902

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 331 · function

```
SBuildArtifactContentsViewer::SetContents::__anon4e79d4390902(const UE::Zen::Build::FBuildServiceInstance::FBuildFile& A, const UE::Zen::Build::FBuildServiceInstance::FBuildFile& B)
```

Лямбда AST · строки 331–333

```
330 Захват лямбды — []
332 Возвращает A.Name < B.Name
```

<a id="sym-1105732"></a>

## SBuildArtifactContentsViewer::RebuildTabBar

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 408 · function

```
void SBuildArtifactContentsViewer::RebuildTabBar()
```

AST · строки 408–495

```
410 Если (!TabBarScrollBox.IsValid())
412   Завершает вызов без значения
415 Вызывает TabBarScrollBox->ClearChildren()
417 Цикл — for (int32 TabIndex = 0; TabIndex < PartTabs.Num(); ++TabIndex)
419   Объявляет — FPartTab& Tab = PartTabs[TabIndex];
420   Объявляет — const bool bIsActive = (TabIndex == ActiveTabIndex);
422   Операция — TabBarScrollBox->AddSlot() .Padding(0.0f, 0.0f, 2.0f, 0.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SButton) .ButtonStyle(bIsActive ? &ActiveTabButtonStyle : &InactiveTabButtonStyle) .OnClicked_Lambda([this, TabIndex]() { SetActiveTab(TabIndex); return FReply::Handled(); }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SCheckBox) .IsChecked_Lambda([this, TabIndex]() { if (PartTabs.IsValidIndex(TabIndex)) { return PartTabs[TabIndex].GetCheckState(); } return ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this, TabIndex](ECheckBoxState NewState) { if (!PartTabs.IsValidIndex(TabIndex)) { return; } FPartTab& ClickedTab = PartTabs[TabIndex]; // Indeterminate or unchecked -> check all; checked -> uncheck all const bool bMark = (NewState != ECheckBoxState::Unchecked) || (ClickedTab.GetCheckState() == ECheckBoxState::Undetermined); for (const TSharedPtr<FContentsEntry>& Entry : ClickedTab.AllFiles) { Entry->bIsMarked = bMark; } RecalculateMarkedCounts(); }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(Tab.PartName)) .Font(bIsActive ? FCoreStyle::GetDefaultFontStyle("Bold", 9) : FCoreStyle::GetDefaultFontStyle("Regular", 9)) ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .HeightOverride(2.f) .Visibility(bIsActive ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed) [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(FStyleColors::Primary) .Padding(0) ] ] ]
```

<a id="sym-1105733"></a>

## SBuildArtifactContentsViewer::RebuildTabBar::__anon4e79d4390a02

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 432 · function

```
SBuildArtifactContentsViewer::RebuildTabBar::__anon4e79d4390a02()
```

Лямбда AST · строки 432–435

```
431 Захват лямбды — [this, TabIndex]
433 Вызывает SetActiveTab(TabIndex)
434 Возвращает FReply::Handled()
```

<a id="sym-1105734"></a>

## SBuildArtifactContentsViewer::RebuildTabBar::__anon4e79d4390b02

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 445 · function

```
SBuildArtifactContentsViewer::RebuildTabBar::__anon4e79d4390b02()
```

Лямбда AST · строки 445–451

```
444 Захват лямбды — [this, TabIndex]
446 Если (PartTabs.IsValidIndex(TabIndex))
448   Возвращает PartTabs[TabIndex].GetCheckState()
450 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1105735"></a>

## SBuildArtifactContentsViewer::RebuildTabBar::__anon4e79d4390c02

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 453 · function

```
SBuildArtifactContentsViewer::RebuildTabBar::__anon4e79d4390c02(ECheckBoxState NewState)
```

Лямбда AST · строки 453–466

```
452 Захват лямбды — [this, TabIndex]
454 Если (!PartTabs.IsValidIndex(TabIndex))
456   Завершает вызов без значения
458 Объявляет — FPartTab& ClickedTab = PartTabs[TabIndex];
460 Объявляет — const bool bMark = (NewState != ECheckBoxState::Unchecked) || (ClickedTab.GetCheckState() == ECheckBoxState::Undetermined);
461 Перебор — for (const TSharedPtr<FContentsEntry>& Entry : ClickedTab.AllFiles)
463   Записывает в Entry->bIsMarked значение bMark
465 Вызывает RecalculateMarkedCounts()
```

<a id="sym-1105736"></a>

## SBuildArtifactContentsViewer::SetActiveTab

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 497 · function

```
void SBuildArtifactContentsViewer::SetActiveTab(int32 Index)
```

AST · строки 497–515

```
499 Если (!PartTabs.IsValidIndex(Index))
501   Завершает вызов без значения
504 Записывает в ActiveTabIndex значение Index
505 Если (ContentSwitcher.IsValid())
507   Вызывает ContentSwitcher->SetActiveWidgetIndex(Index)
511 Вызывает RebuildTabBar()
514 Вызывает RefreshFilteredList()
```

<a id="sym-1105737"></a>

## SBuildArtifactContentsViewer::OnGenerateRow

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 517 · function

```
TSharedRef<ITableRow> SBuildArtifactContentsViewer::OnGenerateRow(TSharedPtr<FContentsEntry> Entry,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 517–521

```
519 Возвращает SNew(SContentsEntryRow, OwnerTable, Entry) .OnMarkChanged(FSimpleDelegate::CreateSP(this, &SBuildArtifactContentsViewer::RecalculateMarkedCounts))
```

<a id="sym-1105738"></a>

## SBuildArtifactContentsViewer::FormatSize

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 523 · function

```
FString SBuildArtifactContentsViewer::FormatSize(uint64 SizeInBytes)
```

AST · строки 523–561

```
525 Объявляет — const FCulturePtr LocaleCulture = FInternationalization::Get().GetCulture(FPlatformMisc::GetDefaultLocale());
527 Если (SizeInBytes < 1024)
529   Возвращает FString::Printf(TEXT("%llu B"), SizeInBytes)
532 Объявляет — const TCHAR* Suffix;
533 Объявляет — double Value;
534 Объявляет — int32 FractionalDigits;
536 Если (SizeInBytes < 1024 * 1024)
538   Записывает в Value значение (double)SizeInBytes / 1024.0
539   Записывает в Suffix значение TEXT("KB")
540   Записывает в FractionalDigits значение 1
542 Иначе
542   Если (SizeInBytes < 1024ull * 1024 * 1024)
544     Записывает в Value значение (double)SizeInBytes / (1024.0 * 1024.0)
545     Записывает в Suffix значение TEXT("MB")
546     Записывает в FractionalDigits значение 1
548   Иначе
550     Записывает в Value значение (double)SizeInBytes / (1024.0 * 1024.0 * 1024.0)
551     Записывает в Suffix значение TEXT("GB")
552     Записывает в FractionalDigits значение 2
555 Объявляет — const FNumberFormattingOptions Options = FNumberFormattingOptions() .SetUseGrouping(false) .SetMinimumFractionalDigits(FractionalDigits) .SetMaximumFractionalDigits(FractionalDigits);
560 Возвращает FText::AsNumber(Value, &Options, LocaleCulture).ToString() + TEXT(" ") + Suffix
```

<a id="sym-1105739"></a>

## SBuildArtifactContentsViewer::SortAndRefreshList

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 563 · function

```
void SBuildArtifactContentsViewer::SortAndRefreshList()
```

AST · строки 563–589

```
565 Объявляет — using namespace UE::BuildArtifactContents::Internal;
567 Если (SortMode != EColumnSortMode::None && !SortByColumn.IsNone())
569   Объявляет — const bool bAscending = (SortMode == EColumnSortMode::Ascending);
571   Перебор — for (FPartTab& Tab : PartTabs)
573     Вызывает Tab.AllFiles.Sort([&](const TSharedPtr<FContentsEntry>& A, const TSharedPtr<FContentsEntry>& B) { if (SortByColumn == ColName) { return bAscending ? (A->Name < B->Name) : (A->Name > B->Name); } else if (SortByColumn == ColSize) { return bAscending ? (A->RawSize < B->RawSize) : (A->RawSize > B->RawSize); } return false; })
588 Вызывает RefreshFilteredList()
```

<a id="sym-1105740"></a>

## SBuildArtifactContentsViewer::SortAndRefreshList::__anon4e79d4390d02

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 574 · function

```
SBuildArtifactContentsViewer::SortAndRefreshList::__anon4e79d4390d02(const TSharedPtr<FContentsEntry>& A, const TSharedPtr<FContentsEntry>& B)
```

Лямбда AST · строки 574–584

```
573 Захват лямбды — [&]
575 Если (SortByColumn == ColName)
577   Возвращает bAscending ? (A->Name < B->Name) : (A->Name > B->Name)
579 Иначе
579   Если (SortByColumn == ColSize)
581     Возвращает bAscending ? (A->RawSize < B->RawSize) : (A->RawSize > B->RawSize)
583 Возвращает false
```

<a id="sym-1105741"></a>

## SBuildArtifactContentsViewer::RefreshFilteredList

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 591 · function

```
void SBuildArtifactContentsViewer::RefreshFilteredList()
```

AST · строки 591–661

```
593 Объявляет — TArray<FString> IncludeWildcards;
594 Если (!SearchText.IsEmpty())
596   Вызывает ParseIncludeWildcards(SearchText.ToString(), IncludeWildcards)
599 Объявляет — int32 FilteredFileCount = 0;
600 Объявляет — uint64 FilteredFileSize = 0;
602 Перебор — for (FPartTab& Tab : PartTabs)
604   Вызывает Tab.FilteredFiles.Empty()
606   Если (SearchText.IsEmpty())
608     Записывает в Tab.FilteredFiles значение Tab.AllFiles
609     Обновляет FilteredFileCount операцией += с Tab.TotalFileCount
610     Обновляет FilteredFileSize операцией += с Tab.TotalFileSize
612   Иначе
614     Перебор — for (const TSharedPtr<FContentsEntry>& Entry : Tab.AllFiles)
616       Если (MatchesIncludeWildcards(IncludeWildcards, Entry->Name))
618         Вызывает Tab.FilteredFiles.Add(Entry)
619         Операция — FilteredFileCount++
620         Обновляет FilteredFileSize операцией += с Entry->RawSize
625   Если (Tab.ListView.IsValid())
627     Вызывает Tab.ListView->RequestListRefresh()
631 Если (StatusText.IsValid() && !bIsLoading)
633   Если (!SearchText.IsEmpty() && FilteredFileCount != TotalFileCount)
635     Вызывает StatusText->SetText(FText::Format( LOCTEXT("StatusFormatFiltered", "Showing {0} of {1} {1}|plural(one=file,other=files) ({2} of {3})"), FText::AsNumber(FilteredFileCount), FText::AsNumber(TotalFileCount), FText::FromString(FormatSize(FilteredFileSize)), FText::FromString(FormatSize(TotalFileSize)) ))
643   Иначе
645     Вызывает StatusText->SetText(FText::Format( LOCTEXT("StatusFormat", "{0} {0}|plural(one=file,other=files), {1} total"), FText::AsNumber(TotalFileCount), FText::FromString(FormatSize(TotalFileSize)) ))
653 Если (MarkedStatusText.IsValid() && MarkedFileCount > 0)
655   Вызывает MarkedStatusText->SetText(FText::Format( LOCTEXT("MarkedStatusFormat", "{0} {0}|plural(one=file,other=files) marked for download ({1})"), FText::AsNumber(MarkedFileCount), FText::FromString(FormatSize(MarkedFileSize)) ))
```

<a id="sym-1105742"></a>

## SBuildArtifactContentsViewer::OnSearchTextChanged

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 663 · function

```
void SBuildArtifactContentsViewer::OnSearchTextChanged(const FText & InText)
```

AST · строки 663–667

```
665 Записывает в SearchText значение InText
666 Вызывает RefreshFilteredList()
```

<a id="sym-1105743"></a>

## SBuildArtifactContentsViewer::GetColumnSortMode

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 669 · function

```
EColumnSortMode::Type SBuildArtifactContentsViewer::GetColumnSortMode(const FName ColumnId) const
```

AST · строки 669–676

```
671 Если (SortByColumn == ColumnId)
673   Возвращает SortMode
675 Возвращает EColumnSortMode::None
```

<a id="sym-1105744"></a>

## SBuildArtifactContentsViewer::OnColumnSortModeChanged

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 678 · function

```
void SBuildArtifactContentsViewer::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 678–683

```
680 Записывает в SortByColumn значение ColumnId
681 Записывает в SortMode значение InSortMode
682 Вызывает SortAndRefreshList()
```

<a id="sym-1105745"></a>

## SBuildArtifactContentsViewer::MatchWildcard

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 685 · function

```
bool SBuildArtifactContentsViewer::MatchWildcard(FStringView Wildcard,FStringView String)
```

AST · строки 685–732

```
687 Объявляет — const TCHAR* WildcardIt = Wildcard.GetData();
688 Объявляет — const TCHAR* WildcardEnd = WildcardIt + Wildcard.Len();
689 Объявляет — const TCHAR* StringIt = String.GetData();
690 Объявляет — const TCHAR* StringEnd = StringIt + String.Len();
692 Цикл — for (; WildcardIt != WildcardEnd; WildcardIt++)
694   Объявляет — TCHAR WC = TChar<TCHAR>::ToLower(*WildcardIt);
695   Выбор ветви — switch (WC)
697     Ветка TEXT('?')
698       Если (StringIt == StringEnd)
700         Возвращает false
702       Операция — StringIt++
703       Выходит из ближайшего цикла или switch — break;
704     Ветка TEXT('*')
705       Если ((WildcardIt + 1) == WildcardEnd)
707         Возвращает true
709       Цикл — for (const TCHAR* It = StringIt; It <= StringEnd; It++)
711         Если (MatchWildcard(FStringView(WildcardIt + 1, UE_PTRDIFF_TO_INT32(WildcardEnd - (WildcardIt + 1))), FStringView(It, UE_PTRDIFF_TO_INT32(StringEnd - It))))
714           Возвращает true
717       Возвращает false
718     Ветка default
719       Если (StringIt == StringEnd)
721         Возвращает false
723       Если (TChar<TCHAR>::ToLower(*StringIt) != WC)
725         Возвращает false
727       Операция — ++StringIt
728       Выходит из ближайшего цикла или switch — break;
731 Возвращает StringIt == StringEnd
```

<a id="sym-1105746"></a>

## SBuildArtifactContentsViewer::ParseIncludeWildcards

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 734 · function

```
void SBuildArtifactContentsViewer::ParseIncludeWildcards(const FString & FilterText,TArray<FString> & OutWildcards)
```

AST · строки 734–763

```
736 Объявляет — TArray<FString> Tokens;
737 Вызывает FilterText.ParseIntoArray(Tokens, TEXT(";"), true)
739 Перебор — for (FString& Token : Tokens)
741   Вызывает Token.TrimStartInline()
742   Вызывает Token.TrimEndInline()
743   Если (Token.IsEmpty())
745     Переходит к следующей итерации — continue;
749   Вызывает Token.ToLowerInline()
750   Вызывает Token.ReplaceCharInline(TEXT('\\'), TEXT('/'))
753   Если (Token.StartsWith(TEXT("./")))
755     Вызывает Token.RightChopInline(2)
758   Если (!Token.IsEmpty())
760     Вызывает OutWildcards.Add(MoveTemp(Token))
```

<a id="sym-1105747"></a>

## SBuildArtifactContentsViewer::MatchesIncludeWildcards

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 765 · function

```
bool SBuildArtifactContentsViewer::MatchesIncludeWildcards(const TArray<FString> & IncludeWildcards,FStringView FileName)
```

AST · строки 765–780

```
767 Если (IncludeWildcards.IsEmpty())
769   Возвращает true
772 Перебор — for (const FString& Wildcard : IncludeWildcards)
774   Если (MatchWildcard(Wildcard, FileName))
776     Возвращает true
779 Возвращает false
```

<a id="sym-1105748"></a>

## SBuildArtifactContentsViewer::MarkSelectedFiles

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 782 · function

```
void SBuildArtifactContentsViewer::MarkSelectedFiles()
```

AST · строки 782–802

```
784 Если (!PartTabs.IsValidIndex(ActiveTabIndex))
786   Завершает вызов без значения
789 Объявляет — FPartTab& ActiveTab = PartTabs[ActiveTabIndex];
790 Если (!ActiveTab.ListView.IsValid())
792   Завершает вызов без значения
795 Объявляет — TArray<TSharedPtr<FContentsEntry>> SelectedItems = ActiveTab.ListView->GetSelectedItems();
796 Перебор — for (const TSharedPtr<FContentsEntry>& Item : SelectedItems)
798   Записывает в Item->bIsMarked значение !Item->bIsMarked
801 Вызывает RecalculateMarkedCounts()
```

<a id="sym-1105749"></a>

## SBuildArtifactContentsViewer::RecalculatePartMarkedCounts

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 804 · function

```
void SBuildArtifactContentsViewer::RecalculatePartMarkedCounts(FPartTab & Tab)
```

AST · строки 804–816

```
806 Записывает в Tab.MarkedFileCount значение 0
807 Записывает в Tab.MarkedFileSize значение 0
808 Перебор — for (const TSharedPtr<FContentsEntry>& Entry : Tab.AllFiles)
810   Если (Entry->bIsMarked)
812     Операция — Tab.MarkedFileCount++
813     Обновляет Tab.MarkedFileSize операцией += с Entry->RawSize
```

<a id="sym-1105750"></a>

## SBuildArtifactContentsViewer::RecalculateMarkedCounts

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 818 · function

```
void SBuildArtifactContentsViewer::RecalculateMarkedCounts()
```

AST · строки 818–848

```
820 Записывает в MarkedFileCount значение 0
821 Записывает в MarkedFileSize значение 0
822 Перебор — for (FPartTab& Tab : PartTabs)
824   Вызывает RecalculatePartMarkedCounts(Tab)
825   Обновляет MarkedFileCount операцией += с Tab.MarkedFileCount
826   Обновляет MarkedFileSize операцией += с Tab.MarkedFileSize
829 Если (MarkedStatusText.IsValid())
831   Если (MarkedFileCount > 0)
833     Вызывает MarkedStatusText->SetText(FText::Format( LOCTEXT("MarkedStatusFormat", "{0} {0}|plural(one=file,other=files) marked for download ({1})"), FText::AsNumber(MarkedFileCount), FText::FromString(FormatSize(MarkedFileSize)) ))
841 Перебор — for (FPartTab& Tab : PartTabs)
843   Если (Tab.ListView.IsValid())
845     Вызывает Tab.ListView->RequestListRefresh()
```

<a id="sym-1105751"></a>

## SBuildArtifactContentsViewer::MarkAllFiles

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 850 · function

```
void SBuildArtifactContentsViewer::MarkAllFiles()
```

AST · строки 850–861

```
852 Перебор — for (FPartTab& Tab : PartTabs)
854   Перебор — for (const TSharedPtr<FContentsEntry>& Entry : Tab.AllFiles)
856     Записывает в Entry->bIsMarked значение true
860 Вызывает RecalculateMarkedCounts()
```

<a id="sym-1105752"></a>

## SBuildArtifactContentsViewer::ClearAllMarkedFiles

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 863 · function

```
void SBuildArtifactContentsViewer::ClearAllMarkedFiles()
```

AST · строки 863–885

```
865 Перебор — for (FPartTab& Tab : PartTabs)
867   Перебор — for (const TSharedPtr<FContentsEntry>& Entry : Tab.AllFiles)
869     Записывает в Entry->bIsMarked значение false
873 Записывает в MarkedFileCount значение 0
874 Записывает в MarkedFileSize значение 0
876 Перебор — for (FPartTab& Tab : PartTabs)
878   Записывает в Tab.MarkedFileCount значение 0
879   Записывает в Tab.MarkedFileSize значение 0
880   Если (Tab.ListView.IsValid())
882     Вызывает Tab.ListView->RequestListRefresh()
```

<a id="sym-1105753"></a>

## SBuildArtifactContentsViewer::OnKeyDown

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 887 · function

```
FReply SBuildArtifactContentsViewer::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 887–895

```
889 Если (InKeyEvent.GetKey() == EKeys::SpaceBar)
891   Вызывает MarkSelectedFiles()
892   Возвращает FReply::Handled()
894 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-1105754"></a>

## SBuildArtifactContentsViewer::ComposeDownloadSpec

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 897 · function

```
FDownloadSpec SBuildArtifactContentsViewer::ComposeDownloadSpec() const
```

AST · строки 897–967

```
899 Объявляет — FDownloadSpec Result;
901 Операция — struct FPartInfo { FCbObjectId PartId; TArray<FString> Files; }
907 Объявляет — TArray<TPair<FString, FPartInfo>> PartialParts;
909 Перебор — for (const FPartTab& Tab : PartTabs)
911   Если (Tab.MarkedFileCount == 0)
913     Переходит к следующей итерации — continue;
916   Если (Tab.IsFullyMarked())
918     Вызывает Result.FullyMarkedPartNames.Add(Tab.PartName)
920   Иначе
922     Объявляет — FPartInfo Info;
923     Записывает в Info.PartId значение Tab.PartId
924     Перебор — for (const TSharedPtr<FContentsEntry>& Entry : Tab.AllFiles)
926       Если (Entry->bIsMarked)
928         Вызывает Info.Files.Add(Entry->Name)
931     Вызывает PartialParts.Emplace(Tab.PartName, MoveTemp(Info))
937 Если (!PartialParts.IsEmpty())
939   Объявляет — FString OutputString;
940   Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&OutputString);
942   Вызывает Writer->WriteObjectStart()
943   Вызывает Writer->WriteObjectStart(TEXT("parts"))
944   Перебор — for (const TPair<FString, FPartInfo>& Pair : PartialParts)
946     Вызывает Writer->WriteObjectStart(Pair.Key)
947     Если (!(Pair.Value.PartId == FCbObjectId()))
949       Вызывает Writer->WriteValue(TEXT("partId"), FString(WriteToString<64>(Pair.Value.PartId)))
951     Вызывает Writer->WriteArrayStart(TEXT("files"))
952     Перебор — for (const FString& FileName : Pair.Value.Files)
954       Вызывает Writer->WriteValue(FileName)
956     Вызывает Writer->WriteArrayEnd()
957     Вызывает Writer->WriteObjectEnd()
959   Вызывает Writer->WriteObjectEnd()
960   Вызывает Writer->WriteObjectEnd()
962   Вызывает Writer->Close()
963   Записывает в Result.SpecJSON значение MoveTemp(OutputString)
966 Возвращает Result
```

<a id="sym-1105755"></a>

## SBuildArtifactContentsViewer::ComposeDownloadSpecJSON

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 969 · function

```
FString SBuildArtifactContentsViewer::ComposeDownloadSpecJSON() const
```

AST · строки 969–972

```
971 Возвращает ComposeDownloadSpec().SpecJSON
```

<a id="sym-1105756"></a>

## SBuildArtifactContentsViewer::OnContextMenuOpening

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 974 · function

```
TSharedPtr<SWidget> SBuildArtifactContentsViewer::OnContextMenuOpening()
```

AST · строки 974–1040

```
976 Если (!PartTabs.IsValidIndex(ActiveTabIndex))
978   Возвращает nullptr
981 Объявляет — FPartTab& ActiveTab = PartTabs[ActiveTabIndex];
982 Если (!ActiveTab.ListView.IsValid())
984   Возвращает nullptr
987 Объявляет — TArray<TSharedPtr<FContentsEntry>> SelectedItems = ActiveTab.ListView->GetSelectedItems();
990 Объявляет — TArray<TSharedPtr<FContentsEntry>> FileEntries = MoveTemp(SelectedItems);
991 Если (FileEntries.IsEmpty() || !OnStartFileDownload.IsBound())
993   Возвращает nullptr
996 Объявляет — FMenuBuilder MenuBuilder(/*bCloseAfterSelection*/ true, nullptr, TSharedPtr<FExtender>(), /*bCloseSelfOnly*/ false, &FCoreStyle::Get(), /*bSearchable*/ false);
999 Объявляет — FText Label = FileEntries.Num() == 1 ? LOCTEXT("OpenFile", "Open") : FText::Format(LOCTEXT("OpenFiles", "Open {0} Files"), FText::AsNumber(FileEntries.Num()));
1002 Объявляет — FText Tooltip = FileEntries.Num() == 1 ? LOCTEXT("OpenFileTooltip", "Download this file and open it with the default application") : LOCTEXT("OpenFilesTooltip", "Download selected files and open them with the default application");
1006 Объявляет — FText ExploreLabel = FileEntries.Num() == 1 ? LOCTEXT("ExploreFile", "Open in File Browser") : FText::Format(LOCTEXT("ExploreFiles", "Open {0} Files in File Browser"), FText::AsNumber(FileEntries.Num()));
1009 Объявляет — FText ExploreTooltip = FileEntries.Num() == 1 ? LOCTEXT("ExploreFileTooltip", "Download this file and open its folder in the file browser") : LOCTEXT("ExploreFilesTooltip", "Download selected files and open their folders in the file browser");
1014 Объявляет — TArray<TSharedPtr<FContentsEntry>> ExploreEntries = FileEntries;
1016 Вызывает MenuBuilder.AddMenuEntry( Label, Tooltip, FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this, Entries = MoveTemp(FileEntries)]() { // Must copy because FUIAction stores a shared const copy of the delegate TArray<TSharedPtr<FContentsEntry>> EntriesCopy = Entries; OpenFileEntries(MoveTemp(EntriesCopy)); })) )
1028 Вызывает MenuBuilder.AddMenuEntry( ExploreLabel, ExploreTooltip, FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this, Entries = MoveTemp(ExploreEntries)]() { TArray<TSharedPtr<FContentsEntry>> EntriesCopy = Entries; OpenFileEntries(MoveTemp(EntriesCopy), EFileOpenAction::ExploreFolder); })) )
1039 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1105757"></a>

## SBuildArtifactContentsViewer::OnContextMenuOpening::__anon4e79d4390e02

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 1021 · function

```
SBuildArtifactContentsViewer::OnContextMenuOpening::__anon4e79d4390e02()
```

Лямбда AST · строки 1021–1025

```
1020 Захват лямбды — [this, Entries = MoveTemp(FileEntries)]
1023 Объявляет — TArray<TSharedPtr<FContentsEntry>> EntriesCopy = Entries;
1024 Вызывает OpenFileEntries(MoveTemp(EntriesCopy))
```

<a id="sym-1105758"></a>

## SBuildArtifactContentsViewer::OnContextMenuOpening::__anon4e79d4390f02

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 1033 · function

```
SBuildArtifactContentsViewer::OnContextMenuOpening::__anon4e79d4390f02()
```

Лямбда AST · строки 1033–1036

```
1032 Захват лямбды — [this, Entries = MoveTemp(ExploreEntries)]
1034 Объявляет — TArray<TSharedPtr<FContentsEntry>> EntriesCopy = Entries;
1035 Вызывает OpenFileEntries(MoveTemp(EntriesCopy), EFileOpenAction::ExploreFolder)
```

<a id="sym-1105759"></a>

## SBuildArtifactContentsViewer::OpenFileEntries

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 1042 · function

```
void SBuildArtifactContentsViewer::OpenFileEntries(TArray<TSharedPtr<FContentsEntry>> && FileEntries,EFileOpenAction Action)
```

AST · строки 1042–1059

```
1044 Объявляет — FString Spec = ComposeFileDownloadSpec(FileEntries);
1045 Объявляет — UE::Zen::Build::FBuildServiceInstance::FBuildTransfer Transfer = OnStartFileDownload.Execute(MoveTemp(Spec));
1047 Перебор — for (const TSharedPtr<FContentsEntry>& Entry : FileEntries)
1049   Записывает в Entry->bIsDownloading значение true
1052 Объявляет — bool bNeedTimer = PendingFileOpens.IsEmpty();
1053 Вызывает PendingFileOpens.Add({ MoveTemp(Transfer), MoveTemp(FileEntries), Action })
1055 Если (bNeedTimer)
1057   Вызывает RegisterActiveTimer(0.5f, FWidgetActiveTimerDelegate::CreateSP(this, &SBuildArtifactContentsViewer::PollPendingFileOpens))
```

<a id="sym-1105760"></a>

## SBuildArtifactContentsViewer::ComposeFileDownloadSpec

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 1061 · function

```
FString SBuildArtifactContentsViewer::ComposeFileDownloadSpec(const TArray<TSharedPtr<FContentsEntry>> & FileEntries) const
```

AST · строки 1061–1118

```
1063 Операция — struct FPartInfo { FCbObjectId PartId; TArray<FString> Files; }
1069 Объявляет — TArray<TPair<FString, FPartInfo>> Parts;
1071 Перебор — for (const TSharedPtr<FContentsEntry>& FileEntry : FileEntries)
1073   Объявляет — FString PartNameStr(FileEntry->PartName);
1076   Объявляет — FPartInfo* Found = nullptr;
1077   Перебор — for (TPair<FString, FPartInfo>& Pair : Parts)
1079     Если (Pair.Key == PartNameStr)
1081       Записывает в Found значение &Pair.Value
1082       Выходит из ближайшего цикла или switch — break;
1085   Если (!Found)
1087     Вызывает Parts.Emplace(PartNameStr, FPartInfo{ FileEntry->PartId, {} })
1088     Записывает в Found значение &Parts.Last().Value
1090   Вызывает Found->Files.Add(FileEntry->Name)
1093 Объявляет — FString OutputString;
1094 Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&OutputString);
1096 Вызывает Writer->WriteObjectStart()
1097 Вызывает Writer->WriteObjectStart(TEXT("parts"))
1098 Перебор — for (const TPair<FString, FPartInfo>& Pair : Parts)
1100   Вызывает Writer->WriteObjectStart(Pair.Key)
1101   Если (!(Pair.Value.PartId == FCbObjectId()))
1103     Вызывает Writer->WriteValue(TEXT("partId"), FString(WriteToString<64>(Pair.Value.PartId)))
1105   Вызывает Writer->WriteArrayStart(TEXT("files"))
1106   Перебор — for (const FString& FileName : Pair.Value.Files)
1108     Вызывает Writer->WriteValue(FileName)
1110   Вызывает Writer->WriteArrayEnd()
1111   Вызывает Writer->WriteObjectEnd()
1113 Вызывает Writer->WriteObjectEnd()
1114 Вызывает Writer->WriteObjectEnd()
1116 Вызывает Writer->Close()
1117 Возвращает OutputString
```

<a id="sym-1105761"></a>

## SBuildArtifactContentsViewer::PollPendingFileOpens

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.cpp, строка 1120 · function

```
EActiveTimerReturnType SBuildArtifactContentsViewer::PollPendingFileOpens(double InCurrentTime,float InDeltaTime)
```

AST · строки 1120–1182

```
1122 Объявляет — using namespace UE::Zen::Build;
1124 Цикл — for (int32 i = PendingFileOpens.Num() - 1; i >= 0; --i)
1126   Объявляет — FPendingFileOpen& Pending = PendingFileOpens[i];
1127   Объявляет — FBuildServiceInstance::EBuildTransferStatus Status = Pending.Transfer.GetStatus();
1129   Если (Status == FBuildServiceInstance::EBuildTransferStatus::Succeeded)
1131     Выбор ветви — switch (Pending.Action)
1133       Ветка EFileOpenAction::LaunchFile
1134         Перебор — for (const TSharedPtr<FContentsEntry>& Entry : Pending.Entries)
1136           Объявляет — FString FullPath = FPaths::Combine(Pending.Transfer.GetDestination(), Entry->Name);
1137           Вызывает FPlatformProcess::LaunchFileInDefaultExternalApplication(*FullPath, nullptr, ELaunchVerb::Edit)
1138           Записывает в Entry->bIsDownloading значение false
1140         Выходит из ближайшего цикла или switch — break;
1142       Ветка EFileOpenAction::ExploreFolder
1144         Объявляет — FString CommonPath;
1145         Перебор — for (const TSharedPtr<FContentsEntry>& Entry : Pending.Entries)
1147           Объявляет — FString Folder = FPaths::GetPath(FPaths::Combine(Pending.Transfer.GetDestination(), Entry->Name));
1148           Если (CommonPath.IsEmpty())
1150             Записывает в CommonPath значение Folder
1152           Иначе
1152             Если (!FPaths::IsSamePath(CommonPath, Folder))
1154               Цикл с условием — while (!FPaths::IsUnderDirectory(Folder, CommonPath))
1156                 Записывает в CommonPath значение FPaths::GetPath(CommonPath)
1159           Записывает в Entry->bIsDownloading значение false
1161         Если (!CommonPath.IsEmpty())
1163           Вызывает FPlatformProcess::ExploreFolder(*CommonPath)
1166         Выходит из ближайшего цикла или switch — break;
1168     Вызывает PendingFileOpens.RemoveAt(i)
1170   Иначе
1170     Если (Status == FBuildServiceInstance::EBuildTransferStatus::Failed || Status == FBuildServiceInstance::EBuildTransferStatus::Canceled)
1173       Перебор — for (const TSharedPtr<FContentsEntry>& Entry : Pending.Entries)
1175         Записывает в Entry->bIsDownloading значение false
1177       Вызывает PendingFileOpens.RemoveAt(i)
1181 Возвращает PendingFileOpens.IsEmpty() ? EActiveTimerReturnType::Stop : EActiveTimerReturnType::Continue
```

<a id="sym-1105762"></a>

## FPartTab::GetCheckState

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 37 · prototype

```
ECheckBoxState FPartTab::GetCheckState() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105714)

<a id="sym-1105763"></a>

## FPartTab::IsFullyMarked

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 38 · prototype

```
bool FPartTab::IsFullyMarked() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105715)

<a id="sym-1105764"></a>

## SContentsEntryRow::SLATE_BEGIN_ARGS

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 54 · function

```
SContentsEntryRow::SLATE_BEGIN_ARGS(SContentsEntryRow)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1105765"></a>

## SContentsEntryRow::SLATE_EVENT

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 55 · prototype

```
SContentsEntryRow::SLATE_EVENT(FSimpleDelegate,OnMarkChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1105766"></a>

## SContentsEntryRow::GenerateWidgetForColumn

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 59 · prototype

```
TSharedRef<SWidget> SContentsEntryRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105717)

<a id="sym-1105767"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 66 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(UE::Zen::Build::FBuildServiceInstance::FBuildTransfer,FOnStartFileDownload,FString &&)
```

Явное объявление · строки 66–66

```
Объявляет одноадресный делегат. Аргументы объявления — (UE::Zen::Build::FBuildServiceInstance::FBuildTransfer,FOnStartFileDownload,FString &&). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1105768"></a>

## SBuildArtifactContentsViewer::SLATE_BEGIN_ARGS

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 78 · function

```
SBuildArtifactContentsViewer::SLATE_BEGIN_ARGS(SBuildArtifactContentsViewer)
```

AST · строки 78–79

```
79 Пустое тело функции.
```

<a id="sym-1105769"></a>

## SBuildArtifactContentsViewer::SLATE_ARGUMENT

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 80 · prototype

```
SBuildArtifactContentsViewer::SLATE_ARGUMENT(FString,ArtifactName)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1105770"></a>

## SBuildArtifactContentsViewer::~SBuildArtifactContentsViewer

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 85 · prototype

```
SBuildArtifactContentsViewer::~SBuildArtifactContentsViewer()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105721)

<a id="sym-1105771"></a>

## SBuildArtifactContentsViewer::QueueContents

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 88 · prototype

```
void SBuildArtifactContentsViewer::QueueContents(TMap<FString,UE::Zen::Build::FBuildServiceInstance::FBuildPart> && BuildContents)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105728)

Комментарий исходника

```
Thread-safe: queues contents from a background thread for consumption on the Slate thread.
```

<a id="sym-1105772"></a>

## SBuildArtifactContentsViewer::MarkSelectedFiles

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 91 · prototype

```
void SBuildArtifactContentsViewer::MarkSelectedFiles()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105748)

Комментарий исходника

```
Toggle bIsMarked on selected items in the active tab and update counts.
```

<a id="sym-1105773"></a>

## SBuildArtifactContentsViewer::MarkAllFiles

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 94 · prototype

```
void SBuildArtifactContentsViewer::MarkAllFiles()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105751)

Комментарий исходника

```
Mark all file entries for download across all tabs.
```

<a id="sym-1105774"></a>

## SBuildArtifactContentsViewer::ClearAllMarkedFiles

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 97 · prototype

```
void SBuildArtifactContentsViewer::ClearAllMarkedFiles()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105752)

Комментарий исходника

```
Unmark all marked files across all tabs.
```

<a id="sym-1105775"></a>

## SBuildArtifactContentsViewer::HasMarkedFiles

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 99 · function

```
bool SBuildArtifactContentsViewer::HasMarkedFiles() const
```

Результат определяет оператор > для левого операнда MarkedFileCount и правого операнда 0.

AST · строки 99–99

```
99 Возвращает MarkedFileCount > 0
```

<a id="sym-1105776"></a>

## SBuildArtifactContentsViewer::GetMarkedFileCount

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 100 · function

```
int32 SBuildArtifactContentsViewer::GetMarkedFileCount() const
```

AST · строки 100–100

```
100 Возвращает MarkedFileCount
```

<a id="sym-1105777"></a>

## SBuildArtifactContentsViewer::GetMarkedFileSize

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 101 · function

```
uint64 SBuildArtifactContentsViewer::GetMarkedFileSize() const
```

AST · строки 101–101

```
101 Возвращает MarkedFileSize
```

<a id="sym-1105778"></a>

## SBuildArtifactContentsViewer::RecalculateMarkedCounts

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 104 · prototype

```
void SBuildArtifactContentsViewer::RecalculateMarkedCounts()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105750)

Комментарий исходника

```
Recompute MarkedFileCount/MarkedFileSize from all PartTabs and update status text.
```

<a id="sym-1105779"></a>

## SBuildArtifactContentsViewer::ComposeDownloadSpec

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 107 · prototype

```
FDownloadSpec SBuildArtifactContentsViewer::ComposeDownloadSpec() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105754)

Комментарий исходника

```
Build download spec from marked entries, separating fully-marked parts.
```

<a id="sym-1105780"></a>

## SBuildArtifactContentsViewer::ComposeDownloadSpecJSON

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 110 · prototype

```
FString SBuildArtifactContentsViewer::ComposeDownloadSpecJSON() const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105755)

Комментарий исходника

```
Build download spec JSON from marked entries (thin wrapper).
```

<a id="sym-1105781"></a>

## SBuildArtifactContentsViewer::OnKeyDown

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 112 · prototype

```
FReply SBuildArtifactContentsViewer::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105753)

<a id="sym-1105782"></a>

## SBuildArtifactContentsViewer::FormatSize

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 114 · prototype

```
FString SBuildArtifactContentsViewer::FormatSize(uint64 SizeInBytes)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105738)

<a id="sym-1105783"></a>

## SBuildArtifactContentsViewer::SetContents

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 117 · prototype

```
void SBuildArtifactContentsViewer::SetContents(TMap<FString,UE::Zen::Build::FBuildServiceInstance::FBuildPart> & BuildContents)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105730)

<a id="sym-1105784"></a>

## SBuildArtifactContentsViewer::PollPendingContents

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 119 · prototype

```
EActiveTimerReturnType SBuildArtifactContentsViewer::PollPendingContents(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105729)

<a id="sym-1105785"></a>

## SBuildArtifactContentsViewer::OnContextMenuOpening

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 127 · prototype

```
TSharedPtr<SWidget> SBuildArtifactContentsViewer::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105756)

<a id="sym-1105786"></a>

## SBuildArtifactContentsViewer::OpenFileEntries

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 128 · prototype

```
void SBuildArtifactContentsViewer::OpenFileEntries(TArray<TSharedPtr<FContentsEntry>> && FileEntries,EFileOpenAction Action=EFileOpenAction::LaunchFile)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105759)

<a id="sym-1105787"></a>

## SBuildArtifactContentsViewer::ComposeFileDownloadSpec

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 129 · prototype

```
FString SBuildArtifactContentsViewer::ComposeFileDownloadSpec(const TArray<TSharedPtr<FContentsEntry>> & FileEntries) const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105760)

<a id="sym-1105788"></a>

## SBuildArtifactContentsViewer::PollPendingFileOpens

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 130 · prototype

```
EActiveTimerReturnType SBuildArtifactContentsViewer::PollPendingFileOpens(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105761)

<a id="sym-1105789"></a>

## SBuildArtifactContentsViewer::OnGenerateRow

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 132 · prototype

```
TSharedRef<ITableRow> SBuildArtifactContentsViewer::OnGenerateRow(TSharedPtr<FContentsEntry> Entry,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105737)

<a id="sym-1105790"></a>

## SBuildArtifactContentsViewer::SetActiveTab

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 134 · prototype

```
void SBuildArtifactContentsViewer::SetActiveTab(int32 Index)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105736)

<a id="sym-1105791"></a>

## SBuildArtifactContentsViewer::RecalculatePartMarkedCounts

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 135 · prototype

```
void SBuildArtifactContentsViewer::RecalculatePartMarkedCounts(FPartTab & Tab)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105749)

<a id="sym-1105792"></a>

## SBuildArtifactContentsViewer::RebuildTabBar

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 136 · prototype

```
void SBuildArtifactContentsViewer::RebuildTabBar()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105732)

<a id="sym-1105793"></a>

## SBuildArtifactContentsViewer::RefreshFilteredList

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 137 · prototype

```
void SBuildArtifactContentsViewer::RefreshFilteredList()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105741)

<a id="sym-1105794"></a>

## SBuildArtifactContentsViewer::SortAndRefreshList

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 138 · prototype

```
void SBuildArtifactContentsViewer::SortAndRefreshList()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105739)

<a id="sym-1105795"></a>

## SBuildArtifactContentsViewer::OnSearchTextChanged

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 140 · prototype

```
void SBuildArtifactContentsViewer::OnSearchTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105742)

<a id="sym-1105796"></a>

## SBuildArtifactContentsViewer::GetColumnSortMode

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 142 · prototype

```
EColumnSortMode::Type SBuildArtifactContentsViewer::GetColumnSortMode(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105743)

<a id="sym-1105797"></a>

## SBuildArtifactContentsViewer::OnColumnSortModeChanged

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 143 · prototype

```
void SBuildArtifactContentsViewer::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105744)

<a id="sym-1105798"></a>

## SBuildArtifactContentsViewer::MatchWildcard

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 145 · prototype

```
bool SBuildArtifactContentsViewer::MatchWildcard(FStringView Wildcard,FStringView String)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105745)

<a id="sym-1105799"></a>

## SBuildArtifactContentsViewer::ParseIncludeWildcards

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 146 · prototype

```
void SBuildArtifactContentsViewer::ParseIncludeWildcards(const FString & FilterText,TArray<FString> & OutWildcards)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105746)

<a id="sym-1105800"></a>

## SBuildArtifactContentsViewer::MatchesIncludeWildcards

Source/Editor/StorageServerWidgets/Private/SBuildArtifactContentsViewer.h, строка 147 · prototype

```
bool SBuildArtifactContentsViewer::MatchesIncludeWildcards(const TArray<FString> & IncludeWildcards,FStringView FileName)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105747)

<a id="sym-1105801"></a>

## SBuildArtifactMetadataViewer::Construct

Source/Editor/StorageServerWidgets/Private/SBuildArtifactMetadataViewer.cpp, строка 18 · function

```
void SBuildArtifactMetadataViewer::Construct(const FArguments & InArgs)
```

AST · строки 18–90

```
20 Записывает в ArtifactName значение InArgs._ArtifactName
23 Вызывает ParseMetadata(InArgs._BuildId, InArgs._Metadata)
26 Вызывает RefreshFilteredList()
28 Операция — ChildSlot [ SNew(SVerticalBox) // Header + SVerticalBox::Slot() .AutoHeight() .Padding(8.0f) [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("MetadataHeader", "Metadata for: {0}"), FText::FromString(ArtifactName))) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 12)) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) ] // Search box + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f) [ SNew(SSearchBox) .HintText(LOCTEXT("SearchHint", "Search metadata...")) .OnTextChanged(this, &SBuildArtifactMetadataViewer::OnSearchTextChanged) ] // Metadata list + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(4.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(0.0f) [ SAssignNew(ListView, SListView<TSharedPtr<FMetadataEntry>>) .ListItemsSource(&FilteredMetadataEntries) .OnGenerateRow(this, &SBuildArtifactMetadataViewer::OnGenerateRow) .OnContextMenuOpening(this, &SBuildArtifactMetadataViewer::OnContextMenuOpening) .SelectionMode(ESelectionMode::Single) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("Key") .DefaultLabel(LOCTEXT("KeyColumn", "Key")) .FillWidth(0.3f) + SHeaderRow::Column("Value") .DefaultLabel(LOCTEXT("ValueColumn", "Value")) .FillWidth(0.6f) + SHeaderRow::Column("Type") .DefaultLabel(LOCTEXT("TypeColumn", "Type")) .FillWidth(0.1f) ) ] ] ]
```

<a id="sym-1105802"></a>

## SBuildArtifactMetadataViewer::OnGenerateRow

Source/Editor/StorageServerWidgets/Private/SBuildArtifactMetadataViewer.cpp, строка 92 · function

```
TSharedRef<ITableRow> SBuildArtifactMetadataViewer::OnGenerateRow(TSharedPtr<FMetadataEntry> Entry,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 92–134

```
94 Возвращает SNew(STableRow<TSharedPtr<FMetadataEntry>>, OwnerTable) [ SNew(SHorizontalBox) // Key column + SHorizontalBox::Slot() .FillWidth(0.3f) .Padding(4.0f, 2.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(Entry->Key)) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 9)) .ColorAndOpacity(FStyleColors::AccentGreen) ] // Value column + SHorizontalBox::Slot() .FillWidth(0.6f) .Padding(4.0f, 2.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(Entry->Value)) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 9)) .AutoWrapText(true) ] // Type column + SHorizontalBox::Slot() .FillWidth(0.1f) .Padding(4.0f, 2.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(Entry->Type)) .Font(FCoreStyle::GetDefaultFontStyle("Italic", 8)) .ColorAndOpacity(FStyleColors::Foreground.GetSpecifiedColor() * 0.6f) ] ]
```

<a id="sym-1105803"></a>

## SBuildArtifactMetadataViewer::ParseMetadata

Source/Editor/StorageServerWidgets/Private/SBuildArtifactMetadataViewer.cpp, строка 136 · function

```
void SBuildArtifactMetadataViewer::ParseMetadata(const FCbObjectId & BuildId,const FCbObject & Metadata)
```

AST · строки 136–248

```
138 Вызывает MetadataEntries.Empty()
141 Вызывает MetadataEntries.Add(MakeShared<FMetadataEntry>(TEXT("buildId"), FString(WriteToString<64>(BuildId)), TEXT("ObjectId")))
144 Перебор — for (FCbFieldView Field : Metadata)
146   Объявляет — FUtf8StringView FieldName = Field.GetName();
147   Объявляет — FString Key = FString(FieldName.Len(), FieldName.GetData());
148   Объявляет — FString Value;
149   Объявляет — FString Type;
155   Если (Field.IsNull())
157     Записывает в Value значение TEXT("null")
158     Записывает в Type значение TEXT("Null")
161   Иначе
161     Если (Field.IsBool())
163       Записывает в Value значение Field.AsBool() ? TEXT("true") : TEXT("false")
164       Записывает в Type значение TEXT("Bool")
167     Иначе
167       Если (Field.IsDateTime())
169         Объявляет — FDateTime DateTime = Field.AsDateTime();
170         Записывает в Value значение DateTime.ToString()
171         Записывает в Type значение TEXT("DateTime")
174       Иначе
174         Если (Field.IsObjectId())
176           Записывает в Value значение FString(WriteToString<64>(Field.AsObjectId()))
177           Записывает в Type значение TEXT("ObjectId")
180         Иначе
180           Если (Field.IsUuid())
182             Записывает в Value значение FString(WriteToString<48>(Field.AsUuid()))
183             Записывает в Type значение TEXT("UUID")
186           Иначе
186             Если (Field.IsHash())
188               Записывает в Value значение FString(WriteToString<48>(Field.AsHash()))
189               Записывает в Type значение TEXT("Hash")
192             Иначе
192               Если (Field.IsInteger())
194                 Записывает в Value значение FString::Printf(TEXT("%lld"), Field.AsInt64())
195                 Записывает в Type значение TEXT("Integer")
197               Иначе
197                 Если (Field.IsFloat())
199                   Объявляет — const FCulturePtr LocaleCulture = FInternationalization::Get().GetCulture(FPlatformMisc::GetDefaultLocale());
200                   Объявляет — const FNumberFormattingOptions Options = FNumberFormattingOptions() .SetUseGrouping(false);
202                   Записывает в Value значение FText::AsNumber(Field.AsDouble(), &Options, LocaleCulture).ToString()
203                   Записывает в Type значение TEXT("Float")
206                 Иначе
206                   Если (Field.IsString())
208                     Записывает в Value значение FString(FUTF8ToTCHAR(Field.AsString()))
209                     Записывает в Type значение TEXT("String")
212                   Иначе
212                     Если (Field.IsBinary())
214                       Объявляет — FMemoryView BinaryView = Field.AsBinaryView();
215                       Записывает в Value значение FString::Printf(TEXT("[%lld bytes]"), BinaryView.GetSize())
216                       Записывает в Type значение TEXT("Binary")
219                     Иначе
219                       Если (Field.IsArray())
221                         Записывает в Value значение FString::Printf(TEXT("[%lld elements]"), Field.AsArrayView().Num())
222                         Записывает в Type значение TEXT("Array")
224                       Иначе
224                         Если (Field.IsObject())
226                           Объявляет — int32 FieldCount = 0;
227                           Перебор — for (FCbFieldView ObjectField : Field)
229                             Операция — ++FieldCount
231                           Записывает в Value значение FString::Printf(TEXT("{%d fields}"), FieldCount)
232                           Записывает в Type значение TEXT("Object")
234                         Иначе
236                           Записывает в Value значение TEXT("<Unknown>")
237                           Записывает в Type значение TEXT("Unknown")
240   Вызывает MetadataEntries.Add(MakeShared<FMetadataEntry>(Key, Value, Type))
244 Вызывает MetadataEntries.Sort([](const TSharedPtr<FMetadataEntry>& A, const TSharedPtr<FMetadataEntry>& B) { return A->Key < B->Key; })
```

<a id="sym-1105804"></a>

## SBuildArtifactMetadataViewer::ParseMetadata::__anon662d9fac0102

Source/Editor/StorageServerWidgets/Private/SBuildArtifactMetadataViewer.cpp, строка 245 · function

```
SBuildArtifactMetadataViewer::ParseMetadata::__anon662d9fac0102(const TSharedPtr<FMetadataEntry>& A, const TSharedPtr<FMetadataEntry>& B)
```

Лямбда AST · строки 245–247

```
244 Захват лямбды — []
246 Возвращает A->Key < B->Key
```

<a id="sym-1105805"></a>

## SBuildArtifactMetadataViewer::RefreshFilteredList

Source/Editor/StorageServerWidgets/Private/SBuildArtifactMetadataViewer.cpp, строка 250 · function

```
void SBuildArtifactMetadataViewer::RefreshFilteredList()
```

AST · строки 250–279

```
252 Вызывает FilteredMetadataEntries.Empty()
254 Если (SearchText.IsEmpty())
257   Записывает в FilteredMetadataEntries значение MetadataEntries
259 Иначе
262   Объявляет — FString SearchString = SearchText.ToString().ToLower();
263   Перебор — for (const TSharedPtr<FMetadataEntry>& Entry : MetadataEntries)
265     Если (Entry->Key.ToLower().Contains(SearchString) || Entry->Value.ToLower().Contains(SearchString) || Entry->Type.ToLower().Contains(SearchString))
269       Вызывает FilteredMetadataEntries.Add(Entry)
275 Если (ListView.IsValid())
277   Вызывает ListView->RequestListRefresh()
```

<a id="sym-1105806"></a>

## SBuildArtifactMetadataViewer::OnSearchTextChanged

Source/Editor/StorageServerWidgets/Private/SBuildArtifactMetadataViewer.cpp, строка 281 · function

```
void SBuildArtifactMetadataViewer::OnSearchTextChanged(const FText & InText)
```

AST · строки 281–285

```
283 Записывает в SearchText значение InText
284 Вызывает RefreshFilteredList()
```

<a id="sym-1105807"></a>

## SBuildArtifactMetadataViewer::OnContextMenuOpening

Source/Editor/StorageServerWidgets/Private/SBuildArtifactMetadataViewer.cpp, строка 287 · function

```
TSharedPtr<SWidget> SBuildArtifactMetadataViewer::OnContextMenuOpening()
```

AST · строки 287–324

```
289 Объявляет — TArray<TSharedPtr<FMetadataEntry>> SelectedItems = ListView->GetSelectedItems();
290 Если (SelectedItems.Num() == 0)
292   Возвращает nullptr
295 Объявляет — const bool bCloseAfterSelection = true;
296 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, nullptr);
298 Вызывает MenuBuilder.BeginSection("MetadataCopy", LOCTEXT("CopySection", "Copy"))
300 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyKey", "Copy Key"), LOCTEXT("CopyKeyTooltip", "Copy the metadata key to clipboard"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SBuildArtifactMetadataViewer::CopyKeyToClipboard)) )
307 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyValue", "Copy Value"), LOCTEXT("CopyValueTooltip", "Copy the metadata value to clipboard"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SBuildArtifactMetadataViewer::CopyValueToClipboard)) )
314 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyEntry", "Copy Key: Value"), LOCTEXT("CopyEntryTooltip", "Copy the entire entry as 'Key: Value' to clipboard"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SBuildArtifactMetadataViewer::CopyEntryToClipboard)) )
321 Вызывает MenuBuilder.EndSection()
323 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1105808"></a>

## SBuildArtifactMetadataViewer::CopyKeyToClipboard

Source/Editor/StorageServerWidgets/Private/SBuildArtifactMetadataViewer.cpp, строка 326 · function

```
void SBuildArtifactMetadataViewer::CopyKeyToClipboard()
```

AST · строки 326–333

```
328 Объявляет — TArray<TSharedPtr<FMetadataEntry>> SelectedItems = ListView->GetSelectedItems();
329 Если (SelectedItems.Num() > 0)
331   Вызывает FPlatformApplicationMisc::ClipboardCopy(*SelectedItems[0]->Key)
```

<a id="sym-1105809"></a>

## SBuildArtifactMetadataViewer::CopyValueToClipboard

Source/Editor/StorageServerWidgets/Private/SBuildArtifactMetadataViewer.cpp, строка 335 · function

```
void SBuildArtifactMetadataViewer::CopyValueToClipboard()
```

AST · строки 335–342

```
337 Объявляет — TArray<TSharedPtr<FMetadataEntry>> SelectedItems = ListView->GetSelectedItems();
338 Если (SelectedItems.Num() > 0)
340   Вызывает FPlatformApplicationMisc::ClipboardCopy(*SelectedItems[0]->Value)
```

<a id="sym-1105810"></a>

## SBuildArtifactMetadataViewer::CopyEntryToClipboard

Source/Editor/StorageServerWidgets/Private/SBuildArtifactMetadataViewer.cpp, строка 344 · function

```
void SBuildArtifactMetadataViewer::CopyEntryToClipboard()
```

AST · строки 344–352

```
346 Объявляет — TArray<TSharedPtr<FMetadataEntry>> SelectedItems = ListView->GetSelectedItems();
347 Если (SelectedItems.Num() > 0)
349   Объявляет — FString EntryText = FString::Printf(TEXT("%s: %s"), *SelectedItems[0]->Key, *SelectedItems[0]->Value);
350   Вызывает FPlatformApplicationMisc::ClipboardCopy(*EntryText)
```

<a id="sym-1105811"></a>

## SBuildArtifactMetadataViewer::FMetadataEntry::FMetadataEntry

Source/Editor/StorageServerWidgets/Private/SBuildArtifactMetadataViewer.h, строка 24 · function

```
SBuildArtifactMetadataViewer::FMetadataEntry::FMetadataEntry(const FString & InKey,const FString & InValue,const FString & InType)
```

AST · строки 24–26

```
25 Инициализирует — : Key(InKey), Value(InValue), Type(InType)
26 Пустое тело функции.
```

<a id="sym-1105812"></a>

## SBuildArtifactMetadataViewer::SLATE_BEGIN_ARGS

Source/Editor/StorageServerWidgets/Private/SBuildArtifactMetadataViewer.h, строка 29 · function

```
SBuildArtifactMetadataViewer::SLATE_BEGIN_ARGS(SBuildArtifactMetadataViewer)
```

AST · строки 29–30

```
30 Пустое тело функции.
```

<a id="sym-1105813"></a>

## SBuildArtifactMetadataViewer::SLATE_ARGUMENT

Source/Editor/StorageServerWidgets/Private/SBuildArtifactMetadataViewer.h, строка 31 · prototype

```
SBuildArtifactMetadataViewer::SLATE_ARGUMENT(FCbObject,Metadata)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1105814"></a>

## SBuildArtifactMetadataViewer::OnGenerateRow

Source/Editor/StorageServerWidgets/Private/SBuildArtifactMetadataViewer.h, строка 40 · prototype

```
TSharedRef<ITableRow> SBuildArtifactMetadataViewer::OnGenerateRow(TSharedPtr<FMetadataEntry> Entry,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105802)

Комментарий исходника

```
Generate a row widget for a metadata entry
```

<a id="sym-1105815"></a>

## SBuildArtifactMetadataViewer::OnContextMenuOpening

Source/Editor/StorageServerWidgets/Private/SBuildArtifactMetadataViewer.h, строка 43 · prototype

```
TSharedPtr<SWidget> SBuildArtifactMetadataViewer::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105807)

Комментарий исходника

```
Generate context menu for a row
```

<a id="sym-1105816"></a>

## SBuildArtifactMetadataViewer::ParseMetadata

Source/Editor/StorageServerWidgets/Private/SBuildArtifactMetadataViewer.h, строка 46 · prototype

```
void SBuildArtifactMetadataViewer::ParseMetadata(const FCbObjectId & BuildId,const FCbObject & Metadata)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105803)

Комментарий исходника

```
Parse FCbObject metadata into display entries
```

<a id="sym-1105817"></a>

## SBuildArtifactMetadataViewer::RefreshFilteredList

Source/Editor/StorageServerWidgets/Private/SBuildArtifactMetadataViewer.h, строка 49 · prototype

```
void SBuildArtifactMetadataViewer::RefreshFilteredList()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105805)

Комментарий исходника

```
Refresh the filtered list based on search text
```

<a id="sym-1105818"></a>

## SBuildArtifactMetadataViewer::OnSearchTextChanged

Source/Editor/StorageServerWidgets/Private/SBuildArtifactMetadataViewer.h, строка 52 · prototype

```
void SBuildArtifactMetadataViewer::OnSearchTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105806)

Комментарий исходника

```
Called when search text changes
```

<a id="sym-1105819"></a>

## SBuildArtifactMetadataViewer::CopyKeyToClipboard

Source/Editor/StorageServerWidgets/Private/SBuildArtifactMetadataViewer.h, строка 55 · prototype

```
void SBuildArtifactMetadataViewer::CopyKeyToClipboard()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105808)

Комментарий исходника

```
Copy selected entry key to clipboard
```

<a id="sym-1105820"></a>

## SBuildArtifactMetadataViewer::CopyValueToClipboard

Source/Editor/StorageServerWidgets/Private/SBuildArtifactMetadataViewer.h, строка 58 · prototype

```
void SBuildArtifactMetadataViewer::CopyValueToClipboard()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105809)

Комментарий исходника

```
Copy selected entry value to clipboard
```

<a id="sym-1105821"></a>

## SBuildArtifactMetadataViewer::CopyEntryToClipboard

Source/Editor/StorageServerWidgets/Private/SBuildArtifactMetadataViewer.h, строка 61 · prototype

```
void SBuildArtifactMetadataViewer::CopyEntryToClipboard()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105810)

Комментарий исходника

```
Copy selected entry as "Key: Value" to clipboard
```

<a id="sym-1105822"></a>

## __anon01b69b3f0111::GetOpenFileTempRoot

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 27 · function

```
FString __anon01b69b3f0111::GetOpenFileTempRoot()
```

AST · строки 27–43

```
29 Объявляет — static FString TempRoot = FPaths::Combine( FPlatformProcess::UserTempDir(), TEXT("BuildStorageTool"), TEXT("Scratch"));
33 Объявляет — static bool bCleanupRegistered = false;
34 Если (!bCleanupRegistered)
36   Записывает в bCleanupRegistered значение true
37   Вызывает FCoreDelegates::OnPreExit.AddStatic([]() { IFileManager::Get().DeleteDirectory(*GetOpenFileTempRoot(), false, true); })
42 Возвращает TempRoot
```

<a id="sym-1105823"></a>

## __anon01b69b3f0111::GetOpenFileTempRoot::__anon01b69b3f0202

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 38 · function

```
__anon01b69b3f0111::GetOpenFileTempRoot::__anon01b69b3f0202()
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — []
39 Вызывает IFileManager::Get().DeleteDirectory(*GetOpenFileTempRoot(), false, true)
```

<a id="sym-1105824"></a>

## SBuildArtifactSelection::Construct

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 57 · function

```
void SBuildArtifactSelection::Construct(const FArguments & InArgs)
```

AST · строки 57–107

```
59 Объявляет — using namespace UE::BuildSelection::Internal;
60 Записывает в BuildServiceInstance значение InArgs._BuildServiceInstance
61 Записывает в OnDownloadWithSpec значение InArgs._OnDownloadWithSpec
63 Объявляет — const FSlateColor TitleColor = FStyleColors::AccentWhite;
64 Объявляет — const FSlateFontInfo TitleFont = FCoreStyle::GetDefaultFontStyle("Bold", 10);
66 Если (FString PastConfiguration; ReadSetting(TEXT("Configuration"), PastConfiguration))
68   Записывает в SelectedConfiguration значение MakeShared<FString>(MoveTemp(PastConfiguration))
71 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("BuildArtifactSelection_AvailableBuilds", "Available Builds")) ] +SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(0, 0, 0, 0) [ SAssignNew(SelectedGroupArtifactHeaderGrid, SGridPanel) ] ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .AutoHeight() [ SAssignNew(SelectedGroupArtifactGrid, SGridPanel) ] ]
```

<a id="sym-1105825"></a>

## SBuildArtifactSelection::HasArtifactConfigurations

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 109 · function

```
bool SBuildArtifactSelection::HasArtifactConfigurations() const
```

AST · строки 109–112

```
111 Возвращает !ArtifactConfigurationSet.IsEmpty()
```

<a id="sym-1105826"></a>

## SBuildArtifactSelection::GetSelectedConfiguration

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 114 · function

```
TSharedPtr<FString> SBuildArtifactSelection::GetSelectedConfiguration() const
```

AST · строки 114–117

```
116 Возвращает SelectedConfiguration
```

<a id="sym-1105827"></a>

## SBuildArtifactSelection::GetSelectedArtifacts

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 119 · function

```
const TArray<FString> & SBuildArtifactSelection::GetSelectedArtifacts() const
```

Границы Ctags · строки 119–122

```
121 Возвращает SelectedArtifacts
```

<a id="sym-1105828"></a>

## SBuildArtifactSelection::SetAvailableConfigurations

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 124 · function

```
void SBuildArtifactSelection::SetAvailableConfigurations(TSet<FString> && InArtifactConfigurationSet,TMultiMap<FString,FString> && InArtifactNameMap)
```

AST · строки 124–154

```
129 Объявляет — using namespace UE::BuildSelection::Internal;
130 Записывает в ArtifactConfigurationSet значение MoveTemp(InArtifactConfigurationSet)
131 Записывает в ArtifactNameMap значение MoveTemp(InArtifactNameMap)
133 Вызывает ArtifactConfigurationSet.StableSort(TLess())
134 Вызывает ArtifactNameMap.ValueStableSort(TLess())
136 Вызывает ArtifactConfigurationList.Empty()
137 Если (ArtifactConfigurationSet.Num() > 1)
139   Вызывает ArtifactConfigurationList.Add(MakeShared<FString>(TEXT("All")))
141 Перебор — for (const FString& ArtifactConfiguration : ArtifactConfigurationSet)
143   Вызывает ArtifactConfigurationList.Add(MakeShared<FString>(ArtifactConfiguration))
145 Если (!ArtifactConfigurationList.IsEmpty())
147   Вызывает ConformSelection(SelectedConfiguration, ArtifactConfigurationList)
150 Если (!ArtifactConfigurationList.IsEmpty())
152   Вызывает WriteSetting(TEXT("Configuration"), SelectedConfiguration ? **SelectedConfiguration : TEXT(""))
```

<a id="sym-1105829"></a>

## SBuildArtifactSelection::Refresh

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 156 · function

```
void SBuildArtifactSelection::Refresh(const FStringView InNamespace,const FStringView InGroupDisplayName,const TMap<FString,UE::BuildSelection::Internal::FArtifact> * InNamedArtifacts,FCbObjectId InHighlightBuildId,bool bInCanViewContents)
```

AST · строки 156–175

```
158 Объявляет — using namespace UE::BuildSelection::Internal;
160 Записывает в Namespace значение InNamespace
161 Записывает в bCanViewContents значение bInCanViewContents
162 Записывает в HighlightedBuildId значение InHighlightBuildId
163 Записывает в GroupDisplayName значение InGroupDisplayName
164 Если (InNamedArtifacts)
166   Записывает в NamedArtifacts значение *InNamedArtifacts
168 Иначе
170   Вызывает NamedArtifacts.Empty()
173 Вызывает RebuildSelectedGroupArtifactHeader()
174 Вызывает RebuildSelectedGroupArtifactContents()
```

<a id="sym-1105830"></a>

## SBuildArtifactSelection::RebuildSelectedGroupArtifactHeader

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 177 · function

```
void SBuildArtifactSelection::RebuildSelectedGroupArtifactHeader()
```

AST · строки 177–226

```
179 Если (!SelectedGroupArtifactHeaderGrid)
181   Завершает вызов без значения
184 Вызывает SelectedGroupArtifactHeaderGrid->ClearChildren()
185 Если (ArtifactConfigurationSet.IsEmpty())
187   Завершает вызов без значения
190 Операция — SelectedGroupArtifactHeaderGrid->AddSlot(0, 0) .Padding(10,0,2,0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Justification(ETextJustify::Right) .Text(LOCTEXT("BuildSelection_Configuration", "Configuration:")) ]
199 Операция — SelectedGroupArtifactHeaderGrid->AddSlot(1, 0) .Padding(0,0,0,0) .VAlign(VAlign_Center) [ SNew(SComboBox<TSharedPtr<FString>>) .OptionsSource(&ArtifactConfigurationList) .OnSelectionChanged_Lambda([this](TSharedPtr<FString> NewSelectedConfiguration, ESelectInfo::Type SelectInfo) { if (NewSelectedConfiguration.IsValid() && *NewSelectedConfiguration != *SelectedConfiguration) { SetSelectedConfiguration(NewSelectedConfiguration); RebuildSelectedGroupArtifactContents(); } }) .OnGenerateWidget_Lambda([this](TSharedPtr<FString> Item) { return SNew(STextBlock) .Text(FText::FromString(*Item)); }) [ SNew(STextBlock) .Text_Lambda([this]() { return FText::FromString(SelectedConfiguration ? **SelectedConfiguration : TEXT("")); }) ] ]
```

<a id="sym-1105831"></a>

## SBuildArtifactSelection::RebuildSelectedGroupArtifactHeader::__anon01b69b3f0302

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 206 · function

```
SBuildArtifactSelection::RebuildSelectedGroupArtifactHeader::__anon01b69b3f0302(TSharedPtr<FString> NewSelectedConfiguration, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 206–212

```
205 Захват лямбды — [this]
207 Если (NewSelectedConfiguration.IsValid() && *NewSelectedConfiguration != *SelectedConfiguration)
209   Вызывает SetSelectedConfiguration(NewSelectedConfiguration)
210   Вызывает RebuildSelectedGroupArtifactContents()
```

<a id="sym-1105832"></a>

## SBuildArtifactSelection::RebuildSelectedGroupArtifactHeader::__anon01b69b3f0402

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 214 · function

```
SBuildArtifactSelection::RebuildSelectedGroupArtifactHeader::__anon01b69b3f0402(TSharedPtr<FString> Item)
```

Лямбда AST · строки 214–217

```
213 Захват лямбды — [this]
215 Возвращает SNew(STextBlock) .Text(FText::FromString(*Item))
```

<a id="sym-1105833"></a>

## SBuildArtifactSelection::RebuildSelectedGroupArtifactHeader::__anon01b69b3f0502

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 221 · function

```
SBuildArtifactSelection::RebuildSelectedGroupArtifactHeader::__anon01b69b3f0502()
```

Лямбда AST · строки 221–223

```
220 Захват лямбды — [this]
222 Возвращает FText::FromString(SelectedConfiguration ? **SelectedConfiguration : TEXT(""))
```

<a id="sym-1105834"></a>

## SBuildArtifactSelection::RebuildSelectedGroupArtifactContents

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 228 · function

```
void SBuildArtifactSelection::RebuildSelectedGroupArtifactContents()
```

AST · строки 228–471

```
230 Объявляет — using namespace UE::BuildSelection::Internal;
232 Если (!SelectedGroupArtifactGrid)
234   Завершает вызов без значения
237 Вызывает SelectedGroupArtifactGrid->ClearChildren()
239 Объявляет — int32 Row = 0;
240 Объявляет — int32 Column = 0;
241 Объявляет — TArray<FString> ArtifactNames;
242 Объявляет — const bool bPresentConsistentArtifactNameSet = false;
243 Если (bPresentConsistentArtifactNameSet)
245   Если (!SelectedConfiguration || ArtifactConfigurationSet.IsEmpty())
247     Вызывает ArtifactNameMap.GenerateValueArray(ArtifactNames)
249   Иначе
249     Если (*SelectedConfiguration == TEXT("All"))
251       Перебор — for (const TPair<FString, FString>& ArtifactNamePair : ArtifactNameMap)
253         Вызывает ArtifactNames.AddUnique(ArtifactNamePair.Value)
255       Вызывает ArtifactNames.StableSort(TLess())
257     Иначе
259       Вызывает ArtifactNameMap.MultiFind(*SelectedConfiguration, ArtifactNames)
262 Иначе
264   Если (!SelectedConfiguration || ArtifactConfigurationSet.IsEmpty() || *SelectedConfiguration == TEXT("All"))
266     Вызывает NamedArtifacts.GenerateKeyArray(ArtifactNames)
268   Иначе
270     Объявляет — FName SelectedConfigurationName(*SelectedConfiguration);
271     Перебор — for (const TPair<FString, FArtifact>& NameArtifactPair : NamedArtifacts)
273       Если ((NameArtifactPair.Value.BuildRecord.BuildId == HighlightedBuildId) || NameArtifactPair.Value.Configurations.Contains(SelectedConfigurationName))
276         Вызывает ArtifactNames.Add(NameArtifactPair.Key)
280   Вызывает ArtifactNames.StableSort(TLess())
283 Объявляет — const int32 TotalListCount = ArtifactNames.Num();
285 Объявляет — const int32 MaxRows = FMath::Max(4, FMath::FloorToInt32(FMath::Pow(float(TotalListCount), 0.7)));
287 Объявляет — auto IsBuildGroupArtifactEnabled = [this] (const FString& ArtifactName) { const FArtifact* Artifact = NamedArtifacts.Find(*ArtifactName); if (!Artifact) { return false; } if (Artifact->BuildRecord.BuildId == HighlightedBuildId) { return true; } if (ArtifactConfigurationSet.IsEmpty() || !SelectedConfiguration || *SelectedConfiguration == TEXT("All")) { return true; } if (*SelectedConfiguration == TEXT("None")) { return Artifact->Configurations.IsEmpty(); } return Artifact->Configurations.Contains(FName(*SelectedConfiguration)); };
308 Объявляет — const FSlateFontInfo RegularFont = FCoreStyle::GetDefaultFontStyle("Regular", 10);
309 Объявляет — const FSlateFontInfo HighlightFont = FCoreStyle::GetDefaultFontStyle("Bold", 10);
311 Перебор — for (const FString& ArtifactName : ArtifactNames)
313   Объявляет — TSharedPtr<SCheckBox> CurrentCheckbox;
314   Операция — SelectedGroupArtifactGrid->AddSlot(Column, Row) .Padding(0,0,0,2) [ SNew(SHorizontalBox) .IsEnabled_Lambda([this, ArtifactName, IsBuildGroupArtifactEnabled] { return IsBuildGroupArtifactEnabled(ArtifactName); }) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SAssignNew(CurrentCheckbox, SCheckBox) .IsChecked_Lambda([this, ArtifactName, IsBuildGroupArtifactEnabled] { bool bIsChecked = IsBuildGroupArtifactEnabled(ArtifactName) && SelectedArtifacts.Contains(ArtifactName); return bIsChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this, ArtifactName](ECheckBoxState InNewState) { if (InNewState == ECheckBoxState::Checked) { SelectedArtifacts.AddUnique(ArtifactName); } else if (InNewState == ECheckBoxState::Unchecked) { SelectedArtifacts.Remove(ArtifactName); } }) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage(FStyleDefaults::GetNoBrush()) .Padding(0) .OnMouseButtonDown_Lambda([this, ArtifactName](const FGeometry&, const FPointerEvent& MouseEvent) -> FReply { if (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton) { TSharedRef<SWidget> MenuContent = CreateArtifactMenuWidget(NamedArtifacts.Find(ArtifactName), ArtifactName); FSlateApplication::Get().PushMenu( SharedThis(this), FWidgetPath(), MenuContent, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) ); return FReply::Handled(); } return FReply::Unhandled(); }) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "InvisibleButton") .IsFocusable(false) .OnClicked_Lambda([this, CurrentCheckbox, ArtifactName]() { ECheckBoxState NewState = ECheckBoxState::Checked; if (CurrentCheckbox->IsChecked()) { NewState = ECheckBoxState::Unchecked; } CurrentCheckbox->SetIsChecked(NewState); if (NewState == ECheckBoxState::Checked) { SelectedArtifacts.AddUnique(ArtifactName); } else if (NewState == ECheckBoxState::Unchecked) { SelectedArtifacts.Remove(ArtifactName); } return FReply::Handled(); }) [ SNew(STextBlock) .Justification(ETextJustify::Left) .Text(FText::FromString(ArtifactName)) .ToolTipText_Lambda([this, ArtifactName]() -> FText { if (const FArtifact* Artifact = NamedArtifacts.Find(ArtifactName)) { FCbFieldView TotalSizeField = Artifact->BuildRecord.Metadata["totalSize"]; if (TotalSizeField.HasValue() && !TotalSizeField.HasError()) { uint64 TotalSize = 0; if (TotalSizeField.IsInteger()) { TotalSize = TotalSizeField.AsUInt64(); } else if (TotalSizeField.IsFloat()) { TotalSize = static_cast<uint64>(TotalSizeField.AsDouble()); } else if (TotalSizeField.IsString()) { LexFromString(TotalSize, *FString(FUTF8ToTCHAR(TotalSizeField.AsString()))); } else { return FText::GetEmpty(); } return FText::FromString(SBuildArtifactContentsViewer::FormatSize(TotalSize)); } } return FText::GetEmpty(); }) .Font_Lambda([this, ArtifactName, RegularFont, HighlightFont] { if (FArtifact* Artifact = NamedArtifacts.Find(ArtifactName)) { if (Artifact->BuildRecord.BuildId == HighlightedBuildId) { return HighlightFont; } } return RegularFont; }) .ColorAndOpacity_Lambda([this, ArtifactName] { if (FArtifact* Artifact = NamedArtifacts.Find(ArtifactName)) { if (Artifact->BuildRecord.BuildId == HighlightedBuildId) { return FSlateColor(FStyleColors::AccentYellow); } } return FSlateColor::UseForeground(); }) ] ] ] +SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(0, 0, 8, 0) [ SNew(SComboButton) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("Artifact.SmallContext")) .ForegroundColor(FSlateColor::UseStyle()) .OnGetMenuContent_Lambda([this, ArtifactName, IsBuildGroupArtifactEnabled] { return CreateArtifactMenuWidget(NamedArtifacts.Find(ArtifactName), ArtifactName); }) .HasDownArrow(true) ] ]
465   Если (++Row >= MaxRows)
467     Операция — Column++
468     Записывает в Row значение 0
```

<a id="sym-1105835"></a>

## SBuildArtifactSelection::RebuildSelectedGroupArtifactContents::__anon01b69b3f0602

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 288 · function

```
SBuildArtifactSelection::RebuildSelectedGroupArtifactContents::__anon01b69b3f0602(const FString& ArtifactName)
```

Лямбда AST · строки 288–307

```
287 Захват лямбды — [this]
289 Объявляет — const FArtifact* Artifact = NamedArtifacts.Find(*ArtifactName);
290 Если (!Artifact)
292   Возвращает false
294 Если (Artifact->BuildRecord.BuildId == HighlightedBuildId)
296   Возвращает true
298 Если (ArtifactConfigurationSet.IsEmpty() || !SelectedConfiguration || *SelectedConfiguration == TEXT("All"))
300   Возвращает true
302 Если (*SelectedConfiguration == TEXT("None"))
304   Возвращает Artifact->Configurations.IsEmpty()
306 Возвращает Artifact->Configurations.Contains(FName(*SelectedConfiguration))
```

<a id="sym-1105836"></a>

## SBuildArtifactSelection::RebuildSelectedGroupArtifactContents::__anon01b69b3f0702

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 319 · function

```
SBuildArtifactSelection::RebuildSelectedGroupArtifactContents::__anon01b69b3f0702
```

Лямбда AST · строки 319–321

```
318 Захват лямбды — [this, ArtifactName, IsBuildGroupArtifactEnabled]
320 Возвращает IsBuildGroupArtifactEnabled(ArtifactName)
```

<a id="sym-1105837"></a>

## SBuildArtifactSelection::RebuildSelectedGroupArtifactContents::__anon01b69b3f0802

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 328 · function

```
SBuildArtifactSelection::RebuildSelectedGroupArtifactContents::__anon01b69b3f0802
```

Лямбда AST · строки 328–331

```
327 Захват лямбды — [this, ArtifactName, IsBuildGroupArtifactEnabled]
329 Объявляет — bool bIsChecked = IsBuildGroupArtifactEnabled(ArtifactName) && SelectedArtifacts.Contains(ArtifactName);
330 Возвращает bIsChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1105838"></a>

## SBuildArtifactSelection::RebuildSelectedGroupArtifactContents::__anon01b69b3f0902

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 333 · function

```
SBuildArtifactSelection::RebuildSelectedGroupArtifactContents::__anon01b69b3f0902(ECheckBoxState InNewState)
```

Лямбда AST · строки 333–342

```
332 Захват лямбды — [this, ArtifactName]
334 Если (InNewState == ECheckBoxState::Checked)
336   Вызывает SelectedArtifacts.AddUnique(ArtifactName)
338 Иначе
338   Если (InNewState == ECheckBoxState::Unchecked)
340     Вызывает SelectedArtifacts.Remove(ArtifactName)
```

<a id="sym-1105839"></a>

## SBuildArtifactSelection::RebuildSelectedGroupArtifactContents::__anon01b69b3f0a02

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 352 · function

```
FReply SBuildArtifactSelection::RebuildSelectedGroupArtifactContents::__anon01b69b3f0a02(const FGeometry&, const FPointerEvent& MouseEvent)
```

Лямбда AST · строки 352–366

```
351 Захват лямбды — [this, ArtifactName]
353 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
355   Объявляет — TSharedRef<SWidget> MenuContent = CreateArtifactMenuWidget(NamedArtifacts.Find(ArtifactName), ArtifactName);
356   Вызывает FSlateApplication::Get().PushMenu( SharedThis(this), FWidgetPath(), MenuContent, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
363   Возвращает FReply::Handled()
365 Возвращает FReply::Unhandled()
```

<a id="sym-1105840"></a>

## SBuildArtifactSelection::RebuildSelectedGroupArtifactContents::__anon01b69b3f0b02

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 373 · function

```
SBuildArtifactSelection::RebuildSelectedGroupArtifactContents::__anon01b69b3f0b02()
```

Лямбда AST · строки 373–389

```
372 Захват лямбды — [this, CurrentCheckbox, ArtifactName]
374 Объявляет — ECheckBoxState NewState = ECheckBoxState::Checked;
375 Если (CurrentCheckbox->IsChecked())
377   Записывает в NewState значение ECheckBoxState::Unchecked
379 Вызывает CurrentCheckbox->SetIsChecked(NewState)
380 Если (NewState == ECheckBoxState::Checked)
382   Вызывает SelectedArtifacts.AddUnique(ArtifactName)
384 Иначе
384   Если (NewState == ECheckBoxState::Unchecked)
386     Вызывает SelectedArtifacts.Remove(ArtifactName)
388 Возвращает FReply::Handled()
```

<a id="sym-1105841"></a>

## SBuildArtifactSelection::RebuildSelectedGroupArtifactContents::__anon01b69b3f0c02

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 395 · function

```
FText SBuildArtifactSelection::RebuildSelectedGroupArtifactContents::__anon01b69b3f0c02()
```

Лямбда AST · строки 395–422

```
394 Захват лямбды — [this, ArtifactName]
396 Если (const FArtifact* Artifact = NamedArtifacts.Find(ArtifactName))
398   Объявляет — FCbFieldView TotalSizeField = Artifact->BuildRecord.Metadata["totalSize"];
399   Если (TotalSizeField.HasValue() && !TotalSizeField.HasError())
401     Объявляет — uint64 TotalSize = 0;
402     Если (TotalSizeField.IsInteger())
404       Записывает в TotalSize значение TotalSizeField.AsUInt64()
406     Иначе
406       Если (TotalSizeField.IsFloat())
408         Записывает в TotalSize значение static_cast<uint64>(TotalSizeField.AsDouble())
410       Иначе
410         Если (TotalSizeField.IsString())
412           Вызывает LexFromString(TotalSize, *FString(FUTF8ToTCHAR(TotalSizeField.AsString())))
414         Иначе
416           Возвращает FText::GetEmpty()
418     Возвращает FText::FromString(SBuildArtifactContentsViewer::FormatSize(TotalSize))
421 Возвращает FText::GetEmpty()
```

<a id="sym-1105842"></a>

## SBuildArtifactSelection::RebuildSelectedGroupArtifactContents::__anon01b69b3f0d02

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 424 · function

```
SBuildArtifactSelection::RebuildSelectedGroupArtifactContents::__anon01b69b3f0d02
```

Лямбда AST · строки 424–433

```
423 Захват лямбды — [this, ArtifactName, RegularFont, HighlightFont]
425 Если (FArtifact* Artifact = NamedArtifacts.Find(ArtifactName))
427   Если (Artifact->BuildRecord.BuildId == HighlightedBuildId)
429     Возвращает HighlightFont
432 Возвращает RegularFont
```

<a id="sym-1105843"></a>

## SBuildArtifactSelection::RebuildSelectedGroupArtifactContents::__anon01b69b3f0e02

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 435 · function

```
SBuildArtifactSelection::RebuildSelectedGroupArtifactContents::__anon01b69b3f0e02
```

Лямбда AST · строки 435–444

```
434 Захват лямбды — [this, ArtifactName]
436 Если (FArtifact* Artifact = NamedArtifacts.Find(ArtifactName))
438   Если (Artifact->BuildRecord.BuildId == HighlightedBuildId)
440     Возвращает FSlateColor(FStyleColors::AccentYellow)
443 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1105844"></a>

## SBuildArtifactSelection::RebuildSelectedGroupArtifactContents::__anon01b69b3f0f02

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 458 · function

```
SBuildArtifactSelection::RebuildSelectedGroupArtifactContents::__anon01b69b3f0f02
```

Лямбда AST · строки 458–460

```
457 Захват лямбды — [this, ArtifactName, IsBuildGroupArtifactEnabled]
459 Возвращает CreateArtifactMenuWidget(NamedArtifacts.Find(ArtifactName), ArtifactName)
```

<a id="sym-1105845"></a>

## SBuildArtifactSelection::SetSelectedConfiguration

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 473 · function

```
void SBuildArtifactSelection::SetSelectedConfiguration(const TSharedPtr<FString> InSelectedConfiguration)
```

AST · строки 473–479

```
475 Объявляет — using namespace UE::BuildSelection::Internal;
477 Записывает в SelectedConfiguration значение InSelectedConfiguration
478 Вызывает WriteSetting(TEXT("Configuration"), *SelectedConfiguration)
```

<a id="sym-1105846"></a>

## SBuildArtifactSelection::CreateArtifactMenuWidget

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 481 · function

```
TSharedRef<SWidget> SBuildArtifactSelection::CreateArtifactMenuWidget(UE::BuildSelection::Internal::FArtifact * Artifact,const FString & ArtifactName)
```

AST · строки 481–717

```
483 Объявляет — const bool bCloseAfterSelection = true;
484 Объявляет — const bool bCloseSelfOnly = false;
485 Объявляет — const bool bSearchable = false;
486 Объявляет — const bool bRecursivelySearchable = false;
488 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, nullptr, TSharedPtr<FExtender>(), bCloseSelfOnly, &FCoreStyle::Get(), bSearchable, NAME_None, bRecursivelySearchable);
497 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("BuildSelection_ArtifactBrowseUrl", "Browse Build URL"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, Artifact] { if (FCbFieldView BuildUrlField = Artifact->BuildRecord.Metadata["buildurl"]; BuildUrlField.HasValue() && !BuildUrlField.HasError()) { FString Url(FUTF8ToTCHAR(BuildUrlField.AsString())); FPlatformProcess::LaunchURL(*Url, nullptr, nullptr); } }) ), NAME_None, EUserInterfaceActionType::Button )
515 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("BuildSelection_CopyDownloadUrl", "Copy Download URL"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, Artifact] { if (Artifact) { TSharedPtr<UE::Zen::Build::FBuildServiceInstance> ServiceInstance = BuildServiceInstance.Get(); if (ServiceInstance) { // TODO: This URL format is specific to UE Build Storage - we should genericize this FString Url = FString::Printf(TEXT("%s/api/v2/builds/%s/%s/%s"), *FString(ServiceInstance->GetEffectiveDomain()), *Namespace, *Artifact->BuildRecord.BucketId, *FString(WriteToString<64>(Artifact->BuildRecord.BuildId))); FPlatformApplicationMisc::ClipboardCopy(*Url); } } }) ), NAME_None, EUserInterfaceActionType::Button )
542 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("BuildSelection_ViewMetadata", "View Metadata"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, Artifact, ArtifactName] { if (Artifact) { static const FName MetadataTabId(TEXT("BuildArtifactMetadata")); static TArray<TWeakPtr<SDockTab>> MetadataTabs; static TSharedPtr<SDockTab> PendingTab; // Register a spawner once; it returns the pre-built tab content if (!FGlobalTabmanager::Get()->HasTabSpawner(MetadataTabId)) { FGlobalTabmanager::Get()->RegisterNomadTabSpawner(MetadataTabId, FOnSpawnTab::CreateLambda([](const FSpawnTabArgs&) -> TSharedRef<SDockTab> { return PendingTab.ToSharedRef(); })) .SetMenuType(ETabSpawnerMenuType::Hidden); } // Create full display name including group FString FullDisplayName = ArtifactName; if (!GroupDisplayName.IsEmpty()) { FullDisplayName = FString::Printf(TEXT("%s - %s"), *GroupDisplayName, *ArtifactName); } // Create the tab with real content TSharedRef<SDockTab> NewTab = SNew(SDockTab) .TabRole(ETabRole::DocumentTab) .Label(FText::FromString(FullDisplayName)) [ SNew(SBuildArtifactMetadataViewer) .Metadata(Artifact->BuildRecord.Metadata) .ArtifactName(FullDisplayName) .BuildId(Artifact->BuildRecord.BuildId) ]; // Find any existing live metadata tab TSharedPtr<SDockTab> ExistingTab; for (int32 i = MetadataTabs.Num() - 1; i >= 0; --i) { if (TSharedPtr<SDockTab> Tab = MetadataTabs[i].Pin()) { ExistingTab = Tab; } else { MetadataTabs.RemoveAt(i); } } if (ExistingTab.IsValid()) { // Dock alongside the existing metadata tab FGlobalTabmanager::Get()->InsertNewDocumentTab( MetadataTabId, FTabManager::FLiveTabSearch(), NewTab); } else { // No existing tab; open in a new window via the spawner PendingTab = NewTab; FGlobalTabmanager::Get()->TryInvokeTab(MetadataTabId); PendingTab.Reset(); } MetadataTabs.Add(NewTab); } }) ), NAME_None, EUserInterfaceActionType::Button )
620 Если (bCanViewContents)
622   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("BuildSelection_ViewContents", "View Contents"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, Artifact, ArtifactName] { TSharedPtr<UE::Zen::Build::FBuildServiceInstance> ServiceInstance = BuildServiceInstance.Get(); if (!ServiceInstance || !Artifact) { return; } FString FullDisplayName = ArtifactName; if (!GroupDisplayName.IsEmpty()) { FullDisplayName = FString::Printf(TEXT("%s - %s"), *GroupDisplayName, *ArtifactName); } TSharedRef<SBuildArtifactContentsViewer> Viewer = SNew(SBuildArtifactContentsViewer) .ArtifactName(FullDisplayName) .OnStartFileDownload_Lambda( [ServiceInstance, Artifact, ArtifactName, GroupDisplayName = this->GroupDisplayName, Namespace = this->Namespace] (FString&& DownloadSpec) -> UE::Zen::Build::FBuildServiceInstance::FBuildTransfer { FString DestFolder = FPaths::Combine( GetOpenFileTempRoot(), GroupDisplayName, ArtifactName); return ServiceInstance->StartBuildTransfer( Artifact->BuildRecord.BuildId, TEXT("Open"), DestFolder, Namespace, Artifact->BuildRecord.BucketId, FString(), FString(), MoveTemp(DownloadSpec), TArray<FString>(), TArray<FString>(), FStringView(), UE::Zen::Build::EBuildTransferRequestFlags::Append); }); FString BuildIdString = FString(WriteToString<64>(Artifact->BuildRecord.BuildId)); TWeakPtr<SBuildArtifactContentsViewer> WeakViewer = Viewer; ServiceInstance->ListBuildContents(Namespace, Artifact->BuildRecord.BucketId, BuildIdString, [WeakViewer](TMap<FString, UE::Zen::Build::FBuildServiceInstance::FBuildPart>&& BuildContents) { if (TSharedPtr<SBuildArtifactContentsViewer> Viewer = WeakViewer.Pin()) { Viewer->QueueContents(MoveTemp(BuildContents)); } }); if (!FDialogCommands::IsRegistered()) { FDialogCommands::Register(); } TSharedPtr<SBuildArtifactContentsViewer> ViewerPtr = Viewer; TSharedRef<SCustomDialog> Dialog = SNew(SCustomDialog) .Title(FText::Format(LOCTEXT("ViewContentsTitle", "Build Contents: {0}"), FText::FromString(FullDisplayName))) .ClientSize(FVector2D(800, 600)) .UseScrollBox(false) .HAlignContent(HAlign_Fill) .VAlignContent(VAlign_Fill) .Content() [ Viewer ] .Buttons({ SCustomDialog::FButton(LOCTEXT("DownloadMarked", "Download Marked")) .SetIsEnabled(TAttribute<bool>::CreateLambda([ViewerPtr]() { return ViewerPtr.IsValid() && ViewerPtr->HasMarkedFiles(); })), SCustomDialog::FButton(LOCTEXT("Close", "Close")) }); int32 ButtonIndex = Dialog->ShowModal(); if (ButtonIndex == 0 && ViewerPtr->HasMarkedFiles()) { FDownloadSpec Spec = ViewerPtr->ComposeDownloadSpec(); OnDownloadWithSpec.ExecuteIfBound(ArtifactName, *Artifact, Spec.SpecJSON, Spec.FullyMarkedPartNames); } }) ), NAME_None, EUserInterfaceActionType::Button )
716 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1105847"></a>

## SBuildArtifactSelection::CreateArtifactMenuWidget::__anon01b69b3f1002

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 503 · function

```
SBuildArtifactSelection::CreateArtifactMenuWidget::__anon01b69b3f1002
```

Лямбда AST · строки 503–509

```
502 Захват лямбды — [this, Artifact]
504 Если (FCbFieldView BuildUrlField = Artifact->BuildRecord.Metadata["buildurl"]; BuildUrlField.HasValue() && !BuildUrlField.HasError())
506   Объявляет — FString Url(FUTF8ToTCHAR(BuildUrlField.AsString()));
507   Вызывает FPlatformProcess::LaunchURL(*Url, nullptr, nullptr)
```

<a id="sym-1105848"></a>

## SBuildArtifactSelection::CreateArtifactMenuWidget::__anon01b69b3f1102

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 521 · function

```
SBuildArtifactSelection::CreateArtifactMenuWidget::__anon01b69b3f1102
```

Лямбда AST · строки 521–536

```
520 Захват лямбды — [this, Artifact]
522 Если (Artifact)
524   Объявляет — TSharedPtr<UE::Zen::Build::FBuildServiceInstance> ServiceInstance = BuildServiceInstance.Get();
525   Если (ServiceInstance)
528     Объявляет — FString Url = FString::Printf(TEXT("%s/api/v2/builds/%s/%s/%s"), *FString(ServiceInstance->GetEffectiveDomain()), *Namespace, *Artifact->BuildRecord.BucketId, *FString(WriteToString<64>(Artifact->BuildRecord.BuildId)));
533     Вызывает FPlatformApplicationMisc::ClipboardCopy(*Url)
```

<a id="sym-1105849"></a>

## SBuildArtifactSelection::CreateArtifactMenuWidget::__anon01b69b3f1202

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 548 · function

```
SBuildArtifactSelection::CreateArtifactMenuWidget::__anon01b69b3f1202
```

Лямбда AST · строки 548–614

```
547 Захват лямбды — [this, Artifact, ArtifactName]
549 Если (Artifact)
551   Объявляет — static const FName MetadataTabId(TEXT("BuildArtifactMetadata"));
552   Объявляет — static TArray<TWeakPtr<SDockTab>> MetadataTabs;
553   Объявляет — static TSharedPtr<SDockTab> PendingTab;
556   Если (!FGlobalTabmanager::Get()->HasTabSpawner(MetadataTabId))
558     Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(MetadataTabId, FOnSpawnTab::CreateLambda([](const FSpawnTabArgs&) -> TSharedRef<SDockTab> { return PendingTab.ToSharedRef(); })) .SetMenuType(ETabSpawnerMenuType::Hidden)
567   Объявляет — FString FullDisplayName = ArtifactName;
568   Если (!GroupDisplayName.IsEmpty())
570     Записывает в FullDisplayName значение FString::Printf(TEXT("%s - %s"), *GroupDisplayName, *ArtifactName)
574   Объявляет — TSharedRef<SDockTab> NewTab = SNew(SDockTab) .TabRole(ETabRole::DocumentTab) .Label(FText::FromString(FullDisplayName)) [ SNew(SBuildArtifactMetadataViewer) .Metadata(Artifact->BuildRecord.Metadata) .ArtifactName(FullDisplayName) .BuildId(Artifact->BuildRecord.BuildId) ];
585   Объявляет — TSharedPtr<SDockTab> ExistingTab;
586   Цикл — for (int32 i = MetadataTabs.Num() - 1; i >= 0; --i)
588     Если (TSharedPtr<SDockTab> Tab = MetadataTabs[i].Pin())
590       Записывает в ExistingTab значение Tab
592     Иначе
594       Вызывает MetadataTabs.RemoveAt(i)
598   Если (ExistingTab.IsValid())
601     Вызывает FGlobalTabmanager::Get()->InsertNewDocumentTab( MetadataTabId, FTabManager::FLiveTabSearch(), NewTab)
604   Иначе
607     Записывает в PendingTab значение NewTab
608     Вызывает FGlobalTabmanager::Get()->TryInvokeTab(MetadataTabId)
609     Вызывает PendingTab.Reset()
612   Вызывает MetadataTabs.Add(NewTab)
```

<a id="sym-1105850"></a>

## SBuildArtifactSelection::CreateArtifactMenuWidget::__anon01b69b3f1202::__anon01b69b3f1302

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 560 · function

```
TSharedRef<SDockTab> SBuildArtifactSelection::CreateArtifactMenuWidget::__anon01b69b3f1202::__anon01b69b3f1302(const FSpawnTabArgs&)
```

Лямбда AST · строки 560–562

```
559 Захват лямбды — []
561 Возвращает PendingTab.ToSharedRef()
```

<a id="sym-1105851"></a>

## SBuildArtifactSelection::CreateArtifactMenuWidget::__anon01b69b3f1402

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 628 · function

```
SBuildArtifactSelection::CreateArtifactMenuWidget::__anon01b69b3f1402
```

Лямбда AST · строки 628–709

```
627 Захват лямбды — [this, Artifact, ArtifactName]
629 Объявляет — TSharedPtr<UE::Zen::Build::FBuildServiceInstance> ServiceInstance = BuildServiceInstance.Get();
630 Если (!ServiceInstance || !Artifact)
632   Завершает вызов без значения
635 Объявляет — FString FullDisplayName = ArtifactName;
636 Если (!GroupDisplayName.IsEmpty())
638   Записывает в FullDisplayName значение FString::Printf(TEXT("%s - %s"), *GroupDisplayName, *ArtifactName)
641 Объявляет — TSharedRef<SBuildArtifactContentsViewer> Viewer = SNew(SBuildArtifactContentsViewer) .ArtifactName(FullDisplayName) .OnStartFileDownload_Lambda( [ServiceInstance, Artifact, ArtifactName, GroupDisplayName = this->GroupDisplayName, Namespace = this->Namespace] (FString&& DownloadSpec) -> UE::Zen::Build::FBuildServiceInstance::FBuildTransfer { FString DestFolder = FPaths::Combine( GetOpenFileTempRoot(), GroupDisplayName, ArtifactName); return ServiceInstance->StartBuildTransfer( Artifact->BuildRecord.BuildId, TEXT("Open"), DestFolder, Namespace, Artifact->BuildRecord.BucketId, FString(), FString(), MoveTemp(DownloadSpec), TArray<FString>(), TArray<FString>(), FStringView(), UE::Zen::Build::EBuildTransferRequestFlags::Append); });
667 Объявляет — FString BuildIdString = FString(WriteToString<64>(Artifact->BuildRecord.BuildId));
668 Объявляет — TWeakPtr<SBuildArtifactContentsViewer> WeakViewer = Viewer;
669 Вызывает ServiceInstance->ListBuildContents(Namespace, Artifact->BuildRecord.BucketId, BuildIdString, [WeakViewer](TMap<FString, UE::Zen::Build::FBuildServiceInstance::FBuildPart>&& BuildContents) { if (TSharedPtr<SBuildArtifactContentsViewer> Viewer = WeakViewer.Pin()) { Viewer->QueueContents(MoveTemp(BuildContents)); } })
678 Если (!FDialogCommands::IsRegistered())
680   Вызывает FDialogCommands::Register()
683 Объявляет — TSharedPtr<SBuildArtifactContentsViewer> ViewerPtr = Viewer;
684 Объявляет — TSharedRef<SCustomDialog> Dialog = SNew(SCustomDialog) .Title(FText::Format(LOCTEXT("ViewContentsTitle", "Build Contents: {0}"), FText::FromString(FullDisplayName))) .ClientSize(FVector2D(800, 600)) .UseScrollBox(false) .HAlignContent(HAlign_Fill) .VAlignContent(VAlign_Fill) .Content() [ Viewer ] .Buttons({ SCustomDialog::FButton(LOCTEXT("DownloadMarked", "Download Marked")) .SetIsEnabled(TAttribute<bool>::CreateLambda([ViewerPtr]() { return ViewerPtr.IsValid() && ViewerPtr->HasMarkedFiles(); })), SCustomDialog::FButton(LOCTEXT("Close", "Close")) });
703 Объявляет — int32 ButtonIndex = Dialog->ShowModal();
704 Если (ButtonIndex == 0 && ViewerPtr->HasMarkedFiles())
706   Объявляет — FDownloadSpec Spec = ViewerPtr->ComposeDownloadSpec();
707   Вызывает OnDownloadWithSpec.ExecuteIfBound(ArtifactName, *Artifact, Spec.SpecJSON, Spec.FullyMarkedPartNames)
```

<a id="sym-1105852"></a>

## SBuildArtifactSelection::CreateArtifactMenuWidget::__anon01b69b3f1402::__anon01b69b3f1502

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 648 · function

```
UE::Zen::Build::FBuildServiceInstance::FBuildTransfer SBuildArtifactSelection::CreateArtifactMenuWidget::__anon01b69b3f1402::__anon01b69b3f1502(FString&& DownloadSpec)
```

Лямбда AST · строки 648–665

```
645 Захват лямбды — [ServiceInstance, Artifact, ArtifactName, GroupDisplayName = this->GroupDisplayName, Namespace = this->Namespace]
649 Объявляет — FString DestFolder = FPaths::Combine( GetOpenFileTempRoot(), GroupDisplayName, ArtifactName);
652 Возвращает ServiceInstance->StartBuildTransfer( Artifact->BuildRecord.BuildId, TEXT("Open"), DestFolder, Namespace, Artifact->BuildRecord.BucketId, FString(), FString(), MoveTemp(DownloadSpec), TArray<FString>(), TArray<FString>(), FStringView(), UE::Zen::Build::EBuildTransferRequestFlags::Append)
```

<a id="sym-1105853"></a>

## SBuildArtifactSelection::CreateArtifactMenuWidget::__anon01b69b3f1402::__anon01b69b3f1602

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 671 · function

```
SBuildArtifactSelection::CreateArtifactMenuWidget::__anon01b69b3f1402::__anon01b69b3f1602(TMap<FString, UE::Zen::Build::FBuildServiceInstance::FBuildPart>&& BuildContents)
```

Лямбда AST · строки 671–676

```
670 Захват лямбды — [WeakViewer]
672 Если (TSharedPtr<SBuildArtifactContentsViewer> Viewer = WeakViewer.Pin())
674   Вызывает Viewer->QueueContents(MoveTemp(BuildContents))
```

<a id="sym-1105854"></a>

## SBuildArtifactSelection::CreateArtifactMenuWidget::__anon01b69b3f1402::__anon01b69b3f1702

Source/Editor/StorageServerWidgets/Private/SBuildArtifactSelection.cpp, строка 697 · function

```
SBuildArtifactSelection::CreateArtifactMenuWidget::__anon01b69b3f1402::__anon01b69b3f1702()
```

Лямбда AST · строки 697–699

```
696 Захват лямбды — [ViewerPtr]
698 Возвращает ViewerPtr.IsValid() && ViewerPtr->HasMarkedFiles()
```

<a id="sym-1105855"></a>

## SBuildLogin::Construct

Source/Editor/StorageServerWidgets/Private/SBuildLogin.cpp, строка 20 · function

```
void SBuildLogin::Construct(const FArguments & InArgs)
```

AST · строки 20–55

```
22 Объявляет — using namespace UE::Zen::Build;
23 Записывает в ZenServiceInstance значение InArgs._ZenServiceInstance
24 Записывает в BuildServiceInstance значение InArgs._BuildServiceInstance
26 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0, 0, 0, 0) .Expose(GridSlot) [ GetGridPanel() ] ]
39 Если (TSharedPtr<FBuildServiceInstance> ServiceInstance = BuildServiceInstance.Get())
41   Вызывает ServiceInstance->Connect(false, [this, SharedThis=AsShared(), ServiceInstance] (FBuildServiceInstance::EConnectionState ConnectionState, FBuildServiceInstance::EConnectionFailureReason FailureReason) { if (ConnectionState == FBuildServiceInstance::EConnectionState::ConnectionSucceeded) { ServiceInstance->RefreshNamespacesAndBuckets(); } else { LastConnectionFailureReason = FailureReason; } })
```

<a id="sym-1105856"></a>

## SBuildLogin::Construct::__anon5858d5c40102

Source/Editor/StorageServerWidgets/Private/SBuildLogin.cpp, строка 44 · function

```
SBuildLogin::Construct::__anon5858d5c40102(FBuildServiceInstance::EConnectionState ConnectionState, FBuildServiceInstance::EConnectionFailureReason FailureReason)
```

Лямбда AST · строки 44–53

```
41 Захват лямбды — [this, SharedThis=AsShared(), ServiceInstance]
45 Если (ConnectionState == FBuildServiceInstance::EConnectionState::ConnectionSucceeded)
47   Вызывает ServiceInstance->RefreshNamespacesAndBuckets()
49 Иначе
51   Записывает в LastConnectionFailureReason значение FailureReason
```

<a id="sym-1105857"></a>

## SBuildLogin::GetEffectiveConnectionState

Source/Editor/StorageServerWidgets/Private/SBuildLogin.cpp, строка 57 · function

```
UE::Zen::Build::FBuildServiceInstance::EConnectionState SBuildLogin::GetEffectiveConnectionState(TSharedPtr<UE::Zen::Build::FBuildServiceInstance> ServiceInstance) const
```

AST · строки 57–72

```
59 Объявляет — using namespace UE::Zen::Build;
60 Объявляет — FBuildServiceInstance::EConnectionState ConnectionState = ServiceInstance->GetConnectionState();
61 Если (!bTriggeredInteractiveLogin && (ConnectionState == FBuildServiceInstance::EConnectionState::ConnectionFailed) && (LastConnectionFailureReason == FBuildServiceInstance::EConnectionFailureReason::FailedToAcquireAccessToken) )
68   Записывает в ConnectionState значение FBuildServiceInstance::EConnectionState::NotStarted
71 Возвращает ConnectionState
```

<a id="sym-1105858"></a>

## SBuildLogin::GetGridPanel

Source/Editor/StorageServerWidgets/Private/SBuildLogin.cpp, строка 74 · function

```
TSharedRef<SWidget> SBuildLogin::GetGridPanel()
```

AST · строки 74–208

```
76 Объявляет — using namespace UE::Zen::Build;
77 Объявляет — TSharedRef<SGridPanel> Panel = SNew(SGridPanel);
79 Объявляет — const float RowMargin = 0.0f;
80 Объявляет — const float ColumnMargin = 10.0f;
81 Объявляет — const FSlateColor TitleColor = FStyleColors::AccentWhite;
82 Объявляет — const FSlateFontInfo TitleFont = FCoreStyle::GetDefaultFontStyle("Bold", 10);
84 Операция — Panel->AddSlot(0, 0) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("BuildConnect_StatusLabel", "Status:")) ]
93 Операция — Panel->AddSlot(1, 0) .Padding(FMargin(2.0f, RowMargin)) [ SNew(STextBlock) .Text_Lambda([this] { if (TSharedPtr<FBuildServiceInstance> ServiceInstance = BuildServiceInstance.Get()) { FBuildServiceInstance::EConnectionState ConnectionState = GetEffectiveConnectionState(ServiceInstance); switch (ConnectionState) { case FBuildServiceInstance::EConnectionState::NotStarted: return LOCTEXT("BuildConnect_StatusValueNotConnected", "Not Connected"); case FBuildServiceInstance::EConnectionState::ConnectionInProgress: return LOCTEXT("BuildConnect_StatusValueConnecting", "Connecting..."); case FBuildServiceInstance::EConnectionState::ConnectionSucceeded: { return FText::Format(LOCTEXT("BuildConnect_StatusValueConnected", "Connected to {0}"), FText::FromStringView(ServiceInstance->GetEffectiveDomain())); } case FBuildServiceInstance::EConnectionState::ConnectionFailed: return LOCTEXT("BuildConnect_StatusValueConnectionFailed", "Connection failed"); } } return LOCTEXT("BuildConnect_StatusValueError", "Error"); }) .Visibility_Lambda([this] { if (TSharedPtr<FBuildServiceInstance> ServiceInstance = BuildServiceInstance.Get()) { if (ServiceInstance->GetConnectionState() == FBuildServiceInstance::EConnectionState::NotStarted) { return EVisibility::Collapsed; } } return EVisibility::Visible; }) ]
133 Операция — Panel->AddSlot(2, 0) .Padding(FMargin(2.0f, RowMargin)) [ SNew(SHorizontalBox) .Visibility_Lambda([this] { if (TSharedPtr<FBuildServiceInstance> ServiceInstance = BuildServiceInstance.Get()) { if (ServiceInstance->GetConnectionState() != FBuildServiceInstance::EConnectionState::ConnectionInProgress) { return EVisibility::Visible; } } return EVisibility::Hidden; }) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(TEXT("("))) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SHyperlink) .Style(FAppStyle::Get(), TEXT("NavigationHyperlink")) .Text_Lambda([this] { if (TSharedPtr<FBuildServiceInstance> ServiceInstance = BuildServiceInstance.Get()) { FBuildServiceInstance::EConnectionState ConnectionState = GetEffectiveConnectionState(ServiceInstance); switch (ConnectionState) { case FBuildServiceInstance::EConnectionState::ConnectionSucceeded: case FBuildServiceInstance::EConnectionState::ConnectionFailed: return LOCTEXT("BuildLogin_ReconnectLink", "reconnect"); } } return LOCTEXT("BuildLogin_ConnectLink", "Click to connect"); }) .OnNavigate_Lambda([this] { if (TSharedPtr<FBuildServiceInstance> ServiceInstance = BuildServiceInstance.Get()) { bTriggeredInteractiveLogin = true; ServiceInstance->Connect(true, [this, SharedThis=AsShared(), ServiceInstance] (FBuildServiceInstance::EConnectionState ConnectionState, FBuildServiceInstance::EConnectionFailureReason FailureReason) { if (ConnectionState == FBuildServiceInstance::EConnectionState::ConnectionSucceeded) { ServiceInstance->RefreshNamespacesAndBuckets(); } else { LastConnectionFailureReason = FailureReason; } }); } }) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(TEXT(")"))) ] ]
207 Возвращает Panel
```

<a id="sym-1105859"></a>

## SBuildLogin::GetGridPanel::__anon5858d5c40202

Source/Editor/StorageServerWidgets/Private/SBuildLogin.cpp, строка 98 · function

```
SBuildLogin::GetGridPanel::__anon5858d5c40202
```

Лямбда AST · строки 98–119

```
97 Захват лямбды — [this]
99 Если (TSharedPtr<FBuildServiceInstance> ServiceInstance = BuildServiceInstance.Get())
101   Объявляет — FBuildServiceInstance::EConnectionState ConnectionState = GetEffectiveConnectionState(ServiceInstance);
103   Выбор ветви — switch (ConnectionState)
105     Ветка FBuildServiceInstance::EConnectionState::NotStarted
106       Возвращает LOCTEXT("BuildConnect_StatusValueNotConnected", "Not Connected")
107     Ветка FBuildServiceInstance::EConnectionState::ConnectionInProgress
108       Возвращает LOCTEXT("BuildConnect_StatusValueConnecting", "Connecting...")
109     Ветка FBuildServiceInstance::EConnectionState::ConnectionSucceeded
111       Возвращает FText::Format(LOCTEXT("BuildConnect_StatusValueConnected", "Connected to {0}"), FText::FromStringView(ServiceInstance->GetEffectiveDomain()))
114     Ветка FBuildServiceInstance::EConnectionState::ConnectionFailed
115       Возвращает LOCTEXT("BuildConnect_StatusValueConnectionFailed", "Connection failed")
118 Возвращает LOCTEXT("BuildConnect_StatusValueError", "Error")
```

<a id="sym-1105860"></a>

## SBuildLogin::GetGridPanel::__anon5858d5c40302

Source/Editor/StorageServerWidgets/Private/SBuildLogin.cpp, строка 121 · function

```
SBuildLogin::GetGridPanel::__anon5858d5c40302
```

Лямбда AST · строки 121–130

```
120 Захват лямбды — [this]
122 Если (TSharedPtr<FBuildServiceInstance> ServiceInstance = BuildServiceInstance.Get())
124   Если (ServiceInstance->GetConnectionState() == FBuildServiceInstance::EConnectionState::NotStarted)
126     Возвращает EVisibility::Collapsed
129 Возвращает EVisibility::Visible
```

<a id="sym-1105861"></a>

## SBuildLogin::GetGridPanel::__anon5858d5c40402

Source/Editor/StorageServerWidgets/Private/SBuildLogin.cpp, строка 138 · function

```
SBuildLogin::GetGridPanel::__anon5858d5c40402
```

Лямбда AST · строки 138–147

```
137 Захват лямбды — [this]
139 Если (TSharedPtr<FBuildServiceInstance> ServiceInstance = BuildServiceInstance.Get())
141   Если (ServiceInstance->GetConnectionState() != FBuildServiceInstance::EConnectionState::ConnectionInProgress)
143     Возвращает EVisibility::Visible
146 Возвращает EVisibility::Hidden
```

<a id="sym-1105862"></a>

## SBuildLogin::GetGridPanel::__anon5858d5c40502

Source/Editor/StorageServerWidgets/Private/SBuildLogin.cpp, строка 162 · function

```
SBuildLogin::GetGridPanel::__anon5858d5c40502
```

Лямбда AST · строки 162–175

```
161 Захват лямбды — [this]
163 Если (TSharedPtr<FBuildServiceInstance> ServiceInstance = BuildServiceInstance.Get())
165   Объявляет — FBuildServiceInstance::EConnectionState ConnectionState = GetEffectiveConnectionState(ServiceInstance);
167   Выбор ветви — switch (ConnectionState)
169     Ветка FBuildServiceInstance::EConnectionState::ConnectionSucceeded
170     Ветка FBuildServiceInstance::EConnectionState::ConnectionFailed
171       Возвращает LOCTEXT("BuildLogin_ReconnectLink", "reconnect")
174 Возвращает LOCTEXT("BuildLogin_ConnectLink", "Click to connect")
```

<a id="sym-1105863"></a>

## SBuildLogin::GetGridPanel::__anon5858d5c40602

Source/Editor/StorageServerWidgets/Private/SBuildLogin.cpp, строка 177 · function

```
SBuildLogin::GetGridPanel::__anon5858d5c40602
```

Лямбда AST · строки 177–195

```
176 Захват лямбды — [this]
178 Если (TSharedPtr<FBuildServiceInstance> ServiceInstance = BuildServiceInstance.Get())
180   Записывает в bTriggeredInteractiveLogin значение true
181   Вызывает ServiceInstance->Connect(true, [this, SharedThis=AsShared(), ServiceInstance] (FBuildServiceInstance::EConnectionState ConnectionState, FBuildServiceInstance::EConnectionFailureReason FailureReason) { if (ConnectionState == FBuildServiceInstance::EConnectionState::ConnectionSucceeded) { ServiceInstance->RefreshNamespacesAndBuckets(); } else { LastConnectionFailureReason = FailureReason; } })
```

<a id="sym-1105864"></a>

## SBuildLogin::GetGridPanel::__anon5858d5c40602::__anon5858d5c40702

Source/Editor/StorageServerWidgets/Private/SBuildLogin.cpp, строка 184 · function

```
SBuildLogin::GetGridPanel::__anon5858d5c40602::__anon5858d5c40702(FBuildServiceInstance::EConnectionState ConnectionState, FBuildServiceInstance::EConnectionFailureReason FailureReason)
```

Лямбда AST · строки 184–193

```
181 Захват лямбды — [this, SharedThis=AsShared(), ServiceInstance]
185 Если (ConnectionState == FBuildServiceInstance::EConnectionState::ConnectionSucceeded)
187   Вызывает ServiceInstance->RefreshNamespacesAndBuckets()
189 Иначе
191   Записывает в LastConnectionFailureReason значение FailureReason
```

<a id="sym-1105865"></a>

## SBuildSelection::MakeKnownBuildTypePattern

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 56 · function

```
TPair<FRegexPattern,SBuildSelection::FKnownBuildType> SBuildSelection::MakeKnownBuildTypePattern(const FStringView InPattern,EBuildType Type,FText && InText,int InDefaultSelectionOrdering)
```

AST · строки 56–60

```
58 Объявляет — FString Pattern(InPattern);
59 Возвращает TPair<FRegexPattern, FKnownBuildType>(Pattern, FKnownBuildType{Type, InText, InDefaultSelectionOrdering})
```

<a id="sym-1105866"></a>

## SBuildSelection::Construct

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 62 · function

```
void SBuildSelection::Construct(const FArguments & InArgs)
```

AST · строки 62–223

```
64 Объявляет — using namespace UE::BuildSelection::Internal;
66 Записывает в KnownBuildTypePatterns значение { // These should be made more constinent and perhaps specified in INI MakeKnownBuildTypePattern(TEXT(".*oplog-?(.*)"), EBuildType::Oplog, LOCTEXT("BuildSelection_BuildType_Oplog", "Cook Snapshot") ), MakeKnownBuildTypePattern(TEXT(".*packaged-?build-?(.*)"), EBuildType::PackagedBuild, LOCTEXT("BuildSelection_BuildType_PackagedBuild", "Packaged Build"), 1), MakeKnownBuildTypePattern(TEXT(".*staged-?(.*?)-?build.*"), EBuildType::StagedBuild, LOCTEXT("BuildSelection_BuildType_StagedBuild", "Staged Build"), 2), MakeKnownBuildTypePattern(TEXT(".*ugs-?pcb-?(.*)"), EBuildType::EditorPreCompiledBinary, LOCTEXT("BuildSelection_BuildType_PreCompiledBinary", "Editor Pre-compiled Binary")), MakeKnownBuildTypePattern(TEXT(".*installed-?build-?(.*)"), EBuildType::EditorPreCompiledBinary, LOCTEXT("BuildSelection_BuildType_PreCompiledBinary", "Editor Pre-compiled Binary")) }
75 Если (IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get())
77   Вызывает DesktopPlatform->EnumerateEngineInstallations(EngineInstallations)
84 Объявляет — FString WorkspaceRoot;
85 Если (FParse::Value(FCommandLine::Get(), TEXT("-WorkspaceRoot"), WorkspaceRoot))
87   Вызывает WorkspaceRoot.TrimStartAndEndInline()
88   Вызывает WorkspaceRoot.TrimQuotesInline()
89   Вызывает FPaths::NormalizeDirectoryName(WorkspaceRoot)
90   Объявляет — bool bFoundExisting = false;
91   Перебор — for (const TPair<FString, FString>& EngineInstallation : EngineInstallations)
93     Если (FPaths::IsSamePath(WorkspaceRoot, EngineInstallation.Value))
95       Записывает в bFoundExisting значение true
96       Вызывает WriteSetting(TEXT("UserSelectedEngineInstallation"), EngineInstallation.Key)
97       Вызывает SetUserSelectedProjectDictionaryRoot(EngineInstallation.Value)
98       Выходит из ближайшего цикла или switch — break;
101   Если (!bFoundExisting)
103     Вызывает EngineInstallations.Add(FString(), WorkspaceRoot)
104     Вызывает WriteSetting(TEXT("UserSelectedEngineInstallation"), FString())
105     Вызывает SetUserSelectedProjectDictionaryRoot(WorkspaceRoot)
111 Объявляет — FString ProjectFile;
112 Если (FParse::Value(FCommandLine::Get(), TEXT("-ProjectFile"), ProjectFile))
114   Вызывает ProjectFile.TrimStartAndEndInline()
115   Вызывает ProjectFile.TrimQuotesInline()
116   Если (IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get())
118     Перебор — for (const TPair<FString, FString>& EngineInstallation : EngineInstallations)
120       Если (FPaths::IsUnderDirectory(ProjectFile, EngineInstallation.Value))
122         Вызывает WriteSetting(TEXT("UserSelectedEngineInstallation"), EngineInstallation.Key)
123         Вызывает SetUserSelectedProjectDictionaryRoot(EngineInstallation.Value)
124         Выходит из ближайшего цикла или switch — break;
128   Вызывает SetSelectedProject(MakeShared<FString>(FPaths::GetBaseFilename(ProjectFile).ToLower()))
131 Объявляет — FString UserSelectedEngineInstallation;
132 Если (ReadSetting(TEXT("UserSelectedEngineInstallation"), UserSelectedEngineInstallation))
134   Если (IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get())
136     Объявляет — FString UserSelectedRootDir;
137     Если (DesktopPlatform->GetEngineRootDirFromIdentifier(UserSelectedEngineInstallation, UserSelectedRootDir))
139       Вызывает SetUserSelectedProjectDictionaryRoot(UserSelectedRootDir)
144 Перебор — for (bool& bAppendBuildNameToDestination : bAppendBuildNameToDestinations)
146   Записывает в bAppendBuildNameToDestination значение false
149 Цикл — for (int32 BuildTypeIndex = 0; BuildTypeIndex < (int32)EBuildType::Count; ++BuildTypeIndex)
151   Вызывает ReadSetting(LexToString((EBuildType)BuildTypeIndex), TEXT("UserSelectedDestination"), UserSelectedDestinations[BuildTypeIndex])
152   Объявляет — FString AppendBuildNameToDestinationString;
153   Вызывает ReadSetting(LexToString((EBuildType)BuildTypeIndex), TEXT("UserSelectedAppendBuildNameToDestination"), AppendBuildNameToDestinationString)
154   Записывает в bAppendBuildNameToDestinations[BuildTypeIndex] значение FCString::ToBool(*AppendBuildNameToDestinationString)
155   Вызывает ReadSetting(LexToString((EBuildType)BuildTypeIndex), TEXT("UserSelectedIncludeFilter"), UserSelectedTransferFilters[BuildTypeIndex].IncludeFilter)
156   Вызывает ReadSetting(LexToString((EBuildType)BuildTypeIndex), TEXT("UserSelectedExcludeFilter"), UserSelectedTransferFilters[BuildTypeIndex].ExcludeFilter)
159 Если (const TPair<FString, FString>* EngineInstallation = EngineInstallations.FindArbitraryElement())
161   Вызывает SetFallbackProjectDictionaryRoot(EngineInstallation->Value)
164 Записывает в ZenServiceInstance значение InArgs._ZenServiceInstance
165 Записывает в BuildServiceInstance значение InArgs._BuildServiceInstance
166 Записывает в PreBuildTransfer значение InArgs._PreBuildTransfer
167 Записывает в PreOplogBuildTransfer значение InArgs._PreOplogBuildTransfer
168 Записывает в OnBuildTransferStarted значение InArgs._OnBuildTransferStarted
170 Записывает в BuildGroupSortByColumn значение FBuildGroupIds::ColCreated
171 Записывает в BuildGroupSortMode значение EColumnSortMode::Descending
173 Объявляет — FBuildVersion CurrentBuildVersion;
174 Если (FBuildVersion::TryRead(FBuildVersion::GetDefaultFileName(), CurrentBuildVersion))
176   Записывает в BranchName значение SanitizeBranch(CurrentBuildVersion.BranchName)
178   Записывает в EffectiveCompatibleChangelist значение CurrentBuildVersion.GetEffectiveCompatibleChangelist()
183 Если (FParse::Value(FCommandLine::Get(), TEXT("-Branch"), BranchName))
185   Записывает в BranchName значение SanitizeBranch(BranchName)
188 Если (BranchName.IsEmpty())
190   Вызывает ReadSetting(TEXT("Branch"), BranchName)
193 Объявляет — FString IncludePreflightsString;
194 Если (ReadSetting(TEXT("IncludePreflights"), IncludePreflightsString))
196   Записывает в bIncludePreflights значение FCString::ToBool(*IncludePreflightsString)
199 Если (TSharedPtr<UE::Zen::Build::FBuildServiceInstance> ServiceInstance = BuildServiceInstance.Get())
201   Вызывает ServiceInstance->OnRefreshNamespacesAndBucketsComplete().AddSPLambda(this, [this]() { ExecuteOnGameThread(UE_SOURCE_LOCATION, [this] { RebuildLists(); }); })
211 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(0, 0, 0, 0) [ GetGridPanel() ] ]
```

<a id="sym-1105867"></a>

## SBuildSelection::Construct::__anon117955110102

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 202 · function

```
SBuildSelection::Construct::__anon117955110102()
```

Лямбда AST · строки 202–208

```
201 Захват лямбды — [this]
203 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this] { RebuildLists(); })
```

<a id="sym-1105868"></a>

## SBuildSelection::Construct::__anon117955110102::__anon117955110202

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 205 · function

```
SBuildSelection::Construct::__anon117955110102::__anon117955110202
```

Лямбда AST · строки 205–207

```
204 Захват лямбды — [this]
206 Вызывает RebuildLists()
```

<a id="sym-1105869"></a>

## SBuildSelection::ActOnBuildArtifact

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 225 · function

```
void SBuildSelection::ActOnBuildArtifact(EBuildArtifactAction Action,const UE::Zen::Build::FBuildReference & BuildReference,bool bAllowRebuildLists)
```

AST · строки 225–285

```
227 Если (Action == EBuildArtifactAction::None)
229   Завершает вызов без значения
232 Объявляет — TArray<FStringView> BucketParts;
233 Вызывает UE::String::ParseTokens(BuildReference.Bucket, TCHAR('.'), [&BucketParts](FStringView BucketPart) { BucketParts.Add(BucketPart); })
240 Если (BucketParts.Num() < 3)
242   Завершает вызов без значения
245 Объявляет — bool bNeedListRebuild = false;
246 Если (!SelectedStream || *SelectedStream != BucketParts[2])
248   Вызывает SetSelectedStream(MakeShared<FString>(BucketParts[2]))
249   Записывает в bNeedListRebuild значение true
251 Если (!SelectedProject || *SelectedProject != BucketParts[0])
253   Вызывает SetSelectedProject(MakeShared<FString>(BucketParts[0]))
254   Записывает в bNeedListRebuild значение true
256 Если (!SelectedBuildType || *SelectedBuildType != BucketParts[1])
258   Вызывает SetSelectedBuildType(MakeShared<FString>(BucketParts[1]))
259   Записывает в bNeedListRebuild значение true
263 Объявляет — FWriteScopeLock WriteLock(TargetedBuildIdLock);
264 Записывает в TargetedBuildIdAction значение Action
265 Записывает в TargetedBuildId значение BuildReference.BuildId
268 Если (bAllowRebuildLists && bNeedListRebuild)
270   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this] { RebuildLists(); })
276 Иначе
278   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this] { EnforceTargetedBuildActionOnGroup(); RefreshPresentedBuildGroups(); })
```

<a id="sym-1105870"></a>

## SBuildSelection::ActOnBuildArtifact::__anon117955110302

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 236 · function

```
SBuildSelection::ActOnBuildArtifact::__anon117955110302(FStringView BucketPart)
```

Лямбда AST · строки 236–238

```
235 Захват лямбды — [&BucketParts]
237 Вызывает BucketParts.Add(BucketPart)
```

<a id="sym-1105871"></a>

## SBuildSelection::ActOnBuildArtifact::__anon117955110402

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 272 · function

```
SBuildSelection::ActOnBuildArtifact::__anon117955110402
```

Лямбда AST · строки 272–274

```
271 Захват лямбды — [this]
273 Вызывает RebuildLists()
```

<a id="sym-1105872"></a>

## SBuildSelection::ActOnBuildArtifact::__anon117955110502

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 280 · function

```
SBuildSelection::ActOnBuildArtifact::__anon117955110502
```

Лямбда AST · строки 280–283

```
279 Захват лямбды — [this]
281 Вызывает EnforceTargetedBuildActionOnGroup()
282 Вызывает RefreshPresentedBuildGroups()
```

<a id="sym-1105873"></a>

## SBuildSelection::EnforceTargetedBuildActionOnGroup

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 287 · function

```
void SBuildSelection::EnforceTargetedBuildActionOnGroup()
```

AST · строки 287–322

```
289 Объявляет — using namespace UE::BuildSelection::Internal;
291 Объявляет — EBuildArtifactAction Action;
292 Объявляет — FCbObjectId BuildId;
294 Объявляет — FReadScopeLock ReadLock(TargetedBuildIdLock);
295 Записывает в Action значение TargetedBuildIdAction
296 Записывает в BuildId значение TargetedBuildId
299 Если (Action == EBuildArtifactAction::None)
301   Завершает вызов без значения
304 Перебор — for (FBuildSelectionBuildGroupPtr BuildGroup : BuildGroups)
306   Перебор — for (const TPair<FString, FArtifact>& NamedArtifact : BuildGroup->NamedArtifacts)
308     Если (NamedArtifact.Value.BuildRecord.BuildId == BuildId)
310       Вызывает BuildGroupListView->ClearSelection()
311       Вызывает BuildGroupListView->SetItemSelection(BuildGroup, true)
312       Вызывает BuildGroupListView->RequestScrollIntoView(BuildGroup)
314       Если (Action == EBuildArtifactAction::HighlightAndDownload)
316         Вызывает DownloadItem(*BuildGroup, NamedArtifact.Key, NamedArtifact.Value)
318       Завершает вызов без значения
```

<a id="sym-1105874"></a>

## SBuildSelection::GetSelectedBuildType

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 324 · function

```
SBuildSelection::EBuildType SBuildSelection::GetSelectedBuildType() const
```

AST · строки 324–339

```
326 Если (!SelectedBuildType)
328   Возвращает EBuildType::Unknown
330 Перебор — for (const TPair<FRegexPattern, FKnownBuildType>& KnownBuildTypeItem : KnownBuildTypePatterns)
332   Объявляет — FRegexMatcher Matcher(KnownBuildTypeItem.Key, *SelectedBuildType);
333   Если (Matcher.FindNext())
335     Возвращает KnownBuildTypeItem.Value.Type
338 Возвращает EBuildType::Unknown
```

<a id="sym-1105875"></a>

## SBuildSelection::RebuildLists

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 341 · function

```
void SBuildSelection::RebuildLists()
```

AST · строки 341–622

```
343 Объявляет — using namespace UE::Zen::Build;
344 Объявляет — using namespace UE::BuildSelection::Internal;
346 Вызывает BuildListRefreshesInProgress.fetch_add(1)
347 Вызывает StreamList.Empty()
348 Вызывает ProjectList.Empty()
349 Вызывает BuildTypeList.Empty()
350 Вызывает PlatformList.Empty()
352 Объявляет — TArray<FString> Namespaces;
353 Объявляет — TMultiMap<FString, FString> NamespacesAndBuckets;
355 Если (TSharedPtr<FBuildServiceInstance> ServiceInstance = BuildServiceInstance.Get())
357   Объявляет — TArray<FString> Projects;
358   Объявляет — TArray<FString> Streams;
359   Объявляет — TArray<FString> BuildTypes;
360   Объявляет — TArray<FString> Platforms;
361   Записывает в NamespacesAndBuckets значение ServiceInstance->GetNamespacesAndBuckets()
363   Объявляет — auto StringToSegmentViews = [](const FString& Str, TArray<FStringView>& OutViews) { FStringView WorkingStringView(Str); int32 CurrentIndex = 0; while (WorkingStringView.FindChar(TCHAR('.'), CurrentIndex)) { if (CurrentIndex != 0) { OutViews.Add(WorkingStringView.Left(CurrentIndex)); } WorkingStringView.RightChopInline(CurrentIndex + 1); } if (!WorkingStringView.IsEmpty()) { OutViews.Add(WorkingStringView); } };
381   Вызывает NamespacesAndBuckets.GetKeys(Namespaces)
383   Объявляет — auto ConvertToSharedPtrs = [](TArray<FString>& Strings, TArray<TSharedPtr<FString>>& SharedStrings) { Strings.StableSort(); for (FString& String : Strings) { SharedStrings.Add(MakeShared<FString>(MoveTemp(String))); } };
392   Объявляет — const uint32 SegmentIndexProject = 0;
393   Объявляет — const uint32 SegmentIndexBuildType = 1;
394   Объявляет — const uint32 SegmentIndexStream = 2;
395   Объявляет — const uint32 SegmentIndexPlatform = 3;
396   Объявляет — const uint32 SegmentIndexNum = 4;
399   Объявляет — int32 DefaultStreamIndex = 0;
400   Объявляет — TMultiMap<FStringView, TArray<FStringView>> NamespacesToBucketSegmentViews;
401   Перебор — for (const TPair<FString, FString>& NamespaceAndBucket : NamespacesAndBuckets)
403     Объявляет — TArray<FStringView>& BucketSegmentViews = NamespacesToBucketSegmentViews.Add(NamespaceAndBucket.Key);
404     Вызывает StringToSegmentViews(NamespaceAndBucket.Value, BucketSegmentViews)
406     Если (BucketSegmentViews.Num() == SegmentIndexNum)
408       Объявляет — int32 CurrentIndex = Streams.AddUnique(FString(BucketSegmentViews[SegmentIndexStream]));
409       Если (!BranchName.IsEmpty() && (Streams[CurrentIndex] == BranchName))
411         Записывает в DefaultStreamIndex значение CurrentIndex
415   Объявляет — FString DefaultStreamValue = Streams.Num() > 0 ? Streams[DefaultStreamIndex] : TEXT("");
416   Вызывает ConvertToSharedPtrs(Streams, StreamList)
418   Объявляет — const TSharedPtr<FString>* DefaultStreamListItem = StreamList.FindByPredicate([&DefaultStreamValue](const TSharedPtr<FString>& Item) { return *Item == DefaultStreamValue; });
422   Если (!SelectedStream && DefaultStreamListItem)
424     Вызывает SetSelectedStream(*DefaultStreamListItem)
426   Вызывает ConformSelection(SelectedStream, StreamList)
429   Перебор — for (const TPair<FStringView, TArray<FStringView>>& NamespaceToBucketSegmentViews : NamespacesToBucketSegmentViews)
431     Объявляет — const TArray<FStringView>& BucketSegmentViews = NamespaceToBucketSegmentViews.Value;
432     Если (BucketSegmentViews.Num() == SegmentIndexNum)
434       Если (BucketSegmentViews[SegmentIndexStream] != (SelectedStream ? *SelectedStream : Streams[0]))
436         Переходит к следующей итерации — continue;
439       Вызывает Projects.AddUnique(FString(BucketSegmentViews[SegmentIndexProject]))
443   Если (!SelectedProject)
445     Если (FString PastProject; ReadSetting(TEXT("Project"), PastProject))
447       Записывает в SelectedProject значение MakeShared<FString>(MoveTemp(PastProject))
450   Вызывает ConvertToSharedPtrs(Projects, ProjectList)
451   Вызывает ConformSelection(SelectedProject, ProjectList)
454   Перебор — for (const TPair<FStringView, TArray<FStringView>>& NamespaceToBucketSegmentViews : NamespacesToBucketSegmentViews)
456     Объявляет — const TArray<FStringView>& BucketSegmentViews = NamespaceToBucketSegmentViews.Value;
457     Если (BucketSegmentViews.Num() == SegmentIndexNum)
459       Если (BucketSegmentViews[SegmentIndexStream] != (SelectedStream ? *SelectedStream : Streams[0]))
461         Переходит к следующей итерации — continue;
464       Если (BucketSegmentViews[SegmentIndexProject] != (SelectedProject ? *SelectedProject : Projects[0]))
466         Переходит к следующей итерации — continue;
469       Вызывает BuildTypes.AddUnique(FString(BucketSegmentViews[SegmentIndexBuildType]))
473   Если (!SelectedBuildType)
475     Если (FString PastBuildType; ReadSetting(TEXT("BuildType"), PastBuildType))
477       Записывает в SelectedBuildType значение MakeShared<FString>(MoveTemp(PastBuildType))
480   Вызывает ConvertToSharedPtrs(BuildTypes, BuildTypeList)
481   Объявляет — TArray<TSharedPtr<FString>> BuildTypeListSortedByDefaultPreference = BuildTypeList;
482   Вызывает BuildTypeListSortedByDefaultPreference.StableSort([this] (const TSharedPtr<FString>& A, const TSharedPtr<FString>& B) { int ASelectionOrdering = ConvertBuildTypeToDefaultSelectionOrdering(*A); int BSelectionOrdering = ConvertBuildTypeToDefaultSelectionOrdering(*B); if (ASelectionOrdering != BSelectionOrdering) { return ASelectionOrdering >= BSelectionOrdering; } return *A < *B; })
494   Вызывает ConformSelection(SelectedBuildType, BuildTypeListSortedByDefaultPreference)
497   Перебор — for (const TPair<FStringView, TArray<FStringView>>& NamespaceToBucketSegmentViews : NamespacesToBucketSegmentViews)
499     Объявляет — const TArray<FStringView>& BucketSegmentViews = NamespaceToBucketSegmentViews.Value;
500     Если (BucketSegmentViews.Num() == SegmentIndexNum)
502       Если (BucketSegmentViews[SegmentIndexStream] != (SelectedStream ? *SelectedStream : Streams[0]))
504         Переходит к следующей итерации — continue;
507       Если (BucketSegmentViews[SegmentIndexProject] != (SelectedProject ? *SelectedProject : Projects[0]))
509         Переходит к следующей итерации — continue;
512       Если (BucketSegmentViews[SegmentIndexBuildType] != (SelectedBuildType ? *SelectedBuildType : BuildTypes[0]))
514         Переходит к следующей итерации — continue;
517       Вызывает Platforms.AddUnique(FString(BucketSegmentViews[SegmentIndexPlatform]))
520   Вызывает ConvertToSharedPtrs(Platforms, PlatformList)
523 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this] { StreamWidget->RefreshOptions(); StreamWidget->SetSelectedItem(SelectedStream); ProjectWidget->RefreshOptions(); ProjectWidget->SetSelectedItem(SelectedProject); BuildTypeWidget->RefreshOptions(); BuildTypeWidget->SetSelectedItem(SelectedBuildType); RegenerateActivePlatformFilters(); })
535 Если (TSharedPtr<FBuildServiceInstance> ServiceInstance = BuildServiceInstance.Get())
537   Вызывает BuildGroups.Empty()
538   Вызывает PresentedBuildGroups.Reset()
540   Если (NamespacesAndBuckets.IsEmpty() || !SelectedProject || !SelectedBuildType || !SelectedStream)
542     Вызывает BuildListRefreshesInProgress.fetch_sub(1)
543     Завершает вызов без значения
546   Объявляет — FString BucketRegex = FString::Printf(TEXT("%s\\.%s\\.%s\\..*"), **SelectedProject, **SelectedBuildType, **SelectedStream);
547   Объявляет — FString BucketPrefix = FString::Printf(TEXT("%s.%s.%s."), **SelectedProject, **SelectedBuildType, **SelectedStream);
549   Объявляет — TArray<FString> NamespacesToQuery;
551   Перебор — for (const FString& Namespace : Namespaces)
553     Объявляет — TArray<FString> BucketsInNamespace;
554     Вызывает NamespacesAndBuckets.MultiFind(Namespace, BucketsInNamespace)
555     Перебор — for (const FString& Bucket : BucketsInNamespace)
557       Если (Bucket.StartsWith(BucketPrefix))
559         Вызывает NamespacesToQuery.Add(Namespace)
560         Выходит из ближайшего цикла или switch — break;
565   Объявляет — TSharedPtr<FListBuildsState> PendingQueryState = MakeShared<FListBuildsState>();
566   Записывает в PendingQueryState->PendingQueries значение NamespacesToQuery.Num()
567   Вызывает PendingQueryState->QueryState.SetNum(NamespacesToQuery.Num())
568   Объявляет — uint32 QueryIndex = 0;
570   Операция — ++BuildRefreshGeneration
572   Перебор — for (const FString& Namespace : NamespacesToQuery)
574     Вызывает ServiceInstance->ListBuildsAcrossBuckets(Namespace, BucketRegex, FCbObject(), [this, QueryIndex, Namespace = FString(Namespace), ExpectedBuildRefreshGeneration = BuildRefreshGeneration.load(), PendingQueryState] (TArray<FBuildServiceInstance::FBuildRecord>&& Results) mutable { FBuildState& NewBuildState = PendingQueryState->QueryState[QueryIndex]; NewBuildState.Namespace = MoveTemp(Namespace); NewBuildState.Results = MoveTemp(Results); if (--PendingQueryState->PendingQueries == 0) { // All queries complete if (ExpectedBuildRefreshGeneration == BuildRefreshGeneration) { // Expected generation is the current generation RegenerateBuildGroups(*PendingQueryState); ExecuteOnGameThread(UE_SOURCE_LOCATION, [this] { EnforceTargetedBuildActionOnGroup(); PostViewFilterChange(); BuildListRefreshesInProgress.fetch_sub(1); }); } else { // Expected generation is not the current generation ExecuteOnGameThread(UE_SOURCE_LOCATION, [this] { BuildListRefreshesInProgress.fetch_sub(1); }); } } })
610     Операция — ++QueryIndex
613   Если (NamespacesToQuery.IsEmpty())
615     Вызывает BuildListRefreshesInProgress.fetch_sub(1)
618 Иначе
620   Вызывает BuildListRefreshesInProgress.fetch_sub(1)
```

<a id="sym-1105876"></a>

## SBuildSelection::RebuildLists::__anon117955110602

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 364 · function

```
SBuildSelection::RebuildLists::__anon117955110602(const FString& Str, TArray<FStringView>& OutViews)
```

Лямбда AST · строки 364–379

```
363 Захват лямбды — []
365 Объявляет — FStringView WorkingStringView(Str);
366 Объявляет — int32 CurrentIndex = 0;
367 Цикл с условием — while (WorkingStringView.FindChar(TCHAR('.'), CurrentIndex))
369   Если (CurrentIndex != 0)
371     Вызывает OutViews.Add(WorkingStringView.Left(CurrentIndex))
373   Вызывает WorkingStringView.RightChopInline(CurrentIndex + 1)
375 Если (!WorkingStringView.IsEmpty())
377   Вызывает OutViews.Add(WorkingStringView)
```

<a id="sym-1105877"></a>

## SBuildSelection::RebuildLists::__anon117955110702

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 384 · function

```
SBuildSelection::RebuildLists::__anon117955110702(TArray<FString>& Strings, TArray<TSharedPtr<FString>>& SharedStrings)
```

Лямбда AST · строки 384–390

```
383 Захват лямбды — []
385 Вызывает Strings.StableSort()
386 Перебор — for (FString& String : Strings)
388   Вызывает SharedStrings.Add(MakeShared<FString>(MoveTemp(String)))
```

<a id="sym-1105878"></a>

## SBuildSelection::RebuildLists::__anon117955110802

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 419 · function

```
SBuildSelection::RebuildLists::__anon117955110802(const TSharedPtr<FString>& Item)
```

Лямбда AST · строки 419–421

```
418 Захват лямбды — [&DefaultStreamValue]
420 Возвращает *Item == DefaultStreamValue
```

<a id="sym-1105879"></a>

## SBuildSelection::RebuildLists::__anon117955110902

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 483 · function

```
SBuildSelection::RebuildLists::__anon117955110902(const TSharedPtr<FString>& A, const TSharedPtr<FString>& B)
```

Лямбда AST · строки 483–493

```
482 Захват лямбды — [this]
484 Объявляет — int ASelectionOrdering = ConvertBuildTypeToDefaultSelectionOrdering(*A);
485 Объявляет — int BSelectionOrdering = ConvertBuildTypeToDefaultSelectionOrdering(*B);
487 Если (ASelectionOrdering != BSelectionOrdering)
489   Возвращает ASelectionOrdering >= BSelectionOrdering
492 Возвращает *A < *B
```

<a id="sym-1105880"></a>

## SBuildSelection::RebuildLists::__anon117955110a02

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 525 · function

```
SBuildSelection::RebuildLists::__anon117955110a02
```

Лямбда AST · строки 525–533

```
524 Захват лямбды — [this]
526 Вызывает StreamWidget->RefreshOptions()
527 Вызывает StreamWidget->SetSelectedItem(SelectedStream)
528 Вызывает ProjectWidget->RefreshOptions()
529 Вызывает ProjectWidget->SetSelectedItem(SelectedProject)
530 Вызывает BuildTypeWidget->RefreshOptions()
531 Вызывает BuildTypeWidget->SetSelectedItem(SelectedBuildType)
532 Вызывает RegenerateActivePlatformFilters()
```

<a id="sym-1105881"></a>

## SBuildSelection::RebuildLists::__anon117955110b02

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 578 · function

```
SBuildSelection::RebuildLists::__anon117955110b02(TArray<FBuildServiceInstance::FBuildRecord>&& Results)
```

Лямбда AST · строки 578–609

```
575 Захват лямбды — [this, QueryIndex, Namespace = FString(Namespace), ExpectedBuildRefreshGeneration = BuildRefreshGeneration.load(), PendingQueryState]
579 Объявляет — FBuildState& NewBuildState = PendingQueryState->QueryState[QueryIndex];
580 Записывает в NewBuildState.Namespace значение MoveTemp(Namespace)
581 Записывает в NewBuildState.Results значение MoveTemp(Results)
583 Если (--PendingQueryState->PendingQueries == 0)
586   Если (ExpectedBuildRefreshGeneration == BuildRefreshGeneration)
589     Вызывает RegenerateBuildGroups(*PendingQueryState)
591     Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this] { EnforceTargetedBuildActionOnGroup(); PostViewFilterChange(); BuildListRefreshesInProgress.fetch_sub(1); })
599   Иначе
602     Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this] { BuildListRefreshesInProgress.fetch_sub(1); })
```

<a id="sym-1105882"></a>

## SBuildSelection::RebuildLists::__anon117955110b02::__anon117955110c02

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 593 · function

```
SBuildSelection::RebuildLists::__anon117955110b02::__anon117955110c02
```

Лямбда AST · строки 593–597

```
592 Захват лямбды — [this]
594 Вызывает EnforceTargetedBuildActionOnGroup()
595 Вызывает PostViewFilterChange()
596 Вызывает BuildListRefreshesInProgress.fetch_sub(1)
```

<a id="sym-1105883"></a>

## SBuildSelection::RebuildLists::__anon117955110b02::__anon117955110d02

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 604 · function

```
SBuildSelection::RebuildLists::__anon117955110b02::__anon117955110d02
```

Лямбда AST · строки 604–606

```
603 Захват лямбды — [this]
605 Вызывает BuildListRefreshesInProgress.fetch_sub(1)
```

<a id="sym-1105884"></a>

## SBuildSelection::RegenerateBuildGroups

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 624 · function

```
void SBuildSelection::RegenerateBuildGroups(UE::Zen::Build::FListBuildsState & ListBuildsState)
```

AST · строки 624–797

```
626 Объявляет — using namespace UE::Zen::Build;
627 Объявляет — using namespace UE::BuildSelection::Internal;
629 Вызывает BuildGroups.Empty()
630 Вызывает PresentedBuildGroups.Reset()
631 Объявляет — TMultiMap<FString, FString> ArtifactNameMap;
632 Объявляет — TSet<FString> ArtifactConfigurationSet;
633 Объявляет — bool bHasNoneArtifactConfiguration = false;
635 Объявляет — auto MakeGroupKey = [](const FString& Namespace, const FString& CommitIdentifier, const FBuildServiceInstance::FBuildRecord& BuildRecord) { if (FCbFieldView BuildGroupField = BuildRecord.Metadata.FindIgnoreCase("buildgroup"); BuildGroupField.HasValue() && !BuildGroupField.HasError()) { return FString(WriteToString<64>(Namespace, ".", BuildGroupField.AsString())); } if (FCbFieldView NameField = BuildRecord.Metadata.FindIgnoreCase("name"); NameField.HasValue() && !NameField.HasError()) { FString CandidateKeyName = FString(WriteToString<64>(Namespace, ".", NameField.AsString())); // TODO: This name manipulation needs to be removed when the metadata is more consistent. int32 CLIndex = CandidateKeyName.Find(TEXT("-CL-"), ESearchCase::IgnoreCase, ESearchDir::FromEnd); if (CLIndex != INDEX_NONE) { int32 DashIndex = CandidateKeyName.Find(TEXT("-"), ESearchCase::IgnoreCase, ESearchDir::FromStart, CLIndex + 4); if (DashIndex != INDEX_NONE) { CandidateKeyName.LeftInline(DashIndex); } else { int32 DotIndex = CandidateKeyName.Find(TEXT("."), ESearchCase::IgnoreCase, ESearchDir::FromStart, CLIndex + 4); if (DotIndex != INDEX_NONE) { CandidateKeyName.LeftInline(DotIndex); } } } return CandidateKeyName; } if (!CommitIdentifier.IsEmpty()) { return FString(WriteToString<64>(Namespace, ".", CommitIdentifier)); } return FString(WriteToString<64>(BuildRecord.BuildId)); };
671 Объявляет — TMap<FString, TSharedPtr<FBuildGroup>> KeyedGroups;
672 Перебор — for (FBuildState& BuildState : ListBuildsState.QueryState)
674   Перебор — for (FBuildServiceInstance::FBuildRecord& BuildRecord : BuildState.Results)
676     Объявляет — FString CommitIdentifier = BuildRecord.GetCommitIdentifier();
678     Объявляет — FString GroupKey = MakeGroupKey(BuildState.Namespace, CommitIdentifier, BuildRecord);
679     Объявляет — TSharedPtr<FBuildGroup>& BuildGroup = KeyedGroups.FindOrAdd(GroupKey);
680     Если (!BuildGroup)
682       Записывает в BuildGroup значение MakeShared<FBuildGroup>()
685     Объявляет — FString ArtifactName;
686     Если (FCbFieldView NameView = BuildRecord.Metadata.FindIgnoreCase("name"); NameView.HasValue() && !NameView.HasError())
688       Записывает в ArtifactName значение FUTF8ToTCHAR(NameView.AsString())
691       Объявляет — int32 TruncationIndex;
692       Объявляет — int32 CLIndex = ArtifactName.Find(TEXT("-CL-"), ESearchCase::IgnoreCase, ESearchDir::FromEnd);
693       Если (CLIndex != INDEX_NONE)
695         Вызывает ArtifactName.RightChopInline(CLIndex + 4)
696         Если (ArtifactName.FindChar(TCHAR('-'), TruncationIndex))
698           Вызывает ArtifactName.RightChopInline(TruncationIndex + 1)
701       Если (ArtifactName.FindLastChar(TCHAR('.'), TruncationIndex))
703         Вызывает ArtifactName.RightChopInline(TruncationIndex + 1)
707     Объявляет — FString Configuration;
708     Если (FCbFieldView ConfigurationField = BuildRecord.Metadata.FindIgnoreCase("Configuration"); ConfigurationField.HasValue() && !ConfigurationField.HasError())
710       Записывает в Configuration значение FUTF8ToTCHAR(ConfigurationField.AsString())
713     Если (BuildGroup->DisplayName.IsEmpty())
715       Объявляет — FString Job;
716       Если (FCbFieldView JobField = BuildRecord.Metadata.FindIgnoreCase("job"); JobField.HasValue() && !JobField.HasError())
718         Записывает в Job значение FUTF8ToTCHAR(JobField.AsString())
721       Объявляет — FString Category;
722       Если (FCbFieldView TemplateIdField = BuildRecord.Metadata.FindIgnoreCase("hordeTemplateId"); TemplateIdField.HasValue() && !TemplateIdField.HasError())
724         Записывает в Category значение FUTF8ToTCHAR(TemplateIdField.AsString())
727       Объявляет — bool bIsPreflight = false;
728       Если (FCbFieldView IsPreflightField = BuildRecord.Metadata.FindIgnoreCase("ispreflight"); IsPreflightField.HasValue() && !IsPreflightField.HasError())
730         Объявляет — FString IsPreflightString;
731         Записывает в IsPreflightString значение FUTF8ToTCHAR(IsPreflightField.AsString())
732         Записывает в bIsPreflight значение IsPreflightString.ToBool()
735       Объявляет — FDateTime CreatedAt;
736       Если (FCbFieldView CreatedAtField = BuildRecord.Metadata.FindIgnoreCase("createdAt"); CreatedAtField.HasValue() && !CreatedAtField.HasError())
738         Если (CreatedAtField.IsString())
740           Вызывает FDateTime::ParseIso8601(FUTF8ToTCHAR(CreatedAtField.AsString()).Get(), CreatedAt)
742         Иначе
742           Если (CreatedAtField.IsDateTime())
744             Записывает в CreatedAt значение CreatedAtField.AsDateTime()
748       Объявляет — FString ItemName;
749       Объявляет — FCbFieldView GroupNameView = BuildRecord.Metadata.FindIgnoreCase("buildgroup");
750       Если (!GroupNameView.HasValue())
752         Записывает в GroupNameView значение BuildRecord.Metadata.FindIgnoreCase("name")
754       Если (FCbFieldView NameView = GroupNameView; NameView.HasValue() && !NameView.HasError())
757         Записывает в ItemName значение FUTF8ToTCHAR(NameView.AsString())
759       Иначе
761         Записывает в ItemName значение *WriteToString<64>(BuildRecord.BuildId)
764       Записывает в BuildGroup->Namespace значение BuildState.Namespace
765       Записывает в BuildGroup->DisplayName значение ItemName
766       Записывает в BuildGroup->CommitIdentifier значение CommitIdentifier
767       Записывает в BuildGroup->Category значение Category
768       Записывает в BuildGroup->CreatedAt значение CreatedAt
769       Записывает в BuildGroup->Job значение Job
770       Записывает в BuildGroup->bIsPreflight значение bIsPreflight
773     Объявляет — TSet<FName> AllConfigurationNames;
774     Если (Configuration.IsEmpty())
776       Записывает в bHasNoneArtifactConfiguration значение true
777       Вызывает ArtifactNameMap.EmplaceUnique(TEXT("None"), ArtifactName)
779     Иначе
781       Объявляет — TArray<FString> AllConfigurations;
782       Вызывает Configuration.ParseIntoArrayWS(AllConfigurations, TEXT("+"))
783       Перебор — for (const FString& IndividualConfiguration : AllConfigurations)
785         Вызывает AllConfigurationNames.Add(FName(IndividualConfiguration))
786         Вызывает ArtifactConfigurationSet.Add(IndividualConfiguration)
787         Вызывает ArtifactNameMap.EmplaceUnique(IndividualConfiguration, ArtifactName)
790     Вызывает BuildGroup->NamedArtifacts.FindOrAdd(ArtifactName, { MoveTemp(AllConfigurationNames), MoveTemp(BuildRecord) })
794 Вызывает BuildArtifactSelection->SetAvailableConfigurations(MoveTemp(ArtifactConfigurationSet), MoveTemp(ArtifactNameMap))
795 Вызывает KeyedGroups.GenerateValueArray(BuildGroups)
796 Вызывает RefreshPresentedBuildGroups()
```

<a id="sym-1105885"></a>

## SBuildSelection::RegenerateBuildGroups::__anon117955110e02

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 636 · function

```
SBuildSelection::RegenerateBuildGroups::__anon117955110e02(const FString& Namespace, const FString& CommitIdentifier, const FBuildServiceInstance::FBuildRecord& BuildRecord)
```

Лямбда AST · строки 636–669

```
635 Захват лямбды — []
637 Если (FCbFieldView BuildGroupField = BuildRecord.Metadata.FindIgnoreCase("buildgroup"); BuildGroupField.HasValue() && !BuildGroupField.HasError())
639   Возвращает FString(WriteToString<64>(Namespace, ".", BuildGroupField.AsString()))
641 Если (FCbFieldView NameField = BuildRecord.Metadata.FindIgnoreCase("name"); NameField.HasValue() && !NameField.HasError())
643   Объявляет — FString CandidateKeyName = FString(WriteToString<64>(Namespace, ".", NameField.AsString()));
645   Объявляет — int32 CLIndex = CandidateKeyName.Find(TEXT("-CL-"), ESearchCase::IgnoreCase, ESearchDir::FromEnd);
646   Если (CLIndex != INDEX_NONE)
648     Объявляет — int32 DashIndex = CandidateKeyName.Find(TEXT("-"), ESearchCase::IgnoreCase, ESearchDir::FromStart, CLIndex + 4);
649     Если (DashIndex != INDEX_NONE)
651       Вызывает CandidateKeyName.LeftInline(DashIndex)
653     Иначе
655       Объявляет — int32 DotIndex = CandidateKeyName.Find(TEXT("."), ESearchCase::IgnoreCase, ESearchDir::FromStart, CLIndex + 4);
656       Если (DotIndex != INDEX_NONE)
658         Вызывает CandidateKeyName.LeftInline(DotIndex)
662   Возвращает CandidateKeyName
664 Если (!CommitIdentifier.IsEmpty())
666   Возвращает FString(WriteToString<64>(Namespace, ".", CommitIdentifier))
668 Возвращает FString(WriteToString<64>(BuildRecord.BuildId))
```

<a id="sym-1105886"></a>

## SBuildSelection::RefreshPresentedBuildGroups

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 799 · function

```
void SBuildSelection::RefreshPresentedBuildGroups()
```

AST · строки 799–872

```
801 Объявляет — using namespace UE::BuildSelection::Internal;
803 Вызывает PresentedBuildGroups.Reset()
804 Перебор — for (TSharedPtr<FBuildGroup> BuildGroup : BuildGroups)
806   Если (DoesPassAllViewFilters(BuildGroup))
808     Вызывает PresentedBuildGroups.Add(BuildGroup)
812 Если (BuildGroupSortMode == EColumnSortMode::None)
814   Завершает вызов без значения
818 Если (BuildGroupSortMode == EColumnSortMode::Ascending)
820   Если (BuildGroupSortByColumn == FBuildGroupIds::ColName)
822     Вызывает PresentedBuildGroups.Sort([this](const TSharedPtr<FBuildGroup>& A, const TSharedPtr<FBuildGroup>& B) { return (A->DisplayName < B->DisplayName); })
826   Иначе
826     Если (BuildGroupSortByColumn == FBuildGroupIds::ColCommit)
828       Вызывает PresentedBuildGroups.Sort([this](const TSharedPtr<FBuildGroup>& A, const TSharedPtr<FBuildGroup>& B) { return (A->CommitIdentifier < B->CommitIdentifier); })
832     Иначе
832       Если (BuildGroupSortByColumn == FBuildGroupIds::ColCategory)
834         Вызывает PresentedBuildGroups.Sort([this](const TSharedPtr<FBuildGroup>& A, const TSharedPtr<FBuildGroup>& B) { return (A->Category < B->Category); })
838       Иначе
838         Если (BuildGroupSortByColumn == FBuildGroupIds::ColCreated)
840           Вызывает PresentedBuildGroups.Sort([this](const TSharedPtr<FBuildGroup>& A, const TSharedPtr<FBuildGroup>& B) { return (A->CreatedAt < B->CreatedAt); })
845 Иначе
847   Если (BuildGroupSortByColumn == FBuildGroupIds::ColName)
849     Вызывает PresentedBuildGroups.Sort([this](const TSharedPtr<FBuildGroup>& A, const TSharedPtr<FBuildGroup>& B) { return (B->DisplayName < A->DisplayName); })
853   Иначе
853     Если (BuildGroupSortByColumn == FBuildGroupIds::ColCommit)
855       Вызывает PresentedBuildGroups.Sort([this](const TSharedPtr<FBuildGroup>& A, const TSharedPtr<FBuildGroup>& B) { return (B->CommitIdentifier < A->CommitIdentifier); })
859     Иначе
859       Если (BuildGroupSortByColumn == FBuildGroupIds::ColCategory)
861         Вызывает PresentedBuildGroups.Sort([this](const TSharedPtr<FBuildGroup>& A, const TSharedPtr<FBuildGroup>& B) { return (B->Category < A->Category); })
865       Иначе
865         Если (BuildGroupSortByColumn == FBuildGroupIds::ColCreated)
867           Вызывает PresentedBuildGroups.Sort([this](const TSharedPtr<FBuildGroup>& A, const TSharedPtr<FBuildGroup>& B) { return (B->CreatedAt < A->CreatedAt); })
```

<a id="sym-1105887"></a>

## SBuildSelection::RefreshPresentedBuildGroups::__anon117955110f02

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 822 · function

```
SBuildSelection::RefreshPresentedBuildGroups::__anon117955110f02(const TSharedPtr<FBuildGroup>& A, const TSharedPtr<FBuildGroup>& B)
```

Лямбда AST · строки 822–824

```
822 Захват лямбды — [this]
823 Возвращает (A->DisplayName < B->DisplayName)
```

<a id="sym-1105888"></a>

## SBuildSelection::RefreshPresentedBuildGroups::__anon117955111002

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 828 · function

```
SBuildSelection::RefreshPresentedBuildGroups::__anon117955111002(const TSharedPtr<FBuildGroup>& A, const TSharedPtr<FBuildGroup>& B)
```

Лямбда AST · строки 828–830

```
828 Захват лямбды — [this]
829 Возвращает (A->CommitIdentifier < B->CommitIdentifier)
```

<a id="sym-1105889"></a>

## SBuildSelection::RefreshPresentedBuildGroups::__anon117955111102

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 834 · function

```
SBuildSelection::RefreshPresentedBuildGroups::__anon117955111102(const TSharedPtr<FBuildGroup>& A, const TSharedPtr<FBuildGroup>& B)
```

Лямбда AST · строки 834–836

```
834 Захват лямбды — [this]
835 Возвращает (A->Category < B->Category)
```

<a id="sym-1105890"></a>

## SBuildSelection::RefreshPresentedBuildGroups::__anon117955111202

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 840 · function

```
SBuildSelection::RefreshPresentedBuildGroups::__anon117955111202(const TSharedPtr<FBuildGroup>& A, const TSharedPtr<FBuildGroup>& B)
```

Лямбда AST · строки 840–842

```
840 Захват лямбды — [this]
841 Возвращает (A->CreatedAt < B->CreatedAt)
```

<a id="sym-1105891"></a>

## SBuildSelection::RefreshPresentedBuildGroups::__anon117955111302

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 849 · function

```
SBuildSelection::RefreshPresentedBuildGroups::__anon117955111302(const TSharedPtr<FBuildGroup>& A, const TSharedPtr<FBuildGroup>& B)
```

Лямбда AST · строки 849–851

```
849 Захват лямбды — [this]
850 Возвращает (B->DisplayName < A->DisplayName)
```

<a id="sym-1105892"></a>

## SBuildSelection::RefreshPresentedBuildGroups::__anon117955111402

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 855 · function

```
SBuildSelection::RefreshPresentedBuildGroups::__anon117955111402(const TSharedPtr<FBuildGroup>& A, const TSharedPtr<FBuildGroup>& B)
```

Лямбда AST · строки 855–857

```
855 Захват лямбды — [this]
856 Возвращает (B->CommitIdentifier < A->CommitIdentifier)
```

<a id="sym-1105893"></a>

## SBuildSelection::RefreshPresentedBuildGroups::__anon117955111502

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 861 · function

```
SBuildSelection::RefreshPresentedBuildGroups::__anon117955111502(const TSharedPtr<FBuildGroup>& A, const TSharedPtr<FBuildGroup>& B)
```

Лямбда AST · строки 861–863

```
861 Захват лямбды — [this]
862 Возвращает (B->Category < A->Category)
```

<a id="sym-1105894"></a>

## SBuildSelection::RefreshPresentedBuildGroups::__anon117955111602

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 867 · function

```
SBuildSelection::RefreshPresentedBuildGroups::__anon117955111602(const TSharedPtr<FBuildGroup>& A, const TSharedPtr<FBuildGroup>& B)
```

Лямбда AST · строки 867–869

```
867 Захват лямбды — [this]
868 Возвращает (B->CreatedAt < A->CreatedAt)
```

<a id="sym-1105895"></a>

## SBuildSelection::RegenerateActivePlatformFilters

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 874 · function

```
void SBuildSelection::RegenerateActivePlatformFilters()
```

AST · строки 874–887

```
876 Вызывает ActivePlatformFilters.Empty()
877 Перебор — for (TSharedPtr<FString> Platform : PlatformList)
879   Если (Platform && PlatformFiltersWidget)
881     Если (PlatformFiltersWidget->IsChecked(*Platform))
883       Вызывает ActivePlatformFilters.Add(*Platform)
```

<a id="sym-1105896"></a>

## SBuildSelection::ValidateBuildGroupSelection

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 889 · function

```
void SBuildSelection::ValidateBuildGroupSelection()
```

AST · строки 889–926

```
891 Объявляет — using namespace UE::BuildSelection::Internal;
893 Вызывает BuildGroupListView->UpdateSelectionSet()
894 Объявляет — TArray<FBuildSelectionBuildGroupPtr> SelectedItems = BuildGroupListView->GetSelectedItems();
895 Если (SelectedItems.IsEmpty())
897   Завершает вызов без значения
900 Объявляет — EBuildArtifactAction Action;
901 Объявляет — FCbObjectId BuildId;
903 Объявляет — FReadScopeLock ReadLock(TargetedBuildIdLock);
904 Записывает в Action значение TargetedBuildIdAction
905 Записывает в BuildId значение TargetedBuildId
908 Перебор — for (const FBuildSelectionBuildGroupPtr& SelectedItem : SelectedItems)
910   Если (Action != EBuildArtifactAction::None)
913     Перебор — for (const TPair<FString, FArtifact>& NamedArtifact : SelectedItem->NamedArtifacts)
915       Если (NamedArtifact.Value.BuildRecord.BuildId == BuildId)
917         Переходит к следующей итерации — continue;
921   Если (!BuildGroupIsSelectableOrNavigable(SelectedItem))
923     Вызывает BuildGroupListView->SetItemSelection(SelectedItem, false)
```

<a id="sym-1105897"></a>

## SBuildSelection::OnGenerateTextBlockFromString

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 928 · function

```
TSharedRef<SWidget> SBuildSelection::OnGenerateTextBlockFromString(TSharedPtr<FString> Item)
```

AST · строки 928–932

```
930 Возвращает SNew(STextBlock) .Text(FText::FromString(*Item))
```

<a id="sym-1105898"></a>

## SBuildSelection::OnGenerateBuildTypeTextBlockFromString

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 934 · function

```
TSharedRef<SWidget> SBuildSelection::OnGenerateBuildTypeTextBlockFromString(TSharedPtr<FString> Item)
```

AST · строки 934–938

```
936 Возвращает SNew(STextBlock) .Text(Item ? ConvertBuildTypeToText(*Item) : FText::GetEmpty())
```

<a id="sym-1105899"></a>

## SBuildSelection::DoesPassAllViewFilters

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 940 · function

```
bool SBuildSelection::DoesPassAllViewFilters(TSharedPtr<FBuildGroup> InItem) const
```

AST · строки 940–1020

```
942 Объявляет — using namespace UE::BuildSelection::Internal;
944 Если (!InItem)
946   Возвращает false
949 Объявляет — EBuildArtifactAction Action;
950 Объявляет — FCbObjectId BuildId;
952 Объявляет — FReadScopeLock ReadLock(TargetedBuildIdLock);
953 Записывает в Action значение TargetedBuildIdAction
954 Записывает в BuildId значение TargetedBuildId
958 Перебор — for (const TPair<FString, FArtifact>& NamedArtifact : InItem->NamedArtifacts)
960   Если (NamedArtifact.Value.BuildRecord.BuildId == BuildId)
962     Объявляет — TArray<FBuildSelectionBuildGroupPtr> SelectedItems = BuildGroupListView->GetSelectedItems();
963     Если (!SelectedItems.IsEmpty())
965       Перебор — for (const FBuildSelectionBuildGroupPtr& SelectedItem : SelectedItems)
967         Если (SelectedItem == InItem)
969           Возвращает true
976 Перебор — for (const FString& ActivePlatformFilter : ActivePlatformFilters)
978   Объявляет — bool bHasPlatform = false;
979   Перебор — for (const TPair<FString, FArtifact>& NamedArtifact : InItem->NamedArtifacts)
981     Если (NamedArtifact.Value.BuildRecord.BucketId.EndsWith(ActivePlatformFilter) && NamedArtifact.Value.BuildRecord.BucketId.Len() > ActivePlatformFilter.Len() && NamedArtifact.Value.BuildRecord.BucketId[NamedArtifact.Value.BuildRecord.BucketId.Len() - ActivePlatformFilter.Len() - 1] == TCHAR('.'))
985       Записывает в bHasPlatform значение true
986       Выходит из ближайшего цикла или switch — break;
989   Если (!bHasPlatform)
991     Возвращает false
995 Если (!bIncludePreflights && InItem->bIsPreflight)
997   Возвращает false
1000 Если (SelectedTextFilter.IsEmpty())
1002   Возвращает true
1005 Если (InItem->Namespace.Contains(SelectedTextFilter) || InItem->DisplayName.Contains(SelectedTextFilter) || InItem->CommitIdentifier.Contains(SelectedTextFilter) || InItem->Category.Contains(SelectedTextFilter) || InItem->Job.Contains(SelectedTextFilter))
1011   Возвращает true
1014 Если (FText::AsDateTime(InItem->CreatedAt, EDateTimeStyle::Short, EDateTimeStyle::Short, FString(), FInternationalization::Get().GetCulture(FPlatformMisc::GetDefaultLocale())).ToString().Contains(SelectedTextFilter))
1016   Возвращает true
1019 Возвращает false
```

<a id="sym-1105900"></a>

## SBuildSelection::PostViewFilterChange

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1022 · function

```
void SBuildSelection::PostViewFilterChange()
```

AST · строки 1022–1028

```
1024 Вызывает RefreshPresentedBuildGroups()
1025 Вызывает ValidateBuildGroupSelection()
1026 Вызывает BuildGroupListView->Invalidate(EInvalidateWidgetReason::LayoutAndVolatility)
1027 Вызывает BuildGroupListView->RequestListRefresh()
```

<a id="sym-1105901"></a>

## SBuildSelection::BuildGroupIsSelectableOrNavigable

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1030 · function

```
bool SBuildSelection::BuildGroupIsSelectableOrNavigable(FBuildSelectionBuildGroupPtr InItem) const
```

Возвращает результат DoesPassAllViewFilters с аргументами InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1030–1033

```
1032 Возвращает DoesPassAllViewFilters(InItem)
```

<a id="sym-1105902"></a>

## SBuildSelection::GenerateBuildGroupRow

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1035 · function

```
TSharedRef<ITableRow> SBuildSelection::GenerateBuildGroupRow(FBuildSelectionBuildGroupPtr InItem,const TSharedRef<STableViewBase> & InOwningTable)
```

Возвращает результат SNew с аргументами SBuildGroupTableRow, InOwningTable, InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1035–1038

```
1037 Возвращает SNew(SBuildGroupTableRow, InOwningTable, InItem)
```

<a id="sym-1105903"></a>

## SBuildSelection::OnGetBuildGroupContextMenuContent

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1040 · function

```
TSharedPtr<SWidget> SBuildSelection::OnGetBuildGroupContextMenuContent() const
```

AST · строки 1040–1103

```
1042 Объявляет — TArray<FBuildSelectionBuildGroupPtr> SelectedItems = BuildGroupListView->GetSelectedItems();
1044 Если (SelectedItems.IsEmpty())
1046   Возвращает nullptr
1049 Объявляет — const bool bCloseAfterSelection = true;
1050 Объявляет — const bool bCloseSelfOnly = false;
1051 Объявляет — const bool bSearchable = false;
1052 Объявляет — const bool bRecursivelySearchable = false;
1053 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, nullptr, TSharedPtr<FExtender>(), bCloseSelfOnly, &FCoreStyle::Get(), bSearchable, NAME_None, bRecursivelySearchable);
1063 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("BuildSelection_CopyName", "Copy name"), LOCTEXT("BuildSelection_CopyName_ToolTip", "Copies the name of the build group"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this] { TArray<FBuildSelectionBuildGroupPtr> SelectedItems = BuildGroupListView->GetSelectedItems(); if (SelectedItems.Num() == 1) { FPlatformApplicationMisc::ClipboardCopy(*SelectedItems[0]->DisplayName); } }) ), NAME_None, EUserInterfaceActionType::Button )
1081 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("BuildSelection_CopyCommit", "Copy commit"), LOCTEXT("BuildSelection_CopyCommit_ToolTip", "Copies the commit or changelist number of the build group"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this] { TArray<FBuildSelectionBuildGroupPtr> SelectedItems = BuildGroupListView->GetSelectedItems(); if (SelectedItems.Num() == 1) { FPlatformApplicationMisc::ClipboardCopy(*SelectedItems[0]->CommitIdentifier); } }) ), NAME_None, EUserInterfaceActionType::Button )
1100 Вызывает MenuBuilder.EndSection()
1102 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1105904"></a>

## SBuildSelection::OnGetBuildGroupContextMenuContent::__anon117955111702

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1069 · function

```
SBuildSelection::OnGetBuildGroupContextMenuContent::__anon117955111702
```

Лямбда AST · строки 1069–1075

```
1068 Захват лямбды — [this]
1070 Объявляет — TArray<FBuildSelectionBuildGroupPtr> SelectedItems = BuildGroupListView->GetSelectedItems();
1071 Если (SelectedItems.Num() == 1)
1073   Вызывает FPlatformApplicationMisc::ClipboardCopy(*SelectedItems[0]->DisplayName)
```

<a id="sym-1105905"></a>

## SBuildSelection::OnGetBuildGroupContextMenuContent::__anon117955111802

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1087 · function

```
SBuildSelection::OnGetBuildGroupContextMenuContent::__anon117955111802
```

Лямбда AST · строки 1087–1093

```
1086 Захват лямбды — [this]
1088 Объявляет — TArray<FBuildSelectionBuildGroupPtr> SelectedItems = BuildGroupListView->GetSelectedItems();
1089 Если (SelectedItems.Num() == 1)
1091   Вызывает FPlatformApplicationMisc::ClipboardCopy(*SelectedItems[0]->CommitIdentifier)
```

<a id="sym-1105906"></a>

## SBuildSelection::RefreshArtifactSelectionWidget

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1105 · function

```
void SBuildSelection::RefreshArtifactSelectionWidget(FBuildSelectionBuildGroupPtr Item)
```

AST · строки 1105–1128

```
1107 Объявляет — EBuildArtifactAction Action;
1109 Объявляет — FReadScopeLock ReadLock(TargetedBuildIdLock);
1110 Записывает в Action значение TargetedBuildIdAction
1113 Объявляет — FCbObjectId BuildIdToHighlight;
1114 Если (Item && (Action != EBuildArtifactAction::None))
1116   Объявляет — FCbObjectId BuildId;
1118   Объявляет — FWriteScopeLock WriteLock(TargetedBuildIdLock);
1119   Записывает в Action значение TargetedBuildIdAction
1120   Записывает в TargetedBuildIdAction значение EBuildArtifactAction::None
1121   Если (Action != EBuildArtifactAction::None)
1123     Записывает в BuildIdToHighlight значение TargetedBuildId
1127 Вызывает BuildArtifactSelection->Refresh(Item ? FStringView(Item->Namespace) : FStringView(), Item ? Item->DisplayName : FStringView(), Item ? &Item->NamedArtifacts : nullptr, BuildIdToHighlight, GetSelectedBuildType() != EBuildType::Oplog)
```

<a id="sym-1105907"></a>

## SBuildSelection::BuildGroupSelectionChanged

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1130 · function

```
void SBuildSelection::BuildGroupSelectionChanged(FBuildSelectionBuildGroupPtr Item,ESelectInfo::Type SelectInfo)
```

AST · строки 1130–1134

```
1132 Вызывает RefreshPresentedBuildGroups()
1133 Вызывает RefreshArtifactSelectionWidget(Item)
```

<a id="sym-1105908"></a>

## SBuildSelection::GetColumnSortMode

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1136 · function

```
EColumnSortMode::Type SBuildSelection::GetColumnSortMode(const FName ColumnId) const
```

AST · строки 1136–1144

```
1138 Если (BuildGroupSortByColumn == ColumnId)
1140   Возвращает BuildGroupSortMode
1143 Возвращает EColumnSortMode::None
```

<a id="sym-1105909"></a>

## SBuildSelection::OnColumnSortModeChanged

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1146 · function

```
void SBuildSelection::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 1146–1157

```
1148 Записывает в BuildGroupSortByColumn значение ColumnId
1149 Записывает в BuildGroupSortMode значение InSortMode
1151 Вызывает RefreshPresentedBuildGroups()
1152 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this] { PostViewFilterChange(); })
```

<a id="sym-1105910"></a>

## SBuildSelection::OnColumnSortModeChanged::__anon117955111902

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1154 · function

```
SBuildSelection::OnColumnSortModeChanged::__anon117955111902
```

Лямбда AST · строки 1154–1156

```
1153 Захват лямбды — [this]
1155 Вызывает PostViewFilterChange()
```

<a id="sym-1105911"></a>

## SBuildSelection::ConvertBuildTypeToText

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1159 · function

```
FText SBuildSelection::ConvertBuildTypeToText(const FString & InBuildType)
```

AST · строки 1159–1176

```
1161 Перебор — for (const TPair<FRegexPattern, FKnownBuildType>& KnownBuildTypeItem : KnownBuildTypePatterns)
1163   Объявляет — FRegexMatcher Matcher(KnownBuildTypeItem.Key, InBuildType);
1164   Если (Matcher.FindNext())
1166     Объявляет — FString OptionalCaptureGroupString = Matcher.GetCaptureGroup(1);
1167     Если (OptionalCaptureGroupString.IsEmpty())
1169       Возвращает KnownBuildTypeItem.Value.UserText
1171     Возвращает FText::Format(LOCTEXT("BuildSelection_KnownBuildTypeWithCaptureGroupFormat", "{0} ({1})"), KnownBuildTypeItem.Value.UserText, FText::FromString(OptionalCaptureGroupString))
1175 Возвращает FText::FromString(InBuildType)
```

<a id="sym-1105912"></a>

## SBuildSelection::ConvertBuildTypeToDefaultSelectionOrdering

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1178 · function

```
int SBuildSelection::ConvertBuildTypeToDefaultSelectionOrdering(const FString & InBuildType)
```

AST · строки 1178–1190

```
1180 Перебор — for (const TPair<FRegexPattern, FKnownBuildType>& KnownBuildTypeItem : KnownBuildTypePatterns)
1182   Объявляет — FRegexMatcher Matcher(KnownBuildTypeItem.Key, InBuildType);
1183   Если (Matcher.FindNext())
1185     Возвращает KnownBuildTypeItem.Value.DefaultSelectionOrdering
1189 Возвращает 0
```

<a id="sym-1105913"></a>

## SBuildSelection::SetUserSelectedDestination

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1192 · function

```
void SBuildSelection::SetUserSelectedDestination(const FStringView InDestination)
```

AST · строки 1192–1213

```
1194 Объявляет — using namespace UE::BuildSelection::Internal;
1195 Объявляет — EBuildType BuildType = GetSelectedBuildType();
1196 Объявляет — int BuildTypeIndex = (int)BuildType;
1197 Записывает в UserSelectedDestinations[BuildTypeIndex] значение InDestination
1199 Если (BuildType != EBuildType::Oplog)
1201   Перебор — for (const TPair<FString, FString>& EngineInstallation : EngineInstallations)
1203     Если (FPaths::IsUnderDirectory(UserSelectedDestinations[BuildTypeIndex], EngineInstallation.Value))
1205       Вызывает WriteSetting(TEXT("UserSelectedEngineInstallation"), EngineInstallation.Key)
1206       Вызывает SetUserSelectedProjectDictionaryRoot(EngineInstallation.Value)
1207       Выходит из ближайшего цикла или switch — break;
1212 Вызывает WriteSetting(LexToString(BuildType), TEXT("UserSelectedDestination"), InDestination)
```

<a id="sym-1105914"></a>

## SBuildSelection::SetUserSelectedAppendBuildNameToDestination

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1215 · function

```
void SBuildSelection::SetUserSelectedAppendBuildNameToDestination(bool bAppendBuildNameToDestination)
```

AST · строки 1215–1223

```
1217 Объявляет — using namespace UE::BuildSelection::Internal;
1218 Объявляет — EBuildType BuildType = GetSelectedBuildType();
1219 Объявляет — int BuildTypeIndex = (int)BuildType;
1220 Записывает в bAppendBuildNameToDestinations[BuildTypeIndex] значение bAppendBuildNameToDestination
1222 Вызывает WriteSetting(LexToString(BuildType), TEXT("UserSelectedAppendBuildNameToDestination"), ::LexToString(bAppendBuildNameToDestination))
```

<a id="sym-1105915"></a>

## SBuildSelection::SetUserSelectedTransferFilter

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1225 · function

```
void SBuildSelection::SetUserSelectedTransferFilter(const FStringView InIncludeFilter,const FStringView InExcludeFilter)
```

AST · строки 1225–1235

```
1227 Объявляет — using namespace UE::BuildSelection::Internal;
1228 Объявляет — EBuildType BuildType = GetSelectedBuildType();
1229 Объявляет — int BuildTypeIndex = (int)BuildType;
1230 Записывает в UserSelectedTransferFilters[BuildTypeIndex].IncludeFilter значение InIncludeFilter
1231 Записывает в UserSelectedTransferFilters[BuildTypeIndex].ExcludeFilter значение InExcludeFilter
1233 Вызывает WriteSetting(LexToString(BuildType), TEXT("UserSelectedIncludeFilter"), InIncludeFilter)
1234 Вызывает WriteSetting(LexToString(BuildType), TEXT("UserSelectedExcludeFilter"), InExcludeFilter)
```

<a id="sym-1105916"></a>

## SBuildSelection::GetUserSelectedDestination

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1237 · function

```
FString SBuildSelection::GetUserSelectedDestination() const
```

AST · строки 1237–1242

```
1239 Объявляет — EBuildType BuildType = GetSelectedBuildType();
1240 Объявляет — int BuildTypeIndex = (int)BuildType;
1241 Возвращает BuildType == EBuildType::Oplog ? SanitizeForZenId(UserSelectedDestinations[BuildTypeIndex]) : SanitizeForPath(UserSelectedDestinations[BuildTypeIndex])
```

<a id="sym-1105917"></a>

## SBuildSelection::GetDefaultDestination

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1244 · function

```
FString SBuildSelection::GetDefaultDestination() const
```

AST · строки 1244–1314

```
1246 Объявляет — EBuildType BuildType = GetSelectedBuildType();
1247 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
1249 Объявляет — FString ProjectFilename;
1250 Если (SelectedProject.IsValid())
1252   Записывает в ProjectFilename значение FUProjectDictionary::GetDefault().GetProjectPathForGame(**SelectedProject)
1254   Если (ProjectFilename.IsEmpty() && UserSelectedProjectDictionary)
1256     Записывает в ProjectFilename значение UserSelectedProjectDictionary->GetProjectPathForGame(**SelectedProject)
1259   Если (ProjectFilename.IsEmpty() && FallbackProjectDictionary)
1261     Записывает в ProjectFilename значение FallbackProjectDictionary->GetProjectPathForGame(**SelectedProject)
1265 Если (ProjectFilename.IsEmpty())
1267   Если (BuildType == EBuildType::Oplog)
1269     Если (SelectedProject.IsValid())
1271       Возвращает *SelectedProject
1273     Иначе
1275       Возвращает TEXT("DownloadedBuilds")
1279   Объявляет — FString DownloadBase;
1280   Если (!UserSelectedProjectDictionaryRootDir.IsEmpty())
1282     Записывает в DownloadBase значение UserSelectedProjectDictionaryRootDir
1284   Иначе
1284     Если (!FallbackProjectDictionaryRootDir.IsEmpty())
1286       Записывает в DownloadBase значение FallbackProjectDictionaryRootDir
1288     Иначе
1290       Записывает в DownloadBase значение FPaths::EngineSavedDir()
1293   Возвращает PlatformFile.ConvertToAbsolutePathForExternalAppForRead( *FPaths::Combine(DownloadBase, TEXT("DownloadedBuilds")) )
1298 Выбор ветви — switch (BuildType)
1300   Ветка EBuildType::StagedBuild
1301     Возвращает PlatformFile.ConvertToAbsolutePathForExternalAppForRead( *FPaths::Combine(FPaths::GetPath(ProjectFilename), TEXT("Saved"), TEXT("StagedBuilds")) )
1304   Ветка EBuildType::PackagedBuild
1305     Возвращает PlatformFile.ConvertToAbsolutePathForExternalAppForRead( *FPaths::Combine(FPaths::GetPath(ProjectFilename), TEXT("Saved"), TEXT("Packages")) )
1308   Ветка EBuildType::Oplog
1309     Возвращает FApp::GetZenStoreProjectIdForProject(ProjectFilename)
1311 Возвращает PlatformFile.ConvertToAbsolutePathForExternalAppForRead( *FPaths::Combine(FPaths::GetPath(ProjectFilename), TEXT("Saved"), TEXT("DownloadedBuilds")) )
```

<a id="sym-1105918"></a>

## SBuildSelection::GetEffectiveDestination

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1316 · function

```
FString SBuildSelection::GetEffectiveDestination() const
```

AST · строки 1316–1320

```
1318 Объявляет — FString UserSelectedDestination = GetUserSelectedDestination();
1319 Возвращает UserSelectedDestination.IsEmpty() ? GetDefaultDestination() : UserSelectedDestination
```

<a id="sym-1105919"></a>

## SBuildSelection::SetSelectedStream

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1322 · function

```
void SBuildSelection::SetSelectedStream(const TSharedPtr<FString> InSelectedStream)
```

AST · строки 1322–1327

```
1324 Объявляет — using namespace UE::BuildSelection::Internal;
1325 Записывает в SelectedStream значение InSelectedStream
1326 Вызывает WriteSetting(TEXT("Branch"), *SelectedStream)
```

<a id="sym-1105920"></a>

## SBuildSelection::SetSelectedProject

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1329 · function

```
void SBuildSelection::SetSelectedProject(const TSharedPtr<FString> InSelectedProject)
```

AST · строки 1329–1334

```
1331 Объявляет — using namespace UE::BuildSelection::Internal;
1332 Записывает в SelectedProject значение InSelectedProject
1333 Вызывает WriteSetting(TEXT("Project"), *SelectedProject)
```

<a id="sym-1105921"></a>

## SBuildSelection::SetSelectedBuildType

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1336 · function

```
void SBuildSelection::SetSelectedBuildType(const TSharedPtr<FString> InBuildType)
```

AST · строки 1336–1341

```
1338 Объявляет — using namespace UE::BuildSelection::Internal;
1339 Записывает в SelectedBuildType значение InBuildType
1340 Вызывает WriteSetting(TEXT("BuildType"), *SelectedBuildType)
```

<a id="sym-1105922"></a>

## SBuildSelection::SetIncludePreflights

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1343 · function

```
void SBuildSelection::SetIncludePreflights(const bool bInIncludePreflights)
```

AST · строки 1343–1349

```
1345 Объявляет — using namespace UE::BuildSelection::Internal;
1346 Записывает в bIncludePreflights значение bInIncludePreflights
1347 Вызывает WriteSetting(TEXT("IncludePreflights"), bIncludePreflights ? TEXT("True") : TEXT("False"))
1348 Вызывает PostViewFilterChange()
```

<a id="sym-1105923"></a>

## SBuildSelection::SetUserSelectedProjectDictionaryRoot

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1351 · function

```
void SBuildSelection::SetUserSelectedProjectDictionaryRoot(const FStringView InRoot)
```

AST · строки 1351–1365

```
1353 Если (InRoot.IsEmpty())
1355   Вызывает UserSelectedProjectDictionaryRootDir.Empty()
1356   Вызывает UserSelectedProjectDictionary.Reset()
1358 Объявляет — FString Root(InRoot);
1359 Объявляет — FString FullRoot = FPaths::ConvertRelativePathToFull(Root);
1360 Если (!FPaths::IsSamePath(FullRoot, UserSelectedProjectDictionaryRootDir))
1362   Записывает в UserSelectedProjectDictionaryRootDir значение FullRoot
1363   Записывает в UserSelectedProjectDictionary значение MakeUnique<FUProjectDictionary>(UserSelectedProjectDictionaryRootDir)
```

<a id="sym-1105924"></a>

## SBuildSelection::SetFallbackProjectDictionaryRoot

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1367 · function

```
void SBuildSelection::SetFallbackProjectDictionaryRoot(const FStringView InRoot)
```

AST · строки 1367–1381

```
1369 Если (InRoot.IsEmpty())
1371   Вызывает FallbackProjectDictionaryRootDir.Empty()
1372   Вызывает FallbackProjectDictionary.Reset()
1374 Объявляет — FString Root(InRoot);
1375 Объявляет — FString FullRoot = FPaths::ConvertRelativePathToFull(Root);
1376 Если (!FPaths::IsSamePath(FullRoot, FallbackProjectDictionaryRootDir))
1378   Записывает в FallbackProjectDictionaryRootDir значение FullRoot
1379   Записывает в FallbackProjectDictionary значение MakeUnique<FUProjectDictionary>(FallbackProjectDictionaryRootDir)
```

<a id="sym-1105925"></a>

## SBuildSelection::SanitizeForPath

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1383 · function

```
FString SBuildSelection::SanitizeForPath(const FString & InString)
```

AST · строки 1383–1387

```
1386 Возвращает InString
```

<a id="sym-1105926"></a>

## SBuildSelection::SanitizeForZenId

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1389 · function

```
FString SBuildSelection::SanitizeForZenId(const FString & InString)
```

AST · строки 1389–1409

```
1391 Объявляет — FString OutString = InString;
1392 Цикл — for (int32 Index = 0; Index < OutString.Len(); ++Index)
1394   Если (!FChar::IsIdentifier(OutString[Index]) && OutString[Index] != TCHAR('.'))
1396     Записывает в OutString[Index] значение TCHAR('_')
1401 Объявляет — FString OutStringPreTrim = OutString;
1402 Объявляет — bool bCharsWereRemoved;
1403 Тело цикла — do
1405   Вызывает OutString.TrimCharInline(TCHAR('_'), &bCharsWereRemoved)
1403 Условие продолжения — (bCharsWereRemoved)
1408 Возвращает OutString.IsEmpty() ? OutStringPreTrim : OutString
```

<a id="sym-1105927"></a>

## SBuildSelection::SanitizeBranch

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1411 · function

```
FString SBuildSelection::SanitizeBranch(const FString & InString)
```

AST · строки 1411–1416

```
1413 Объявляет — FString OutString(InString);
1414 Вызывает OutString.ReplaceCharInline(TCHAR('.'), TCHAR('-'))
1415 Возвращает SanitizeBucket(OutString)
```

<a id="sym-1105928"></a>

## SBuildSelection::SanitizeBucket

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1418 · function

```
FString SBuildSelection::SanitizeBucket(const FString & InString)
```

AST · строки 1418–1457

```
1420 Объявляет — TStringBuilder<64> OutputBuilder;
1421 Цикл — for (int32 CharIndex = 0; CharIndex < InString.Len(); ++CharIndex)
1423   Объявляет — TCHAR Character = FChar::ToLower(InString[CharIndex]);
1425   Если (Character == TCHAR('.'))
1427     Если (OutputBuilder.Len() > 0)
1429       Если (OutputBuilder.LastChar() == TCHAR('-'))
1431         Вызывает OutputBuilder.RemoveSuffix(1)
1433       Вызывает OutputBuilder.AppendChar(Character)
1436   Иначе
1436     Если (FChar::IsIdentifier(Character))
1438       Вызывает OutputBuilder.AppendChar(Character)
1440     Иначе
1440       Если (OutputBuilder.Len() > 0 && OutputBuilder.LastChar() != TCHAR('-'))
1443         Вызывает OutputBuilder.AppendChar(TCHAR('-'))
1447 Объявляет — FString OutString = OutputBuilder.ToString();
1450 Объявляет — bool bCharsWereRemoved;
1451 Тело цикла — do
1453   Вызывает OutString.TrimCharInline(TEXT('-'), &bCharsWereRemoved)
1451 Условие продолжения — (bCharsWereRemoved)
1456 Возвращает OutString
```

<a id="sym-1105929"></a>

## SBuildSelection::LexToString

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1459 · function

```
const TCHAR * SBuildSelection::LexToString(EBuildType BuildType)
```

AST · строки 1459–1473

```
1461 Объявляет — static const TCHAR* Strings[] = { TEXT("Oplog"), TEXT("StagedBuild"), TEXT("PackagedBuild"), TEXT("EditorPreCompiledBinary"), TEXT("EditorInstalledBuild"), TEXT("Unknown") };
1470 Операция — static_assert((int32)(EBuildType::Count) == UE_ARRAY_COUNT(Strings), "SBuildSelection::LexToString must contain a string for each member of EBuildType");
1472 Возвращает Strings[(int32)BuildType]
```

<a id="sym-1105930"></a>

## SBuildSelection::ExploreDestination_OnClicked

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1475 · function

```
FReply SBuildSelection::ExploreDestination_OnClicked()
```

AST · строки 1475–1496

```
1477 Если (GetSelectedBuildType() == EBuildType::Oplog)
1479   Объявляет — UE::Zen::FZenLocalServiceRunContext RunContext;
1480   Объявляет — uint16 LocalPort = 8558;
1481   Если (UE::Zen::TryGetLocalServiceRunContext(RunContext))
1483     Если (!UE::Zen::IsLocalServiceRunning(*RunContext.GetDataPath(), &LocalPort))
1485       Вызывает UE::Zen::StartLocalService(RunContext)
1486       Вызывает UE::Zen::IsLocalServiceRunning(*RunContext.GetDataPath(), &LocalPort)
1489   Вызывает FPlatformProcess::LaunchURL(*FString::Printf(TEXT("http://localhost:%d/dashboard/?page=project&project=%s"), LocalPort, *GetEffectiveDestination()), nullptr, nullptr)
1491 Иначе
1493   Вызывает FPlatformProcess::ExploreFolder(*GetEffectiveDestination())
1495 Возвращает FReply::Handled()
```

<a id="sym-1105931"></a>

## SBuildSelection::DownloadSelectedArtifactsInSelectedBuildGroup

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1498 · function

```
void SBuildSelection::DownloadSelectedArtifactsInSelectedBuildGroup()
```

AST · строки 1498–1530

```
1500 Объявляет — using namespace UE::Zen::Build;
1501 Объявляет — using namespace UE::BuildSelection::Internal;
1503 Если (TSharedPtr<FBuildServiceInstance> ServiceInstance = BuildServiceInstance.Get())
1505   Объявляет — TArray<FBuildSelectionBuildGroupPtr> SelectedItems = BuildGroupListView->GetSelectedItems();
1506   Если (SelectedItems.Num() == 0)
1508     Завершает вызов без значения
1511   Объявляет — const TSharedPtr<FString> SelectedConfiguration = BuildArtifactSelection->GetSelectedConfiguration();
1512   Объявляет — FName SelectedConfigurationName(NAME_None);
1513   Если (BuildArtifactSelection->HasArtifactConfigurations() && SelectedConfiguration && *SelectedConfiguration != TEXT("All"))
1515     Записывает в SelectedConfigurationName значение FName(*SelectedConfiguration)
1517   Перебор — for (const FString& ArtifactForSelectedGroup : BuildArtifactSelection->GetSelectedArtifacts())
1519     Если (FArtifact* Artifact = SelectedItems[0]->NamedArtifacts.Find(ArtifactForSelectedGroup))
1521       Если ((SelectedConfigurationName != NAME_None) && !Artifact->Configurations.Contains(SelectedConfigurationName))
1523         Переходит к следующей итерации — continue;
1526       Вызывает DownloadItem(*SelectedItems[0], ArtifactForSelectedGroup, *Artifact)
```

<a id="sym-1105932"></a>

## SBuildSelection::DownloadItem

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1532 · function

```
bool SBuildSelection::DownloadItem(const FBuildGroup & Group,const FString & ArtifactName,const UE::BuildSelection::Internal::FArtifact & Artifact,FString && DownloadSpecJSONContents,TArray<FString> && PartNames)
```

AST · строки 1532–1641

```
1534 Объявляет — using namespace UE::Zen::Build;
1536 Объявляет — TSharedPtr<FBuildServiceInstance> ServiceInstance = BuildServiceInstance.Get();
1537 Если (!ServiceInstance)
1539   Возвращает false
1542 Объявляет — FString DestinationPlatformName = ArtifactName;
1543 Если (FCbFieldView CookPlatformField = Artifact.BuildRecord.Metadata["cookPlatform"]; CookPlatformField.HasValue() && !CookPlatformField.HasError())
1545   Записывает в DestinationPlatformName значение *WriteToString<64>(CookPlatformField.AsString())
1548 Объявляет — FName TargetPlatformName = NAME_None;
1549 Если (FCbFieldView PlatformField = Artifact.BuildRecord.Metadata["platform"]; PlatformField.HasValue() && !PlatformField.HasError())
1551   Записывает в TargetPlatformName значение FName(PlatformField.AsString())
1554 Объявляет — EBuildType BuildType = GetSelectedBuildType();
1555 Объявляет — int BuildTypeIndex = (int)BuildType;
1556 Объявляет — const bool bAppendBuildNameToDestination = bAppendBuildNameToDestinations[BuildTypeIndex];
1558 Объявляет — FString TransferName = FString::Printf(TEXT("%s-%s"), *Group.DisplayName, *DestinationPlatformName);
1560 Если (BuildType == EBuildType::Oplog)
1562   Объявляет — FString RootDir = FPaths::RootDir();
1563   Объявляет — FString EngineDir = FPaths::EngineDir();
1564   Объявляет — FString ProjectFilename = FUProjectDictionary::GetDefault().GetProjectPathForGame(**SelectedProject);
1566   Если (ProjectFilename.IsEmpty() && UserSelectedProjectDictionary)
1568     Записывает в RootDir значение UserSelectedProjectDictionaryRootDir
1569     Записывает в EngineDir значение FPaths::Combine(RootDir, TEXT("Engine"))
1570     Записывает в ProjectFilename значение UserSelectedProjectDictionary->GetProjectPathForGame(**SelectedProject)
1573   Если (ProjectFilename.IsEmpty() && FallbackProjectDictionary)
1575     Записывает в RootDir значение FallbackProjectDictionaryRootDir
1576     Записывает в EngineDir значение FPaths::Combine(RootDir, TEXT("Engine"))
1577     Записывает в ProjectFilename значение FallbackProjectDictionary->GetProjectPathForGame(**SelectedProject)
1579   Объявляет — FString DestinationProjectId = GetEffectiveDestination();
1580   Объявляет — FString DestinationOplogId = DestinationPlatformName;
1581   Если (bAppendBuildNameToDestination)
1583     Записывает в DestinationOplogId значение FString::Printf(TEXT("%s.%s"), *DestinationOplogId, *SanitizeForZenId(Group.DisplayName))
1586   Объявляет — FString HostOverride;
1587   Объявляет — EBuildTransferRequestFlags RequestFlags = EBuildTransferRequestFlags::Clean;
1588   Вызывает PreOplogBuildTransfer.ExecuteIfBound(HostOverride, RequestFlags)
1590   Объявляет — FBuildServiceInstance::FBuildTransfer BuildTransfer = ServiceInstance->StartOplogBuildTransfer( Artifact.BuildRecord.BuildId, TransferName, DestinationProjectId, DestinationOplogId, RootDir, EngineDir, ProjectFilename, Group.Namespace, Artifact.BuildRecord.BucketId, TargetPlatformName, HostOverride, RequestFlags);
1604   Вызывает OnBuildTransferStarted.ExecuteIfBound(BuildTransfer, Group.DisplayName, ArtifactName)
1606 Иначе
1608   Объявляет — FString DestinationFolder;
1609   Если (bAppendBuildNameToDestination)
1611     Записывает в DestinationFolder значение FPaths::Combine(GetEffectiveDestination(), SanitizeForPath(Group.DisplayName), DestinationPlatformName)
1613   Иначе
1615     Записывает в DestinationFolder значение FPaths::Combine(GetEffectiveDestination(), DestinationPlatformName)
1618   Объявляет — FString HostOverride;
1619   Объявляет — EBuildTransferRequestFlags RequestFlags = EBuildTransferRequestFlags::Scavenge;
1620   Вызывает PreBuildTransfer.ExecuteIfBound(HostOverride, RequestFlags)
1622   Объявляет — FBuildServiceInstance::FBuildTransfer BuildTransfer = ServiceInstance->StartBuildTransfer( Artifact.BuildRecord.BuildId, TransferName, DestinationFolder, Group.Namespace, Artifact.BuildRecord.BucketId, DownloadSpecJSONContents.IsEmpty() ? UserSelectedTransferFilters[BuildTypeIndex].IncludeFilter : FString(), DownloadSpecJSONContents.IsEmpty() ? UserSelectedTransferFilters[BuildTypeIndex].ExcludeFilter : FString(), MoveTemp(DownloadSpecJSONContents), TArray<FString>(), MoveTemp(PartNames), HostOverride, RequestFlags);
1636   Объявляет — FString BuildTransferName = FString::Printf(TEXT("%s%s"), *Group.DisplayName, DownloadSpecJSONContents.IsEmpty() ? TEXT("") : TEXT("*"));
1637   Вызывает OnBuildTransferStarted.ExecuteIfBound(BuildTransfer, BuildTransferName, ArtifactName)
1640 Возвращает true
```

<a id="sym-1105933"></a>

## SBuildSelection::OnChooseDestinationDirectoryClicked

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1643 · function

```
void SBuildSelection::OnChooseDestinationDirectoryClicked()
```

AST · строки 1643–1659

```
1645 Если (IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get())
1647   Объявляет — const FString Title = LOCTEXT("BuildSelection_DestinationDirectoryBrowserTitle", "Choose destination directory").ToString();
1649   Объявляет — FString NewDestination = GetUserSelectedDestination();
1650   Если (DesktopPlatform->OpenDirectoryDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), Title, GetEffectiveDestination(), NewDestination))
1656     Вызывает SetUserSelectedDestination(NewDestination)
```

<a id="sym-1105934"></a>

## SBuildSelection::OnChooseTransferFilterClicked

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1661 · function

```
void SBuildSelection::OnChooseTransferFilterClicked()
```

AST · строки 1661–1690

```
1663 Если (!FDialogCommands::IsRegistered())
1665   Вызывает FDialogCommands::Register()
1668 Объявляет — EBuildType BuildType = GetSelectedBuildType();
1669 Объявляет — int BuildTypeIndex = (int)BuildType;
1671 Объявляет — TSharedRef<SBuildTransferFilters> TransferFilters = SNew(SBuildTransferFilters) .IncludeFilter(MakeShared<FString>(UserSelectedTransferFilters[BuildTypeIndex].IncludeFilter)) .ExcludeFilter(MakeShared<FString>(UserSelectedTransferFilters[BuildTypeIndex].ExcludeFilter));
1675 Объявляет — TSharedRef<SCustomDialog> TransferFilterDialog = SNew(SCustomDialog) .Title(FText(LOCTEXT("BuildTransferFiltersHeader", "Build Transfer Filter"))) .Content() [ TransferFilters ] .Buttons({ SCustomDialog::FButton(LOCTEXT("OK", "OK")), SCustomDialog::FButton(LOCTEXT("Cancel", "Cancel")) });
1686 Если (TransferFilterDialog->ShowModal() == 0)
1688   Вызывает SetUserSelectedTransferFilter(TransferFilters->GetIncludeFilter(), TransferFilters->GetExcludeFilter())
```

<a id="sym-1105935"></a>

## SBuildSelection::GetBuildDestinationPanel

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1692 · function

```
TSharedRef<SWidget> SBuildSelection::GetBuildDestinationPanel()
```

AST · строки 1692–1907

```
1694 Объявляет — TSharedPtr<SCheckBox> AppendBuildNameCheckbox;
1696 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) [ SNew(SHorizontalBox) .Visibility_Lambda([this]() { TArray<FBuildSelectionBuildGroupPtr> SelectedItems = BuildGroupListView->GetSelectedItems(); return (SelectedItems.Num() == 0) || GetSelectedBuildType() == EBuildType::Oplog ? EVisibility::Collapsed : EVisibility::Visible; }) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) [ SNew(SBox) .MaxDesiredWidth(500.0f) [ SNew(SEditableTextBox) .OverflowPolicy(ETextOverflowPolicy::MiddleEllipsis) .MinDesiredWidth(200.0f) .HintText_Lambda([this]() { return FText::FromString(GetDefaultDestination()); }) .Text_Lambda([this]() { return FText::FromString(GetUserSelectedDestination()); }) .OnTextCommitted_Lambda([this](const FText& Text, const ETextCommit::Type CommitType) { SetUserSelectedDestination(Text.ToString()); }) ] ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) [ SNew(SEditableTextBox) .OverflowPolicy(ETextOverflowPolicy::MiddleEllipsis) .MinDesiredWidth(200.0f) .IsReadOnly(true) .Text_Lambda([this]() { EBuildType BuildType = GetSelectedBuildType(); int BuildTypeIndex = (int)BuildType; if (!UserSelectedTransferFilters[BuildTypeIndex].ExcludeFilter.IsEmpty()) { return FText::Format(LOCTEXT("BuildTransferFilter_IncludeAndExcludeFormat", "Incl: {0}, Excl: {1}"), FText::FromString(UserSelectedTransferFilters[BuildTypeIndex].IncludeFilter), FText::FromString(UserSelectedTransferFilters[BuildTypeIndex].ExcludeFilter)); } if (!UserSelectedTransferFilters[BuildTypeIndex].IncludeFilter.IsEmpty()) { return FText::FromString(UserSelectedTransferFilters[BuildTypeIndex].IncludeFilter); } return LOCTEXT("BuildTransferFilter_DownloadAllFiles", "<All files>"); }) ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) [ SNew(SButton) .OnClicked_Lambda([this]() { OnChooseDestinationDirectoryClicked(); return FReply::Handled(); }) .ButtonStyle(FAppStyle::Get(), "SimpleButton") [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Zen.BrowseContent")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) [ SNew(SButton) .ToolTipText(LOCTEXT("BuildSelection_ChooseTransferFilterTooltip", "Change what gets downloaded within builds.")) .OnClicked_Lambda([this]() { OnChooseTransferFilterClicked(); return FReply::Handled(); }) .ButtonStyle(FAppStyle::Get(), "SimpleButton") [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Zen.Filter")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) [ SNew(SHorizontalBox) .Visibility_Lambda([this]() { TArray<FBuildSelectionBuildGroupPtr> SelectedItems = BuildGroupListView->GetSelectedItems(); return (SelectedItems.Num() == 0) || GetSelectedBuildType() != EBuildType::Oplog ? EVisibility::Collapsed : EVisibility::Visible; }) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .OverflowPolicy(ETextOverflowPolicy::MiddleEllipsis) .MinDesiredWidth(200.0f) .HintText_Lambda([this]() { return FText::FromString(GetDefaultDestination()); }) .Text_Lambda([this]() { return FText::FromString(GetUserSelectedDestination()); }) .OnTextCommitted_Lambda([this](const FText& Text, const ETextCommit::Type CommitType) { SetUserSelectedDestination(Text.ToString()); }) ] ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SAssignNew(AppendBuildNameCheckbox, SCheckBox) .IsChecked_Lambda([this] { EBuildType BuildType = GetSelectedBuildType(); int BuildTypeIndex = (int)BuildType; return bAppendBuildNameToDestinations[BuildTypeIndex] ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState InNewState) { EBuildType BuildType = GetSelectedBuildType(); int BuildTypeIndex = (int)BuildType; if (InNewState == ECheckBoxState::Checked) { SetUserSelectedAppendBuildNameToDestination(true); } else if (InNewState == ECheckBoxState::Unchecked) { SetUserSelectedAppendBuildNameToDestination(false); } }) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "InvisibleButton") .IsFocusable(false) .OnClicked_Lambda([this, AppendBuildNameCheckbox]() { EBuildType BuildType = GetSelectedBuildType(); int BuildTypeIndex = (int)BuildType; ECheckBoxState NewState = ECheckBoxState::Checked; if (AppendBuildNameCheckbox->IsChecked()) { NewState = ECheckBoxState::Unchecked; } if (NewState == ECheckBoxState::Checked) { SetUserSelectedAppendBuildNameToDestination(true); } else if (NewState == ECheckBoxState::Unchecked) { SetUserSelectedAppendBuildNameToDestination(false); } return FReply::Handled(); }) [ SNew(STextBlock) .Justification(ETextJustify::Left) .Text(LOCTEXT("BuildSelection_DestinationAppendBuildName", "Append build name")) ] ] ]
```

<a id="sym-1105936"></a>

## SBuildSelection::GetBuildDestinationPanel::__anon117955111a02

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1705 · function

```
SBuildSelection::GetBuildDestinationPanel::__anon117955111a02()
```

Лямбда AST · строки 1705–1708

```
1704 Захват лямбды — [this]
1706 Объявляет — TArray<FBuildSelectionBuildGroupPtr> SelectedItems = BuildGroupListView->GetSelectedItems();
1707 Возвращает (SelectedItems.Num() == 0) || GetSelectedBuildType() == EBuildType::Oplog ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1105937"></a>

## SBuildSelection::GetBuildDestinationPanel::__anon117955111b02

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1726 · function

```
SBuildSelection::GetBuildDestinationPanel::__anon117955111b02()
```

Лямбда AST · строки 1726–1728

```
1725 Захват лямбды — [this]
1727 Возвращает FText::FromString(GetDefaultDestination())
```

<a id="sym-1105938"></a>

## SBuildSelection::GetBuildDestinationPanel::__anon117955111c02

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1730 · function

```
SBuildSelection::GetBuildDestinationPanel::__anon117955111c02()
```

Лямбда AST · строки 1730–1732

```
1729 Захват лямбды — [this]
1731 Возвращает FText::FromString(GetUserSelectedDestination())
```

<a id="sym-1105939"></a>

## SBuildSelection::GetBuildDestinationPanel::__anon117955111d02

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1734 · function

```
SBuildSelection::GetBuildDestinationPanel::__anon117955111d02(const FText& Text, const ETextCommit::Type CommitType)
```

Лямбда AST · строки 1734–1736

```
1733 Захват лямбды — [this]
1735 Вызывает SetUserSelectedDestination(Text.ToString())
```

<a id="sym-1105940"></a>

## SBuildSelection::GetBuildDestinationPanel::__anon117955111e02

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1749 · function

```
SBuildSelection::GetBuildDestinationPanel::__anon117955111e02()
```

Лямбда AST · строки 1749–1763

```
1748 Захват лямбды — [this]
1750 Объявляет — EBuildType BuildType = GetSelectedBuildType();
1751 Объявляет — int BuildTypeIndex = (int)BuildType;
1752 Если (!UserSelectedTransferFilters[BuildTypeIndex].ExcludeFilter.IsEmpty())
1754   Возвращает FText::Format(LOCTEXT("BuildTransferFilter_IncludeAndExcludeFormat", "Incl: {0}, Excl: {1}"), FText::FromString(UserSelectedTransferFilters[BuildTypeIndex].IncludeFilter), FText::FromString(UserSelectedTransferFilters[BuildTypeIndex].ExcludeFilter))
1758 Если (!UserSelectedTransferFilters[BuildTypeIndex].IncludeFilter.IsEmpty())
1760   Возвращает FText::FromString(UserSelectedTransferFilters[BuildTypeIndex].IncludeFilter)
1762 Возвращает LOCTEXT("BuildTransferFilter_DownloadAllFiles", "<All files>")
```

<a id="sym-1105941"></a>

## SBuildSelection::GetBuildDestinationPanel::__anon117955111f02

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1778 · function

```
SBuildSelection::GetBuildDestinationPanel::__anon117955111f02()
```

Лямбда AST · строки 1778–1781

```
1777 Захват лямбды — [this]
1779 Вызывает OnChooseDestinationDirectoryClicked()
1780 Возвращает FReply::Handled()
```

<a id="sym-1105942"></a>

## SBuildSelection::GetBuildDestinationPanel::__anon117955112002

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1797 · function

```
SBuildSelection::GetBuildDestinationPanel::__anon117955112002()
```

Лямбда AST · строки 1797–1800

```
1796 Захват лямбды — [this]
1798 Вызывает OnChooseTransferFilterClicked()
1799 Возвращает FReply::Handled()
```

<a id="sym-1105943"></a>

## SBuildSelection::GetBuildDestinationPanel::__anon117955112102

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1817 · function

```
SBuildSelection::GetBuildDestinationPanel::__anon117955112102()
```

Лямбда AST · строки 1817–1820

```
1816 Захват лямбды — [this]
1818 Объявляет — TArray<FBuildSelectionBuildGroupPtr> SelectedItems = BuildGroupListView->GetSelectedItems();
1819 Возвращает (SelectedItems.Num() == 0) || GetSelectedBuildType() != EBuildType::Oplog ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1105944"></a>

## SBuildSelection::GetBuildDestinationPanel::__anon117955112202

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1829 · function

```
SBuildSelection::GetBuildDestinationPanel::__anon117955112202()
```

Лямбда AST · строки 1829–1831

```
1828 Захват лямбды — [this]
1830 Возвращает FText::FromString(GetDefaultDestination())
```

<a id="sym-1105945"></a>

## SBuildSelection::GetBuildDestinationPanel::__anon117955112302

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1833 · function

```
SBuildSelection::GetBuildDestinationPanel::__anon117955112302()
```

Лямбда AST · строки 1833–1835

```
1832 Захват лямбды — [this]
1834 Возвращает FText::FromString(GetUserSelectedDestination())
```

<a id="sym-1105946"></a>

## SBuildSelection::GetBuildDestinationPanel::__anon117955112402

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1837 · function

```
SBuildSelection::GetBuildDestinationPanel::__anon117955112402(const FText& Text, const ETextCommit::Type CommitType)
```

Лямбда AST · строки 1837–1839

```
1836 Захват лямбды — [this]
1838 Вызывает SetUserSelectedDestination(Text.ToString())
```

<a id="sym-1105947"></a>

## SBuildSelection::GetBuildDestinationPanel::__anon117955112502

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1854 · function

```
SBuildSelection::GetBuildDestinationPanel::__anon117955112502
```

Лямбда AST · строки 1854–1858

```
1853 Захват лямбды — [this]
1855 Объявляет — EBuildType BuildType = GetSelectedBuildType();
1856 Объявляет — int BuildTypeIndex = (int)BuildType;
1857 Возвращает bAppendBuildNameToDestinations[BuildTypeIndex] ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1105948"></a>

## SBuildSelection::GetBuildDestinationPanel::__anon117955112602

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1860 · function

```
SBuildSelection::GetBuildDestinationPanel::__anon117955112602(ECheckBoxState InNewState)
```

Лямбда AST · строки 1860–1871

```
1859 Захват лямбды — [this]
1861 Объявляет — EBuildType BuildType = GetSelectedBuildType();
1862 Объявляет — int BuildTypeIndex = (int)BuildType;
1863 Если (InNewState == ECheckBoxState::Checked)
1865   Вызывает SetUserSelectedAppendBuildNameToDestination(true)
1867 Иначе
1867   Если (InNewState == ECheckBoxState::Unchecked)
1869     Вызывает SetUserSelectedAppendBuildNameToDestination(false)
```

<a id="sym-1105949"></a>

## SBuildSelection::GetBuildDestinationPanel::__anon117955112702

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1881 · function

```
SBuildSelection::GetBuildDestinationPanel::__anon117955112702()
```

Лямбда AST · строки 1881–1899

```
1880 Захват лямбды — [this, AppendBuildNameCheckbox]
1882 Объявляет — EBuildType BuildType = GetSelectedBuildType();
1883 Объявляет — int BuildTypeIndex = (int)BuildType;
1884 Объявляет — ECheckBoxState NewState = ECheckBoxState::Checked;
1885 Если (AppendBuildNameCheckbox->IsChecked())
1887   Записывает в NewState значение ECheckBoxState::Unchecked
1890 Если (NewState == ECheckBoxState::Checked)
1892   Вызывает SetUserSelectedAppendBuildNameToDestination(true)
1894 Иначе
1894   Если (NewState == ECheckBoxState::Unchecked)
1896     Вызывает SetUserSelectedAppendBuildNameToDestination(false)
1898 Возвращает FReply::Handled()
```

<a id="sym-1105950"></a>

## SBuildSelection::GetGridPanel

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1909 · function

```
TSharedRef<SWidget> SBuildSelection::GetGridPanel()
```

AST · строки 1909–2416

```
1911 Объявляет — using namespace UE::BuildSelection::Internal;
1913 Объявляет — TSharedRef<SVerticalBox> Panel = SNew(SVerticalBox) .IsEnabled_Lambda([this] { if (TSharedPtr<UE::Zen::Build::FBuildServiceInstance> ServiceInstance = BuildServiceInstance.Get()) { return ServiceInstance->GetConnectionState() == UE::Zen::Build::FBuildServiceInstance::EConnectionState::ConnectionSucceeded && !ServiceInstance->GetNamespacesAndBuckets().IsEmpty(); } return false; });
1924 Объявляет — const float MinDesiredWidth = 50.0f;
1926 Объявляет — const float RowMargin = 2.0f;
1927 Объявляет — const float ColumnMargin = 10.0f;
1928 Объявляет — const FSlateColor TitleColor = FStyleColors::AccentWhite;
1929 Объявляет — const FSlateFontInfo TitleFont = FCoreStyle::GetDefaultFontStyle("Bold", 10);
1931 Операция — Panel->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SHorizontalBox) // Stream +SHorizontalBox::Slot() .AutoWidth() .FillWidth(1.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(ColumnMargin, RowMargin)) .VAlign(VAlign_Top) [ SNew(STextBlock) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("BuildSelection_Stream", "Stream")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(ColumnMargin, RowMargin)) .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SAssignNew(StreamWidget, SComboBox<TSharedPtr<FString>>) .OptionsSource(&StreamList) .OnSelectionChanged_Lambda([this](TSharedPtr<FString> Item, ESelectInfo::Type SelectInfo) { if (Item.IsValid() && *Item != *SelectedStream) { SetSelectedStream(Item); RebuildLists(); } }) .OnGenerateWidget(this, &SBuildSelection::OnGenerateTextBlockFromString) [ SNew(STextBlock) .MinDesiredWidth(MinDesiredWidth) .Text_Lambda([this]() { return FText::FromString(SelectedStream ? **SelectedStream : TEXT("")); }) ] ] ] // Project +SHorizontalBox::Slot() .AutoWidth() .FillWidth(1.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(ColumnMargin, RowMargin)) .VAlign(VAlign_Top) [ SNew(STextBlock) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("BuildSelection_Project", "Project")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(ColumnMargin, RowMargin)) .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SAssignNew(ProjectWidget, SComboBox<TSharedPtr<FString>>) .OptionsSource(&ProjectList) .OnSelectionChanged_Lambda([this](TSharedPtr<FString> Item, ESelectInfo::Type SelectInfo) { if (Item.IsValid() && *Item != *SelectedProject) { SetSelectedProject(Item); RebuildLists(); } }) .OnGenerateWidget(this, &SBuildSelection::OnGenerateTextBlockFromString) [ SNew(STextBlock) .MinDesiredWidth(MinDesiredWidth) .Text_Lambda([this]() { return FText::FromString(SelectedProject ? **SelectedProject : TEXT("")); }) ] ] ] // Build Type +SHorizontalBox::Slot() .AutoWidth() .FillWidth(1.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(ColumnMargin, RowMargin)) .VAlign(VAlign_Top) [ SNew(STextBlock) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("BuildSelection_BuildType", "Build Type")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(ColumnMargin, RowMargin)) .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SAssignNew(BuildTypeWidget, SComboBox<TSharedPtr<FString>>) .OptionsSource(&BuildTypeList) .OnSelectionChanged_Lambda([this](TSharedPtr<FString> Item, ESelectInfo::Type SelectInfo) { if (Item.IsValid() && *Item != *SelectedBuildType) { SetSelectedBuildType(Item); RebuildLists(); } }) .OnGenerateWidget(this, &SBuildSelection::OnGenerateBuildTypeTextBlockFromString) [ SNew(STextBlock) .MinDesiredWidth(MinDesiredWidth) .Text_Lambda([this]() { if (!SelectedBuildType) { return FText::GetEmpty(); } return ConvertBuildTypeToText(*SelectedBuildType); }) ] ] ] // Text Filter +SHorizontalBox::Slot() .AutoWidth() .FillWidth(1.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(ColumnMargin, RowMargin)) .VAlign(VAlign_Top) [ SNew(STextBlock) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("BuildSelection_TextFilter", "Text Filter")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(ColumnMargin, RowMargin)) .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SEditableTextBox) .OverflowPolicy(ETextOverflowPolicy::MiddleEllipsis) .Text_Lambda([this]() { return FText::FromString(SelectedTextFilter); }) .OnTextChanged_Lambda([this](const FText& Text) { SelectedTextFilter = Text.ToString(); PostViewFilterChange(); }) .OnTextCommitted_Lambda([this](const FText& Text, const ETextCommit::Type CommitType) { SelectedTextFilter = Text.ToString(); PostViewFilterChange(); }) ] ] // Required Platforms +SHorizontalBox::Slot() .AutoWidth() .FillWidth(1.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(ColumnMargin, RowMargin)) .VAlign(VAlign_Top) [ SNew(STextBlock) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("BuildSelection_PlatformFilters", "Platforms")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(ColumnMargin, RowMargin)) .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SAssignNew(PlatformFiltersWidget, SMultiSelectComboBox) .SelectValues(&PlatformList) .OnCheckedValuesChanged_Lambda([this]() { RegenerateActivePlatformFilters(); PostViewFilterChange(); }) ] ] // Include Preflights +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(ColumnMargin, RowMargin)) .VAlign(VAlign_Top) [ SNew(STextBlock) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("BuildSelection_ShowPreflights", "Preflights")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(ColumnMargin, RowMargin)) .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SCheckBox) .IsChecked_Lambda([this] { return bIncludePreflights ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState InNewState) { if (InNewState == ECheckBoxState::Checked) { SetIncludePreflights(true); } else if (InNewState == ECheckBoxState::Unchecked) { SetIncludePreflights(false); } }) ] ] ]
2212 Операция — Panel->AddSlot() .Padding(FMargin(ColumnMargin, 10, ColumnMargin, 0)) .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(STextBlock) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("BuildSelection_BuildsLabel", "Builds")) ]
2224 Операция — Panel->AddSlot() .Padding(FMargin(ColumnMargin, RowMargin)) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SVerticalBox) +SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(BuildGroupListView, SListView<FBuildSelectionBuildGroupPtr>) .ListItemsSource(&PresentedBuildGroups) .OnGenerateRow(this, &SBuildSelection::GenerateBuildGroupRow) .OnSelectionChanged(this, &SBuildSelection::BuildGroupSelectionChanged) .OnContextMenuOpening(this, &SBuildSelection::OnGetBuildGroupContextMenuContent) .SelectionMode(ESelectionMode::Single) .OnIsSelectableOrNavigable(this, &SBuildSelection::BuildGroupIsSelectableOrNavigable) .IsEnabled_Lambda([this] { return !BuildListRefreshesInProgress; }) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(FBuildGroupIds::ColName).DefaultLabel(LOCTEXT("BuildSelection_BuildGroupColName", "Name")) .FillWidth(0.4f) .SortMode(this, &SBuildSelection::GetColumnSortMode, FBuildGroupIds::ColName) .OnSort(this, &SBuildSelection::OnColumnSortModeChanged) + SHeaderRow::Column(FBuildGroupIds::ColCommit).DefaultLabel(LOCTEXT("BuildSelection_BuildGroupColCommit", "Commit")) .DefaultTooltip(LOCTEXT("BuildSelection_BuildGroupColCommitTooltip", "Commit/Changelist for the build")) .FillWidth(0.10f).HAlignCell(HAlign_Center).HAlignHeader(HAlign_Center).VAlignCell(VAlign_Center) .SortMode(this, &SBuildSelection::GetColumnSortMode, FBuildGroupIds::ColCommit) .OnSort(this, &SBuildSelection::OnColumnSortModeChanged) + SHeaderRow::Column(FBuildGroupIds::ColCategory).DefaultLabel(LOCTEXT("BuildSelection_BuildGroupColCategory", "Category")) .DefaultTooltip(LOCTEXT("BuildSelection_BuildGroupColCategoryTooltip", "Category for the build")) .SortMode(this, &SBuildSelection::GetColumnSortMode, FBuildGroupIds::ColCategory) .OnSort(this, &SBuildSelection::OnColumnSortModeChanged) .FillWidth(0.25f).HAlignCell(HAlign_Left).HAlignHeader(HAlign_Center).VAlignCell(VAlign_Center) + SHeaderRow::Column(FBuildGroupIds::ColCreated).DefaultLabel(LOCTEXT("BuildSelection_BuildGroupColCreated", "Created")) .DefaultTooltip(LOCTEXT("BuildSelection_BuildGroupColCreatedTooltip", "When the build was created")) .FillWidth(0.15f).HAlignCell(HAlign_Left).HAlignHeader(HAlign_Center).VAlignCell(VAlign_Center) .SortMode(this, &SBuildSelection::GetColumnSortMode, FBuildGroupIds::ColCreated) .OnSort(this, &SBuildSelection::OnColumnSortModeChanged) ) ] ]
2271 Операция — Panel->AddSlot() .Padding(FMargin(ColumnMargin, 3, ColumnMargin, 0)) .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("SmallFont")) .Text_Lambda([this]() { if (BuildListRefreshesInProgress) { return LOCTEXT("BuildSelection_ResultLoading", "Loading..."); } return FText::Format(LOCTEXT("BuildSelection_ResultDescription", "{0} {0}|plural(one=item,other=items)"), FText::AsNumber(PresentedBuildGroups.Num())); }) ]
2289 Операция — Panel->AddSlot() .Padding(FMargin(ColumnMargin, RowMargin)) .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) [ SNew(SHorizontalBox) .Visibility_Lambda([this]() { return !!BuildListRefreshesInProgress || BuildGroupListView->GetNumItemsSelected() == 0 ? EVisibility::Collapsed : EVisibility::Visible; }) +SHorizontalBox::Slot() .HAlign(HAlign_Left) [ SNew(SScrollBox) .Orientation(EOrientation::Orient_Horizontal) + SScrollBox::Slot() .FillSize(1.0f) [ SAssignNew(BuildArtifactSelection, SBuildArtifactSelection) .BuildServiceInstance(BuildServiceInstance) .OnDownloadWithSpec_Lambda([this](const FString& ArtifactName, const UE::BuildSelection::Internal::FArtifact& Artifact, const FString& Spec, const TArray<FString>& PartNames) { TArray<FBuildSelectionBuildGroupPtr> SelectedItems = BuildGroupListView->GetSelectedItems(); if (SelectedItems.Num() > 0) { DownloadItem(*SelectedItems[0], ArtifactName, Artifact, FString(Spec), TArray<FString>(PartNames)); } }) ] ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ SNew(SVerticalBox) +SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Bottom) .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("BuildSelection_Destination", "Destination")) ] +SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ToolTipText(LOCTEXT("BuildSelection_DestinationExploreTooltip", "Explore the destination")) .OnClicked(this, &SBuildSelection::ExploreDestination_OnClicked) [ SNew(SImage) .Image_Lambda([this] { return GetSelectedBuildType() == EBuildType::Oplog ? FAppStyle::Get().GetBrush("Zen.BrowserView") : FAppStyle::Get().GetBrush("Zen.FolderView"); }) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] +SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ GetBuildDestinationPanel() ] +SVerticalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(FMargin(0, RowMargin)) [ SNew(SButton) .Text(LOCTEXT("BuildSelection_Download", "Download")) .ToolTipText(LOCTEXT("BuildSelection_DownloadTooltip", "Start a download of the selected build for the selected platforms")) .ButtonStyle(FAppStyle::Get(), "Button") .IsEnabled_Lambda([this]() { const bool bDestinationValid = !GetEffectiveDestination().IsEmpty(); if (!bDestinationValid) { return false; } TArray<FBuildSelectionBuildGroupPtr> SelectedItems = BuildGroupListView->GetSelectedItems(); if (SelectedItems.Num() == 0) { return false; } const TSharedPtr<FString> SelectedConfiguration = BuildArtifactSelection->GetSelectedConfiguration(); FName SelectedConfigurationName(NAME_None); if (BuildArtifactSelection->HasArtifactConfigurations() && SelectedConfiguration && *SelectedConfiguration != TEXT("All")) { SelectedConfigurationName = FName(*SelectedConfiguration); } for (const FString& ArtifactForSelectedGroup : BuildArtifactSelection->GetSelectedArtifacts()) { if (FArtifact* FoundArtifact = SelectedItems[0]->NamedArtifacts.Find(ArtifactForSelectedGroup)) { if ((SelectedConfigurationName == NAME_None) || FoundArtifact->Configurations.Contains(SelectedConfigurationName)) { return true; } } } return false; }) .OnClicked_Lambda([this]() { DownloadSelectedArtifactsInSelectedBuildGroup(); return FReply::Handled(); }) ] ] ]
2415 Возвращает Panel
```

<a id="sym-1105951"></a>

## SBuildSelection::GetGridPanel::__anon117955112802

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1916 · function

```
SBuildSelection::GetGridPanel::__anon117955112802
```

Лямбда AST · строки 1916–1922

```
1915 Захват лямбды — [this]
1917 Если (TSharedPtr<UE::Zen::Build::FBuildServiceInstance> ServiceInstance = BuildServiceInstance.Get())
1919   Возвращает ServiceInstance->GetConnectionState() == UE::Zen::Build::FBuildServiceInstance::EConnectionState::ConnectionSucceeded && !ServiceInstance->GetNamespacesAndBuckets().IsEmpty()
1921 Возвращает false
```

<a id="sym-1105952"></a>

## SBuildSelection::GetGridPanel::__anon117955112902

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1967 · function

```
SBuildSelection::GetGridPanel::__anon117955112902(TSharedPtr<FString> Item, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 1967–1973

```
1966 Захват лямбды — [this]
1968 Если (Item.IsValid() && *Item != *SelectedStream)
1970   Вызывает SetSelectedStream(Item)
1971   Вызывает RebuildLists()
```

<a id="sym-1105953"></a>

## SBuildSelection::GetGridPanel::__anon117955112a02

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 1979 · function

```
SBuildSelection::GetGridPanel::__anon117955112a02()
```

Лямбда AST · строки 1979–1981

```
1978 Захват лямбды — [this]
1980 Возвращает FText::FromString(SelectedStream ? **SelectedStream : TEXT(""))
```

<a id="sym-1105954"></a>

## SBuildSelection::GetGridPanel::__anon117955112b02

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 2015 · function

```
SBuildSelection::GetGridPanel::__anon117955112b02(TSharedPtr<FString> Item, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 2015–2021

```
2014 Захват лямбды — [this]
2016 Если (Item.IsValid() && *Item != *SelectedProject)
2018   Вызывает SetSelectedProject(Item)
2019   Вызывает RebuildLists()
```

<a id="sym-1105955"></a>

## SBuildSelection::GetGridPanel::__anon117955112c02

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 2027 · function

```
SBuildSelection::GetGridPanel::__anon117955112c02()
```

Лямбда AST · строки 2027–2029

```
2026 Захват лямбды — [this]
2028 Возвращает FText::FromString(SelectedProject ? **SelectedProject : TEXT(""))
```

<a id="sym-1105956"></a>

## SBuildSelection::GetGridPanel::__anon117955112d02

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 2063 · function

```
SBuildSelection::GetGridPanel::__anon117955112d02(TSharedPtr<FString> Item, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 2063–2069

```
2062 Захват лямбды — [this]
2064 Если (Item.IsValid() && *Item != *SelectedBuildType)
2066   Вызывает SetSelectedBuildType(Item)
2067   Вызывает RebuildLists()
```

<a id="sym-1105957"></a>

## SBuildSelection::GetGridPanel::__anon117955112e02

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 2075 · function

```
SBuildSelection::GetGridPanel::__anon117955112e02()
```

Лямбда AST · строки 2075–2081

```
2074 Захват лямбды — [this]
2076 Если (!SelectedBuildType)
2078   Возвращает FText::GetEmpty()
2080 Возвращает ConvertBuildTypeToText(*SelectedBuildType)
```

<a id="sym-1105958"></a>

## SBuildSelection::GetGridPanel::__anon117955112f02

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 2115 · function

```
SBuildSelection::GetGridPanel::__anon117955112f02()
```

Лямбда AST · строки 2115–2117

```
2114 Захват лямбды — [this]
2116 Возвращает FText::FromString(SelectedTextFilter)
```

<a id="sym-1105959"></a>

## SBuildSelection::GetGridPanel::__anon117955113002

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 2119 · function

```
SBuildSelection::GetGridPanel::__anon117955113002(const FText& Text)
```

Лямбда AST · строки 2119–2122

```
2118 Захват лямбды — [this]
2120 Записывает в SelectedTextFilter значение Text.ToString()
2121 Вызывает PostViewFilterChange()
```

<a id="sym-1105960"></a>

## SBuildSelection::GetGridPanel::__anon117955113102

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 2124 · function

```
SBuildSelection::GetGridPanel::__anon117955113102(const FText& Text, const ETextCommit::Type CommitType)
```

Лямбда AST · строки 2124–2127

```
2123 Захват лямбды — [this]
2125 Записывает в SelectedTextFilter значение Text.ToString()
2126 Вызывает PostViewFilterChange()
```

<a id="sym-1105961"></a>

## SBuildSelection::GetGridPanel::__anon117955113202

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 2160 · function

```
SBuildSelection::GetGridPanel::__anon117955113202()
```

Лямбда AST · строки 2160–2163

```
2159 Захват лямбды — [this]
2161 Вызывает RegenerateActivePlatformFilters()
2162 Вызывает PostViewFilterChange()
```

<a id="sym-1105962"></a>

## SBuildSelection::GetGridPanel::__anon117955113302

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 2194 · function

```
SBuildSelection::GetGridPanel::__anon117955113302
```

Лямбда AST · строки 2194–2196

```
2193 Захват лямбды — [this]
2195 Возвращает bIncludePreflights ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1105963"></a>

## SBuildSelection::GetGridPanel::__anon117955113402

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 2198 · function

```
SBuildSelection::GetGridPanel::__anon117955113402(ECheckBoxState InNewState)
```

Лямбда AST · строки 2198–2207

```
2197 Захват лямбды — [this]
2199 Если (InNewState == ECheckBoxState::Checked)
2201   Вызывает SetIncludePreflights(true)
2203 Иначе
2203   Если (InNewState == ECheckBoxState::Unchecked)
2205     Вызывает SetIncludePreflights(false)
```

<a id="sym-1105964"></a>

## SBuildSelection::GetGridPanel::__anon117955113502

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 2242 · function

```
SBuildSelection::GetGridPanel::__anon117955113502
```

Лямбда AST · строки 2242–2244

```
2241 Захват лямбды — [this]
2243 Возвращает !BuildListRefreshesInProgress
```

<a id="sym-1105965"></a>

## SBuildSelection::GetGridPanel::__anon117955113602

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 2280 · function

```
SBuildSelection::GetGridPanel::__anon117955113602()
```

Лямбда AST · строки 2280–2286

```
2279 Захват лямбды — [this]
2281 Если (BuildListRefreshesInProgress)
2283   Возвращает LOCTEXT("BuildSelection_ResultLoading", "Loading...")
2285 Возвращает FText::Format(LOCTEXT("BuildSelection_ResultDescription", "{0} {0}|plural(one=item,other=items)"), FText::AsNumber(PresentedBuildGroups.Num()))
```

<a id="sym-1105966"></a>

## SBuildSelection::GetGridPanel::__anon117955113702

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 2297 · function

```
SBuildSelection::GetGridPanel::__anon117955113702()
```

Лямбда AST · строки 2297–2299

```
2296 Захват лямбды — [this]
2298 Возвращает !!BuildListRefreshesInProgress || BuildGroupListView->GetNumItemsSelected() == 0 ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1105967"></a>

## SBuildSelection::GetGridPanel::__anon117955113802

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 2311 · function

```
SBuildSelection::GetGridPanel::__anon117955113802(const FString& ArtifactName, const UE::BuildSelection::Internal::FArtifact& Artifact, const FString& Spec, const TArray<FString>& PartNames)
```

Лямбда AST · строки 2311–2317

```
2310 Захват лямбды — [this]
2312 Объявляет — TArray<FBuildSelectionBuildGroupPtr> SelectedItems = BuildGroupListView->GetSelectedItems();
2313 Если (SelectedItems.Num() > 0)
2315   Вызывает DownloadItem(*SelectedItems[0], ArtifactName, Artifact, FString(Spec), TArray<FString>(PartNames))
```

<a id="sym-1105968"></a>

## SBuildSelection::GetGridPanel::__anon117955113902

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 2352 · function

```
SBuildSelection::GetGridPanel::__anon117955113902
```

Лямбда AST · строки 2352–2354

```
2351 Захват лямбды — [this]
2353 Возвращает GetSelectedBuildType() == EBuildType::Oplog ? FAppStyle::Get().GetBrush("Zen.BrowserView") : FAppStyle::Get().GetBrush("Zen.FolderView")
```

<a id="sym-1105969"></a>

## SBuildSelection::GetGridPanel::__anon117955113a02

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 2375 · function

```
SBuildSelection::GetGridPanel::__anon117955113a02()
```

Лямбда AST · строки 2375–2405

```
2374 Захват лямбды — [this]
2376 Объявляет — const bool bDestinationValid = !GetEffectiveDestination().IsEmpty();
2377 Если (!bDestinationValid)
2379   Возвращает false
2382 Объявляет — TArray<FBuildSelectionBuildGroupPtr> SelectedItems = BuildGroupListView->GetSelectedItems();
2383 Если (SelectedItems.Num() == 0)
2385   Возвращает false
2388 Объявляет — const TSharedPtr<FString> SelectedConfiguration = BuildArtifactSelection->GetSelectedConfiguration();
2389 Объявляет — FName SelectedConfigurationName(NAME_None);
2390 Если (BuildArtifactSelection->HasArtifactConfigurations() && SelectedConfiguration && *SelectedConfiguration != TEXT("All"))
2392   Записывает в SelectedConfigurationName значение FName(*SelectedConfiguration)
2394 Перебор — for (const FString& ArtifactForSelectedGroup : BuildArtifactSelection->GetSelectedArtifacts())
2396   Если (FArtifact* FoundArtifact = SelectedItems[0]->NamedArtifacts.Find(ArtifactForSelectedGroup))
2398     Если ((SelectedConfigurationName == NAME_None) || FoundArtifact->Configurations.Contains(SelectedConfigurationName))
2400       Возвращает true
2404 Возвращает false
```

<a id="sym-1105970"></a>

## SBuildSelection::GetGridPanel::__anon117955113b02

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 2407 · function

```
SBuildSelection::GetGridPanel::__anon117955113b02()
```

Лямбда AST · строки 2407–2410

```
2406 Захват лямбды — [this]
2408 Вызывает DownloadSelectedArtifactsInSelectedBuildGroup()
2409 Возвращает FReply::Handled()
```

<a id="sym-1105971"></a>

## SBuildGroupTableRow::Construct

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 2419 · function

```
void SBuildGroupTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const FBuildSelectionBuildGroupPtr InBuildGroup)
```

AST · строки 2419–2424

```
2421 Записывает в BuildGroup значение InBuildGroup
2423 Вызывает SMultiColumnTableRow<FBuildSelectionBuildGroupPtr>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-1105972"></a>

## SBuildGroupTableRow::GenerateWidgetForColumn

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 2427 · function

```
TSharedRef<SWidget> SBuildGroupTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 2427–2472

```
2429 Объявляет — using namespace UE::BuildSelection::Internal;
2431 Если (ColumnName == FBuildGroupIds::ColName)
2433   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(1.f,1.f) [ SNew(STextBlock).Text(FText::FromString(BuildGroup->DisplayName)) ]
2440 Иначе
2440   Если (ColumnName == FBuildGroupIds::ColCommit)
2442     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(1.f,1.f) [ SNew(STextBlock).Text(FText::FromString(BuildGroup->CommitIdentifier)) ]
2449   Иначе
2449     Если (ColumnName == FBuildGroupIds::ColCategory)
2451       Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(1.f,1.f) [ SNew(STextBlock).Text(FText::FromString(BuildGroup->Category)) ]
2458     Иначе
2458       Если (ColumnName == FBuildGroupIds::ColCreated)
2460         Если (BuildGroup->CreatedAt.GetTicks() != 0)
2462           Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(1.f,1.f) [ SNew(STextBlock).Text(FText::AsDateTime(BuildGroup->CreatedAt, EDateTimeStyle::Short, EDateTimeStyle::Short, FString(), FInternationalization::Get().GetCulture(FPlatformMisc::GetDefaultLocale()))) ]
2471 Возвращает SNullWidget::NullWidget
```

<a id="sym-1105973"></a>

## SBuildGroupTableRow::GetBorder

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 2475 · function

```
const FSlateBrush * SBuildGroupTableRow::GetBorder() const
```

AST · строки 2475–2478

```
2477 Возвращает STableRow<FBuildSelectionBuildGroupPtr>::GetBorder()
```

<a id="sym-1105974"></a>

## SBuildGroupTableRow::OnBrowseClicked

Source/Editor/StorageServerWidgets/Private/SBuildSelection.cpp, строка 2481 · function

```
FReply SBuildGroupTableRow::OnBrowseClicked()
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2481–2484

```
2483 Возвращает FReply::Unhandled()
```

<a id="sym-1105975"></a>

## SBuildTransferFilters::Construct

Source/Editor/StorageServerWidgets/Private/SBuildTransferFilters.cpp, строка 12 · function

```
void SBuildTransferFilters::Construct(const FArguments & InArgs)
```

AST · строки 12–35

```
14 Если (InArgs._IncludeFilter.Get())
16   Записывает в IncludeFilter значение *InArgs._IncludeFilter.Get()
18 Если (InArgs._ExcludeFilter.Get())
20   Записывает в ExcludeFilter значение *InArgs._ExcludeFilter.Get()
23 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0, 0, 0, 0) .Expose(GridSlot) [ GetGridPanel() ] ]
```

<a id="sym-1105976"></a>

## SBuildTransferFilters::GetGridPanel

Source/Editor/StorageServerWidgets/Private/SBuildTransferFilters.cpp, строка 37 · function

```
TSharedRef<SWidget> SBuildTransferFilters::GetGridPanel()
```

AST · строки 37–119

```
39 Объявляет — TSharedRef<SGridPanel> Panel = SNew(SGridPanel) .FillColumn(1, 1.0f);
42 Объявляет — const float RowMargin = 0.0f;
43 Объявляет — const float ColumnMargin = 10.0f;
44 Объявляет — const FSlateColor TitleColor = FStyleColors::AccentWhite;
45 Объявляет — const FSlateFontInfo TitleFont = FCoreStyle::GetDefaultFontStyle("Bold", 10);
47 Операция — Panel->AddSlot(0, 0) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("BuildTransferFilters_IncludeFilterLabel", "Include Filter:")) ]
56 Операция — Panel->AddSlot(1, 0) [ SNew(SEditableTextBox) .MinDesiredWidth(400.0f) .Text(FText::FromString(IncludeFilter)) .OnTextChanged_Lambda([this](const FText& Text) { IncludeFilter = Text.ToString(); }) .OnTextCommitted_Lambda([this](const FText& Text, const ETextCommit::Type CommitType) { IncludeFilter = Text.ToString(); }) ]
71 Операция — Panel->AddSlot(0, 1) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("BuildTransferFilters_ExcludeFilterLabel", "Exclude Filter:")) ]
80 Операция — Panel->AddSlot(1, 1) [ SNew(SEditableTextBox) .MinDesiredWidth(400.0f) .Text(FText::FromString(ExcludeFilter)) .OnTextChanged_Lambda([this](const FText& Text) { ExcludeFilter = Text.ToString(); }) .OnTextCommitted_Lambda([this](const FText& Text, const ETextCommit::Type CommitType) { ExcludeFilter = Text.ToString(); }) ]
95 Операция — Panel->AddSlot(0, 2) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, 10.0f)) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("BuildTransferFilters_NotesLabel", "Notes:")) ]
104 Операция — Panel->AddSlot(1, 2) [ SNew(STextBlock) .Margin(FMargin(0.0f, 10.0f)) .Text(LOCTEXT("BuildTransferFilters_NotesContents", "Windows style wildcard(s) (using * and ?) to match file paths to exclude, separated by semicolon(;).\n" "Specifying a non-empty inclusion limits the download to only files that match the inclusion patterns.\n" "Exclusions override any inclusions.\n\n" "Examples:\n" "Include filter to download Windows executables only: *.exe;*.dll\n" "Exclude filter to not download symbol files: *.pdb*;*.map" )) ]
118 Возвращает Panel
```

<a id="sym-1105977"></a>

## SBuildTransferFilters::GetGridPanel::__anon92925dc90102

Source/Editor/StorageServerWidgets/Private/SBuildTransferFilters.cpp, строка 62 · function

```
SBuildTransferFilters::GetGridPanel::__anon92925dc90102(const FText& Text)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — [this]
63 Записывает в IncludeFilter значение Text.ToString()
```

<a id="sym-1105978"></a>

## SBuildTransferFilters::GetGridPanel::__anon92925dc90202

Source/Editor/StorageServerWidgets/Private/SBuildTransferFilters.cpp, строка 66 · function

```
SBuildTransferFilters::GetGridPanel::__anon92925dc90202(const FText& Text, const ETextCommit::Type CommitType)
```

Лямбда AST · строки 66–68

```
65 Захват лямбды — [this]
67 Записывает в IncludeFilter значение Text.ToString()
```

<a id="sym-1105979"></a>

## SBuildTransferFilters::GetGridPanel::__anon92925dc90302

Source/Editor/StorageServerWidgets/Private/SBuildTransferFilters.cpp, строка 86 · function

```
SBuildTransferFilters::GetGridPanel::__anon92925dc90302(const FText& Text)
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — [this]
87 Записывает в ExcludeFilter значение Text.ToString()
```

<a id="sym-1105980"></a>

## SBuildTransferFilters::GetGridPanel::__anon92925dc90402

Source/Editor/StorageServerWidgets/Private/SBuildTransferFilters.cpp, строка 90 · function

```
SBuildTransferFilters::GetGridPanel::__anon92925dc90402(const FText& Text, const ETextCommit::Type CommitType)
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — [this]
91 Записывает в ExcludeFilter значение Text.ToString()
```

<a id="sym-1105981"></a>

## SMultiSelectComboBox::Construct

Source/Editor/StorageServerWidgets/Private/SMultiSelectComboBox.cpp, строка 15 · function

```
void SMultiSelectComboBox::Construct(const FArguments & InArgs)
```

AST · строки 15–68

```
17 Объявляет — using namespace UE::Slate::Containers;
18 Записывает в OnCheckedValuesChanged значение InArgs._OnCheckedValuesChanged
19 Записывает в SelectValues значение InArgs._SelectValues
21 Объявляет — TSharedPtr<SHorizontalBox> HorizontalBox;
23 Операция — ChildSlot [ SAssignNew(HorizontalBox, SHorizontalBox) ]
28 Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Fill) [ SNew(SBox) .MinDesiredWidth(70.0f) [ SNew(SComboButton) .IsEnabled_Lambda([this]() { return SelectValues->Num() > 0; }) .ButtonContent() [ SNew(STextBlock) .Text_Lambda([this]() { bool bFirst = true; TStringBuilder<64> StringBuilder; for (const FString& CheckedValue : CheckedValues) { bool bInSelectValues = SelectValues->ContainsByPredicate([&CheckedValue](const TSharedPtr<FString>& A) { return *A == CheckedValue; }); if (bInSelectValues) { if (!bFirst) { StringBuilder << TEXT(", "); } bFirst = false; StringBuilder << CheckedValue; } } return StringBuilder.Len() == 0 ? LOCTEXT("MultiSelectComboBox_AnyValue", "Any") : FText::FromString(*StringBuilder); }) ] .OnGetMenuContent(FOnGetContent::CreateSP(this, &SMultiSelectComboBox::GenerateMenuItems)) ] ]
```

<a id="sym-1105982"></a>

## SMultiSelectComboBox::Construct::__anon5bad339f0102

Source/Editor/StorageServerWidgets/Private/SMultiSelectComboBox.cpp, строка 36 · function

```
SMultiSelectComboBox::Construct::__anon5bad339f0102()
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — [this]
37 Возвращает SelectValues->Num() > 0
```

<a id="sym-1105983"></a>

## SMultiSelectComboBox::Construct::__anon5bad339f0202

Source/Editor/StorageServerWidgets/Private/SMultiSelectComboBox.cpp, строка 43 · function

```
SMultiSelectComboBox::Construct::__anon5bad339f0202()
```

Лямбда AST · строки 43–63

```
42 Захват лямбды — [this]
44 Объявляет — bool bFirst = true;
45 Объявляет — TStringBuilder<64> StringBuilder;
46 Перебор — for (const FString& CheckedValue : CheckedValues)
48   Объявляет — bool bInSelectValues = SelectValues->ContainsByPredicate([&CheckedValue](const TSharedPtr<FString>& A) { return *A == CheckedValue; });
52   Если (bInSelectValues)
54     Если (!bFirst)
56       Операция — StringBuilder << TEXT(", ")
58     Записывает в bFirst значение false
59     Операция — StringBuilder << CheckedValue
62 Возвращает StringBuilder.Len() == 0 ? LOCTEXT("MultiSelectComboBox_AnyValue", "Any") : FText::FromString(*StringBuilder)
```

<a id="sym-1105984"></a>

## SMultiSelectComboBox::Construct::__anon5bad339f0202::__anon5bad339f0302

Source/Editor/StorageServerWidgets/Private/SMultiSelectComboBox.cpp, строка 49 · function

```
SMultiSelectComboBox::Construct::__anon5bad339f0202::__anon5bad339f0302(const TSharedPtr<FString>& A)
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — [&CheckedValue]
50 Возвращает *A == CheckedValue
```

<a id="sym-1105985"></a>

## SMultiSelectComboBox::~SMultiSelectComboBox

Source/Editor/StorageServerWidgets/Private/SMultiSelectComboBox.cpp, строка 70 · function

```
SMultiSelectComboBox::~SMultiSelectComboBox()
```

AST · строки 70–72

```
71 Пустое тело функции.
```

<a id="sym-1105986"></a>

## SMultiSelectComboBox::IsChecked

Source/Editor/StorageServerWidgets/Private/SMultiSelectComboBox.cpp, строка 74 · function

```
bool SMultiSelectComboBox::IsChecked(FStringView Value) const
```

Возвращает результат CheckedValues.Contains с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает CheckedValues.Contains(Value)
```

<a id="sym-1105987"></a>

## SMultiSelectComboBox::GenerateMenuItems

Source/Editor/StorageServerWidgets/Private/SMultiSelectComboBox.cpp, строка 79 · function

```
TSharedRef<class SWidget> SMultiSelectComboBox::GenerateMenuItems()
```

AST с фрагментами · строки 79–121

```
81 Объявляет — TSharedRef<SVerticalBox> Contents = SNew(SVerticalBox);
83 Цикл — for (int i = 0; i < this->SelectValues->Num(); i++)
85   Операция — Contents->AddSlot() .AutoHeight() .Padding(2) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked_Lambda([this, i]() { return CheckedValues.Contains(*this->SelectValues->operator[](i)) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this, i](ECheckBoxState InNewState) { OnSelectedChangedFromMultiselect(SelectValues->operator[](i)); }) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "InvisibleButton") .IsFocusable(false) .OnClicked_Lambda([this, i]() { OnSelectedChangedFromMultiselect(SelectValues->operator[](i)); return FReply::Handled(); }) [ SNew(STextBlock) .Justification(ETextJustify::Left) .MinDesiredWidth(60) .Text(FText::FromString(*this->SelectValues->operator[](i))) ] ] ]
120 Возвращает Contents
```

<a id="sym-1105988"></a>

## SMultiSelectComboBox::GenerateMenuItems::__anon5bad339f0402

Source/Editor/StorageServerWidgets/Private/SMultiSelectComboBox.cpp, строка 95 · function

```
SMultiSelectComboBox::GenerateMenuItems::__anon5bad339f0402()
```

Лямбда AST с фрагментами · строки 95–95

```
95 Захват лямбды — [this, i]
95 Возвращает CheckedValues.Contains(*this->SelectValues->operator[](i)) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1105989"></a>

## SMultiSelectComboBox::GenerateMenuItems::__anon5bad339f0502

Source/Editor/StorageServerWidgets/Private/SMultiSelectComboBox.cpp, строка 97 · function

```
SMultiSelectComboBox::GenerateMenuItems::__anon5bad339f0502(ECheckBoxState InNewState)
```

Лямбда AST с фрагментами · строки 97–99

```
96 Захват лямбды — [this, i]
98 Вызывает OnSelectedChangedFromMultiselect(SelectValues->operator[](i))
```

<a id="sym-1105990"></a>

## SMultiSelectComboBox::GenerateMenuItems::__anon5bad339f0602

Source/Editor/StorageServerWidgets/Private/SMultiSelectComboBox.cpp, строка 109 · function

```
SMultiSelectComboBox::GenerateMenuItems::__anon5bad339f0602()
```

Лямбда AST с фрагментами · строки 109–109

```
109 Захват лямбды — [this, i]
109 Вызывает OnSelectedChangedFromMultiselect(SelectValues->operator[](i))
109 Возвращает FReply::Handled()
```

<a id="sym-1105991"></a>

## SMultiSelectComboBox::OnSelectedChangedFromMultiselect

Source/Editor/StorageServerWidgets/Private/SMultiSelectComboBox.cpp, строка 123 · function

```
void SMultiSelectComboBox::OnSelectedChangedFromMultiselect(TSharedPtr<FString> Value)
```

AST · строки 123–149

```
125 Если (Value->IsEmpty())
127   Завершает вызов без значения
130 Если (!CheckedValues.Contains(*Value))
132   Вызывает CheckedValues.Add(FString(*Value))
133   Вызывает OnCheckedValuesChanged.Execute()
135 Иначе
137   Объявляет — bool bAnyRemoved = false;
138   Цикл с условием — while (CheckedValues.Contains(*Value))
140     Вызывает CheckedValues.Remove(FString(*Value))
141     Записывает в bAnyRemoved значение true
144   Если (bAnyRemoved)
146     Вызывает OnCheckedValuesChanged.Execute()
```

<a id="sym-1105992"></a>

## SMultiSelectComboBox::SLATE_BEGIN_ARGS

Source/Editor/StorageServerWidgets/Private/SMultiSelectComboBox.h, строка 14 · function

```
SMultiSelectComboBox::SLATE_BEGIN_ARGS(SMultiSelectComboBox)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-1105993"></a>

## SMultiSelectComboBox::SLATE_ARGUMENT

Source/Editor/StorageServerWidgets/Private/SMultiSelectComboBox.h, строка 15 · prototype

```
SMultiSelectComboBox::SLATE_ARGUMENT(TArray<TSharedPtr<FString>> *,SelectValues)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1105994"></a>

## SMultiSelectComboBox::Construct

Source/Editor/StorageServerWidgets/Private/SMultiSelectComboBox.h, строка 21 · prototype

```
void SMultiSelectComboBox::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105981)

<a id="sym-1105995"></a>

## SMultiSelectComboBox::IsChecked

Source/Editor/StorageServerWidgets/Private/SMultiSelectComboBox.h, строка 23 · prototype

```
bool SMultiSelectComboBox::IsChecked(FStringView Value) const
```

[Разбор связанной реализации](symbols-1106.md#sym-1105986)

<a id="sym-1105996"></a>

## SMultiSelectComboBox::GenerateMenuItems

Source/Editor/StorageServerWidgets/Private/SMultiSelectComboBox.h, строка 26 · prototype

```
TSharedRef<class SWidget> SMultiSelectComboBox::GenerateMenuItems()
```

[Разбор связанной реализации](symbols-1106.md#sym-1105987)

<a id="sym-1105997"></a>

## SMultiSelectComboBox::OnSelectedChangedFromMultiselect

Source/Editor/StorageServerWidgets/Private/SMultiSelectComboBox.h, строка 28 · prototype

```
void SMultiSelectComboBox::OnSelectedChangedFromMultiselect(TSharedPtr<FString> Value)
```

[Разбор связанной реализации](symbols-1106.md#sym-1105991)

<a id="sym-1105998"></a>

## SZenCacheStatistics::Construct

Source/Editor/StorageServerWidgets/Private/SZenCacheStatistics.cpp, строка 16 · function

```
void SZenCacheStatistics::Construct(const FArguments & InArgs)
```

AST · строки 16–34

```
18 Записывает в ZenServiceInstance значение InArgs._ZenServiceInstance
20 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0, 0, 0, 0) .Expose(GridSlot) [ GetGridPanel() ] ]
33 Вызывает RegisterActiveTimer(0.5f, FWidgetActiveTimerDelegate::CreateSP(this, &SZenCacheStatistics::UpdateGridPanels))
```

<a id="sym-1105999"></a>

## SZenCacheStatistics::UpdateGridPanels

Source/Editor/StorageServerWidgets/Private/SZenCacheStatistics.cpp, строка 36 · function

```
EActiveTimerReturnType SZenCacheStatistics::UpdateGridPanels(double InCurrentTime,float InDeltaTime)
```

AST · строки 36–46

```
38 Операция — (*GridSlot) [ GetGridPanel() ]
43 Вызывает SlatePrepass(GetPrepassLayoutScaleMultiplier())
45 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1106000"></a>

## SZenCacheStatistics::GetGridPanel

Source/Editor/StorageServerWidgets/Private/SZenCacheStatistics.cpp, строка 48 · function

```
TSharedRef<SWidget> SZenCacheStatistics::GetGridPanel()
```

AST · строки 48–311

```
50 Объявляет — TSharedRef<SGridPanel> Panel = SNew(SGridPanel);
52 Объявляет — bool bHaveStats = false;
53 Объявляет — UE::Zen::FZenCacheStats ZenStats;
55 Если (TSharedPtr<UE::Zen::FZenServiceInstance> ServiceInstance = ZenServiceInstance.Get())
57   Если (ServiceInstance->GetCacheStats(ZenStats))
59     Записывает в bHaveStats значение true
63 Объявляет — const static FNumberFormattingOptions SingleDecimalFormatting = FNumberFormattingOptions() .SetUseGrouping(true) .SetMinimumFractionalDigits(1) .SetMaximumFractionalDigits(1);
68 Объявляет — int32 Row = 0;
70 Объявляет — const float RowMargin = 0.0f;
71 Объявляет — const float TitleMargin = 10.0f;
72 Объявляет — const float ColumnMargin = 10.0f;
73 Объявляет — const FSlateColor TitleColor = FStyleColors::AccentWhite;
74 Объявляет — const FSlateFontInfo TitleFont = FCoreStyle::GetDefaultFontStyle("Bold", 10);
77 Операция — Panel->AddSlot(0, Row) .ColumnSpan(2) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("Cache", "Local Cache")) ]
87 Операция — Row++
89 Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text(LOCTEXT("CacheHitRate", "Hit Rate")) ]
96 Операция — Panel->AddSlot(1, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text_Lambda([CacheStats = ZenStats.General] { int64 CacheTotal = CacheStats.Hits + CacheStats.Misses; return CacheTotal == 0 ? LOCTEXT("CacheNoHitRateValue", "-") : FText::AsPercent(CacheStats.HitRatio, &SingleDecimalFormatting); }) ]
107 Операция — Row++
109 Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text(LOCTEXT("CacheHitQuantity", "Hits")) ]
116 Операция — Panel->AddSlot(1, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text_Lambda([bHaveStats, CacheHits = ZenStats.General.Hits] { return bHaveStats ? FText::AsNumber(CacheHits) : LOCTEXT("UnavailableValue", "-"); }) ]
126 Операция — Row++
128 Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text(LOCTEXT("CacheMissQuantity", "Misses")) ]
135 Операция — Panel->AddSlot(1, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text_Lambda([bHaveStats, CacheMisses = ZenStats.General.Misses] { return bHaveStats ? FText::AsNumber(CacheMisses) : LOCTEXT("UnavailableValue", "-"); }) ]
145 Операция — Row++
147 Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text(LOCTEXT("CacheWriteQuantity", "Writes")) ]
154 Операция — Panel->AddSlot(1, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text_Lambda([bHaveStats, CacheWrites = ZenStats.General.Writes] { return bHaveStats ? FText::AsNumber(CacheWrites) : LOCTEXT("UnavailableValue", "-"); }) ]
164 Операция — Row++
166 Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text(LOCTEXT("CacheRequests", "Requests")) ]
173 Операция — Panel->AddSlot(1, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text_Lambda([bHaveStats, Requests = ZenStats.Request.Count] { if (bHaveStats) { return FText::AsNumber(Requests); } return LOCTEXT("UnavailableValue", "-"); }) ]
187 Операция — Row++
189 Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text(LOCTEXT("CacheBadRequests", "Bad Requests")) ]
196 Операция — Panel->AddSlot(1, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text_Lambda([bHaveStats, BadRequests = ZenStats.General.BadRequestCount] { if (bHaveStats) { return FText::AsNumber(BadRequests); } return LOCTEXT("UnavailableValue", "-"); }) ]
210 Операция — Row++
212 Если (!ZenStats.Upstream.EndPoint.IsEmpty())
214   Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, TitleMargin, ColumnMargin, 0.0f)) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("UpstreamServer", "Upstream Server")) ]
223   Операция — Panel->AddSlot(1, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, TitleMargin, ColumnMargin, 0.0f)) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("HitRate", "Hit Rate")) ]
232   Операция — Panel->AddSlot(2, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, TitleMargin, ColumnMargin, 0.0f)) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("Downloaded", "Downloaded")) ]
241   Операция — Panel->AddSlot(3, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, TitleMargin, ColumnMargin, 0.0f)) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("Uploaded", "Uploaded")) ]
250   Операция — Panel->AddSlot(4, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, TitleMargin, ColumnMargin, 0.0f)) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("URL", "URL")) ]
258   Операция — Row++
260   Перебор — for (const UE::Zen::FZenCacheStats::FEndPointStats& EndpointStats : ZenStats.Upstream.EndPoint)
262     Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text_Lambda([EndpointStats] { return FText::FromString(EndpointStats.Name); }) ]
269     Операция — Panel->AddSlot(1, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text_Lambda([EndpointStats] { return FText::AsPercent(EndpointStats.HitRatio, &SingleDecimalFormatting); }) ]
276     Операция — Panel->AddSlot(2, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text_Lambda([DownloadedMB = EndpointStats.DownloadedMB] { uint64 DownloadedBytes = uint64(DownloadedMB*1024*1024); return FText::AsMemory(DownloadedBytes, (DownloadedBytes > 1024) ? &SingleDecimalFormatting : nullptr, nullptr, EMemoryUnitStandard::IEC); }) ]
288     Операция — Panel->AddSlot(3, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text_Lambda([UploadedMB = EndpointStats.UploadedMB] { uint64 UploadedBytes = uint64(UploadedMB*1024*1024); return FText::AsMemory(UploadedBytes, (UploadedBytes > 1024) ? &SingleDecimalFormatting : nullptr, nullptr, EMemoryUnitStandard::IEC); }) ]
299     Операция — Panel->AddSlot(4, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text_Lambda([EndpointStats] { return FText::FromString(EndpointStats.Url); }) ]
306     Операция — Row++
310 Возвращает Panel
```

