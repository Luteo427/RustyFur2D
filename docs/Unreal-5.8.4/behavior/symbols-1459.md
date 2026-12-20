# Записи 1458001–1459000

[По модулям](README.md) · [Предыдущий том](symbols-1458.md) · [Следующий том](symbols-1460.md)

<a id="sym-1458001"></a>

## FMassRenderStateHelper::GetRenderStateFragment

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.h, строка 110 · prototype

```
const FMassRenderStateFragment & FMassRenderStateHelper::GetRenderStateFragment() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457967)

<a id="sym-1458002"></a>

## FMassRenderStateHelper::GetMutableRenderStateFragment

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.h, строка 111 · prototype

```
FMassRenderStateFragment & FMassRenderStateHelper::GetMutableRenderStateFragment()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457968)

<a id="sym-1458003"></a>

## FMassBaseStaticMeshRenderStateHelper::FMassBaseStaticMeshRenderStateHelper

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 22 · function

```
FMassBaseStaticMeshRenderStateHelper::FMassBaseStaticMeshRenderStateHelper(FMassEntityHandle InEntityHandle,TNotNull<FMassEntityManager * > InEntityManager,const FMassRenderPrimitiveFragment & RenderPrimitiveFragment,const FMassOverrideMaterialsFragment * OverrideMaterialsFragment)
```

AST · строки 22–25

```
23 Инициализирует — : Super(InEntityHandle, InEntityManager, RenderPrimitiveFragment, OverrideMaterialsFragment)
24 Пустое тело функции.
```

<a id="sym-1458004"></a>

## FMassBaseStaticMeshRenderStateHelper::GetNaniteResources

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 27 · function

```
const Nanite::FResources * FMassBaseStaticMeshRenderStateHelper::GetNaniteResources() const
```

AST · строки 27–34

```
29 Если (GetStaticMesh() && GetStaticMesh()->GetRenderData())
31   Возвращает GetStaticMesh()->GetRenderData()->NaniteResourcesPtr.Get()
33 Возвращает nullptr
```

<a id="sym-1458005"></a>

## FMassBaseStaticMeshRenderStateHelper::NotifyRenderStateChanged

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 37 · function

```
void FMassBaseStaticMeshRenderStateHelper::NotifyRenderStateChanged()
```

AST · строки 37–42

```
39 Вызывает Super::NotifyRenderStateChanged()
41 Вызывает FObjectCacheEventSink::NotifyStaticMeshChanged_Concurrent(this)
```

<a id="sym-1458006"></a>

## FMassBaseStaticMeshRenderStateHelper::GetNumMaterials

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 45 · function

```
int32 FMassBaseStaticMeshRenderStateHelper::GetNumMaterials() const
```

AST · строки 45–48

```
47 Возвращает GetStaticMesh() ? GetStaticMesh()->GetStaticMaterials().Num() : 0
```

<a id="sym-1458007"></a>

## FMassBaseStaticMeshRenderStateHelper::GetMaterial

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 50 · function

```
UMaterialInterface * FMassBaseStaticMeshRenderStateHelper::GetMaterial(int32 MaterialIndex) const
```

Возвращает результат GetMaterial с аргументами MaterialIndex, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает GetMaterial(MaterialIndex, false)
```

<a id="sym-1458008"></a>

## FMassBaseStaticMeshRenderStateHelper::GetCollisionResponseToChannels

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 55 · function

```
const FCollisionResponseContainer & FMassBaseStaticMeshRenderStateHelper::GetCollisionResponseToChannels() const
```

Границы Ctags · строки 55–63

```
57 Если (FMassPhysicsCollisionSettingsFragment* CollisionSettingsFragment = GetEntityManager().GetConstSharedFragmentDataPtr<FMassPhysicsCollisionSettingsFragment>(EntityHandle))
59   Возвращает CollisionSettingsFragment->CollisionResponse
62 Возвращает FCollisionResponseContainer::GetDefaultResponseContainer()
```

<a id="sym-1458009"></a>

## FMassBaseStaticMeshRenderStateHelper::GetNaniteAuditMaterial

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 65 · function

```
UMaterialInterface * FMassBaseStaticMeshRenderStateHelper::GetNaniteAuditMaterial(int32 MaterialIndex) const
```

Возвращает результат GetMaterial с аргументами MaterialIndex, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает GetMaterial(MaterialIndex, true)
```

<a id="sym-1458010"></a>

## FMassBaseStaticMeshRenderStateHelper::UseNaniteOverrideMaterials

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 70 · function

```
bool FMassBaseStaticMeshRenderStateHelper::UseNaniteOverrideMaterials(bool bDoingMaterialAudit) const
```

Возвращает результат Nanite::FNaniteResourcesHelper::UseNaniteOverrideMaterials с аргументами *this, bDoingMaterialAudit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает Nanite::FNaniteResourcesHelper::UseNaniteOverrideMaterials(*this, bDoingMaterialAudit)
```

<a id="sym-1458011"></a>

## FMassBaseStaticMeshRenderStateHelper::ShouldCreateNaniteProxy

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 75 · function

```
bool FMassBaseStaticMeshRenderStateHelper::ShouldCreateNaniteProxy(Nanite::FMaterialAudit * OutNaniteMaterials) const
```

AST · строки 75–78

```
77 Возвращает Nanite::FNaniteResourcesHelper::ShouldCreateNaniteProxy(GetStaticMeshSceneProxyDesc(), OutNaniteMaterials)
```

<a id="sym-1458012"></a>

## FMassBaseStaticMeshRenderStateHelper::GetMaterial

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 80 · function

```
UMaterialInterface * FMassBaseStaticMeshRenderStateHelper::GetMaterial(int32 MaterialIndex,bool bDoingNaniteMaterialAudit) const
```

Возвращает результат FStaticMeshComponentHelper::GetMaterial с аргументами *this, MaterialIndex, bDoingNaniteMaterialAudit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает FStaticMeshComponentHelper::GetMaterial(*this, MaterialIndex, bDoingNaniteMaterialAudit)
```

<a id="sym-1458013"></a>

## FMassBaseStaticMeshRenderStateHelper::HasValidNaniteData

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 85 · function

```
bool FMassBaseStaticMeshRenderStateHelper::HasValidNaniteData() const
```

Возвращает результат Nanite::FNaniteResourcesHelper::HasValidNaniteData с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает Nanite::FNaniteResourcesHelper::HasValidNaniteData(*this)
```

<a id="sym-1458014"></a>

## FMassBaseStaticMeshRenderStateHelper::ResetSceneProxyDescUnsupportedProperties

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 90 · function

```
void FMassBaseStaticMeshRenderStateHelper::ResetSceneProxyDescUnsupportedProperties()
```

AST · строки 90–121

```
92 Вызывает Super::ResetSceneProxyDescUnsupportedProperties()
95 Объявляет — FStaticMeshSceneProxyDesc& SceneProxyDesc = GetStaticMeshSceneProxyDesc();
96 Записывает в SceneProxyDesc.LODData значение TArrayView<struct FStaticMeshComponentLODInfo>()
97 Записывает в SceneProxyDesc.LODParentPrimitive значение nullptr
98 Записывает в SceneProxyDesc.MeshPaintTexture значение nullptr
99 Записывает в SceneProxyDesc.MeshPaintTextureCoordinateIndex значение 0
100 Ветка препроцессора — #if STATICMESH_ENABLE_DEBUG_RENDERING
101   Записывает в SceneProxyDesc.bDrawMeshCollisionIfComplex значение false
102   Записывает в SceneProxyDesc.bDrawMeshCollisionIfSimple значение false
104 Записывает в SceneProxyDesc.bDisplayNaniteFallbackMesh значение false
105 Ветка препроцессора — #if WITH_EDITORONLY_DATA
106   Записывает в SceneProxyDesc.SectionIndexPreview значение INDEX_NONE
107   Записывает в SceneProxyDesc.MaterialIndexPreview значение INDEX_NONE
108   Записывает в SceneProxyDesc.SelectedEditorMaterial значение INDEX_NONE
109   Записывает в SceneProxyDesc.SelectedEditorSection значение INDEX_NONE
112 Ветка препроцессора — #if WITH_EDITORONLY_DATA
113   Записывает в SceneProxyDesc.MaterialStreamingRelativeBoxes значение TArrayView<uint32>()
117 Записывает в SceneProxyDesc.NaniteResources значение nullptr
118 Записывает в SceneProxyDesc.BodySetup значение nullptr
119 Записывает в SceneProxyDesc.MaterialRelevance значение FMaterialRelevance()
120 Записывает в SceneProxyDesc.bUseProvidedMaterialRelevance значение false
```

<a id="sym-1458015"></a>

## FMassBaseStaticMeshRenderStateHelper::InitializeSceneProxyDescDynamicProperties

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 123 · function

```
void FMassBaseStaticMeshRenderStateHelper::InitializeSceneProxyDescDynamicProperties()
```

AST · строки 123–137

```
125 Вызывает Super::InitializeSceneProxyDescDynamicProperties()
127 Объявляет — FStaticMeshSceneProxyDesc& SceneProxyDesc = GetStaticMeshSceneProxyDesc();
128 Объявляет — TConstArrayView<TObjectPtr<UMaterialInterface>> OverrideMaterials = GetOverrideMaterials();
129 Записывает в SceneProxyDesc.OverrideMaterials значение (TArrayView<TObjectPtr<UMaterialInterface>>&)OverrideMaterials
130 Записывает в SceneProxyDesc.NaniteResources значение GetNaniteResources()
131 Вызывает SceneProxyDesc.SetMaterialRelevance(GetMaterialRelevance(GetScene()->GetShaderPlatform()))
132 Вызывает SceneProxyDesc.SetCollisionResponseToChannels(GetCollisionResponseToChannels())
```

<a id="sym-1458016"></a>

## FMassBaseStaticMeshRenderStateHelper::CreateSceneProxy

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 139 · function

```
FPrimitiveSceneProxy * FMassBaseStaticMeshRenderStateHelper::CreateSceneProxy(ESceneProxyCreationError * OutError)
```

AST · строки 139–182

```
141 Вызывает check(GetWorld())
142 Объявляет — FSceneInterface* Scene = GetScene();
143 Объявляет — UStaticMesh* StaticMesh = GetStaticMesh();
144 Вызывает check(Scene)
145 Вызывает check(StaticMesh)
146 Вызывает check(StaticMesh->GetRenderData())
147 Вызывает check(StaticMesh->GetRenderData()->IsInitialized())
148 Вызывает check(!StaticMesh->IsCompiling())
150 Если (OutError)
152   Записывает в *OutError значение ESceneProxyCreationError::None
155 Вызывает InitializeSceneProxyDescDynamicProperties()
157 Объявляет — const FStaticMeshSceneProxyDesc& SceneProxyDesc = GetStaticMeshSceneProxyDesc();
158 Вызывает check(SceneProxyDesc.Scene)
159 Вызывает check(SceneProxyDesc.Scene == Scene)
160 Вызывает check(SceneProxyDesc.World == Scene->GetWorld())
161 Вызывает check(SceneProxyDesc.FeatureLevel == Scene->GetFeatureLevel())
162 Вызывает check(SceneProxyDesc.ComponentId == GetPrimitiveSceneId())
164 Объявляет — FStaticMeshComponentHelper::ESceneProxyCreationError SceneProxyCreationError;
165 Объявляет — FPrimitiveSceneProxy* SceneProxy = FStaticMeshComponentHelper::CreateSceneProxy<FMassBaseStaticMeshRenderStateHelper, /*bRenderDataReady=*/true>(*this, &SceneProxyCreationError);
167 Если (SceneProxy == nullptr && OutError)
169   Выбор ветви — switch (SceneProxyCreationError)
171     Ветка FStaticMeshComponentHelper::ESceneProxyCreationError::WaitingPSOs
172       Записывает в *OutError значение ESceneProxyCreationError::WaitingPSOs
173       Выходит из ближайшего цикла или switch — break;
175     Ветка default
176       Записывает в *OutError значение ESceneProxyCreationError::InvalidMesh
177       Выходит из ближайшего цикла или switch — break;
181 Возвращает SceneProxy
```

<a id="sym-1458017"></a>

## FMassBaseStaticMeshRenderStateHelper::CreateStaticMeshSceneProxy

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 185 · function

```
FPrimitiveSceneProxy * FMassBaseStaticMeshRenderStateHelper::CreateStaticMeshSceneProxy(const Nanite::FMaterialAudit & NaniteMaterials,bool bCreateNanite)
```

AST · строки 185–200

```
187 Вызывает check(GetWorld())
188 Объявляет — const FStaticMeshSceneProxyDesc& SceneProxyDesc = GetStaticMeshSceneProxyDesc();
189 Вызывает check(SceneProxyDesc.Scene)
191 Если (bCreateNanite)
193   Записывает в PrimitiveSceneData.SceneProxy значение ::new Nanite::FSceneProxy(NaniteMaterials, SceneProxyDesc)
195 Иначе
197   Записывает в PrimitiveSceneData.SceneProxy значение ::new FStaticMeshSceneProxy(SceneProxyDesc, false)
199 Возвращает PrimitiveSceneData.SceneProxy
```

<a id="sym-1458018"></a>

## FMassBaseStaticMeshRenderStateHelper::GetUsedMaterials

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 202 · function

```
void FMassBaseStaticMeshRenderStateHelper::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

Передаёт управление FStaticMeshComponentHelper::GetUsedMaterials с аргументами *this, OutMaterials, bGetDebugMaterials. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает FStaticMeshComponentHelper::GetUsedMaterials(*this, OutMaterials, bGetDebugMaterials)
```

<a id="sym-1458019"></a>

## FMassBaseStaticMeshRenderStateHelper::GetDefaultMaterialSlotsOverlayMaterial

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 207 · function

```
void FMassBaseStaticMeshRenderStateHelper::GetDefaultMaterialSlotsOverlayMaterial(TArray<TObjectPtr<UMaterialInterface>> & OutMaterialSlotOverlayMaterials) const
```

AST · строки 207–218

```
209 Вызывает OutMaterialSlotOverlayMaterials.Reset()
210 Если (GetStaticMesh())
212   Объявляет — const TArray<FStaticMaterial>& StaticMaterials = GetStaticMesh()->GetStaticMaterials();
213   Перебор — for (const FStaticMaterial& StaticMaterial : StaticMaterials)
215     Вызывает OutMaterialSlotOverlayMaterials.Add(StaticMaterial.OverlayMaterialInterface)
```

<a id="sym-1458020"></a>

## FMassBaseStaticMeshRenderStateHelper::GetComponentMaterialSlotsOverlayMaterial

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 220 · function

```
const TArray<TObjectPtr<UMaterialInterface>> & FMassBaseStaticMeshRenderStateHelper::GetComponentMaterialSlotsOverlayMaterial() const
```

Границы Ctags · строки 220–223

```
222 Возвращает GetStaticMeshSceneProxyDesc().MaterialSlotsOverlayMaterial
```

<a id="sym-1458021"></a>

## FMassBaseStaticMeshRenderStateHelper::PostStaticMeshCompilation

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 226 · function

```
void FMassBaseStaticMeshRenderStateHelper::PostStaticMeshCompilation()
```

Передаёт управление MarkRenderStateDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 226–229

```
228 Вызывает MarkRenderStateDirty()
```

<a id="sym-1458022"></a>

## FMassBaseStaticMeshRenderStateHelper::GetStaticMesh

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 232 · function

```
UStaticMesh * FMassBaseStaticMeshRenderStateHelper::GetStaticMesh() const
```

AST · строки 232–235

```
234 Возвращает GetStaticMeshSceneProxyDesc().StaticMesh
```

<a id="sym-1458023"></a>

## FMassBaseStaticMeshRenderStateHelper::GetPrimitiveComponentInterface

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 237 · function

```
IPrimitiveComponent * FMassBaseStaticMeshRenderStateHelper::GetPrimitiveComponentInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 237–240

```
239 Возвращает this
```

<a id="sym-1458024"></a>

## FMassBaseStaticMeshRenderStateHelper::AdditionalStatObject

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 242 · function

```
UObject const * FMassBaseStaticMeshRenderStateHelper::AdditionalStatObject() const
```

Возвращает результат GetStaticMesh без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает GetStaticMesh()
```

<a id="sym-1458025"></a>

## FMassBaseStaticMeshRenderStateHelper::GetOverlayMaterial

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 247 · function

```
UMaterialInterface * FMassBaseStaticMeshRenderStateHelper::GetOverlayMaterial() const
```

AST · строки 247–250

```
249 Возвращает GetStaticMeshSceneProxyDesc().OverlayMaterial
```

<a id="sym-1458026"></a>

## FMassBaseStaticMeshRenderStateHelper::IsReverseCulling

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 252 · function

```
bool FMassBaseStaticMeshRenderStateHelper::IsReverseCulling() const
```

AST · строки 252–255

```
254 Возвращает GetStaticMeshSceneProxyDesc().IsReverseCulling()
```

<a id="sym-1458027"></a>

## FMassBaseStaticMeshRenderStateHelper::IsDisallowNanite

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 257 · function

```
bool FMassBaseStaticMeshRenderStateHelper::IsDisallowNanite() const
```

AST · строки 257–260

```
259 Возвращает GetStaticMeshSceneProxyDesc().IsDisallowNanite()
```

<a id="sym-1458028"></a>

## FMassBaseStaticMeshRenderStateHelper::IsForceDisableNanite

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 262 · function

```
bool FMassBaseStaticMeshRenderStateHelper::IsForceDisableNanite() const
```

AST · строки 262–265

```
264 Возвращает GetStaticMeshSceneProxyDesc().IsForceDisableNanite()
```

<a id="sym-1458029"></a>

## FMassBaseStaticMeshRenderStateHelper::IsForceNaniteForMasked

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 267 · function

```
bool FMassBaseStaticMeshRenderStateHelper::IsForceNaniteForMasked() const
```

AST · строки 267–270

```
269 Возвращает GetStaticMeshSceneProxyDesc().IsForceNaniteForMasked()
```

<a id="sym-1458030"></a>

## FMassBaseStaticMeshRenderStateHelper::GetForcedLodModel

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 272 · function

```
int32 FMassBaseStaticMeshRenderStateHelper::GetForcedLodModel() const
```

AST · строки 272–275

```
274 Возвращает GetStaticMeshSceneProxyDesc().GetForcedLodModel()
```

<a id="sym-1458031"></a>

## FMassBaseStaticMeshRenderStateHelper::GetOverrideMinLOD

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 277 · function

```
bool FMassBaseStaticMeshRenderStateHelper::GetOverrideMinLOD() const
```

AST · строки 277–280

```
279 Возвращает GetStaticMeshSceneProxyDesc().bOverrideMinLOD
```

<a id="sym-1458032"></a>

## FMassBaseStaticMeshRenderStateHelper::GetMinLOD

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 282 · function

```
int32 FMassBaseStaticMeshRenderStateHelper::GetMinLOD() const
```

AST · строки 282–285

```
284 Возвращает GetStaticMeshSceneProxyDesc().MinLOD
```

<a id="sym-1458033"></a>

## FMassBaseStaticMeshRenderStateHelper::GetForceNaniteForMasked

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 287 · function

```
bool FMassBaseStaticMeshRenderStateHelper::GetForceNaniteForMasked() const
```

AST · строки 287–290

```
289 Возвращает GetStaticMeshSceneProxyDesc().bForceNaniteForMasked
```

<a id="sym-1458034"></a>

## FMassBaseStaticMeshRenderStateHelper::GetWorldPositionOffsetDisableDistance

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 292 · function

```
int32 FMassBaseStaticMeshRenderStateHelper::GetWorldPositionOffsetDisableDistance() const
```

AST · строки 292–295

```
294 Возвращает GetStaticMeshSceneProxyDesc().GetWorldPositionOffsetDisableDistance()
```

<a id="sym-1458035"></a>

## FMassBaseStaticMeshRenderStateHelper::GetNanitePixelProgrammableDistance

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 297 · function

```
float FMassBaseStaticMeshRenderStateHelper::GetNanitePixelProgrammableDistance() const
```

AST · строки 297–300

```
299 Возвращает GetStaticMeshSceneProxyDesc().GetNanitePixelProgrammableDistance()
```

<a id="sym-1458036"></a>

## FMassBaseStaticMeshRenderStateHelper::EvaluateWorldPositionOffsetInRayTracing

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 302 · function

```
bool FMassBaseStaticMeshRenderStateHelper::EvaluateWorldPositionOffsetInRayTracing() const
```

AST · строки 302–305

```
304 Возвращает GetStaticMeshSceneProxyDesc().EvaluateWorldPositionOffsetInRayTracing()
```

<a id="sym-1458037"></a>

## FMassBaseStaticMeshRenderStateHelper::IsDisplayNaniteFallbackMesh

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 308 · function

```
bool FMassBaseStaticMeshRenderStateHelper::IsDisplayNaniteFallbackMesh() const
```

AST · строки 308–311

```
310 Возвращает GetStaticMeshSceneProxyDesc().IsDisplayNaniteFallbackMesh()
```

<a id="sym-1458038"></a>

## FMassBaseStaticMeshRenderStateHelper::CollectPSOPrecacheData

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 316 · function

```
void FMassBaseStaticMeshRenderStateHelper::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

AST · строки 316–320

```
317 Пустое тело функции.
```

<a id="sym-1458039"></a>

## FMassStaticMeshRenderStateHelper::FMassStaticMeshRenderStateHelper

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 326 · function

```
FMassStaticMeshRenderStateHelper::FMassStaticMeshRenderStateHelper(FMassEntityHandle InEntityHandle,TNotNull<FMassEntityManager * > InEntityManager,const FMassRenderPrimitiveFragment & RenderPrimitiveFragment,const FMassOverrideMaterialsFragment * OverrideMaterialsFragment,const FMassRenderStaticMeshFragment & RenderStaticMeshFragment)
```

AST · строки 326–329

```
327 Инициализирует — : Super(InEntityHandle, InEntityManager, RenderPrimitiveFragment, OverrideMaterialsFragment)
328 Пустое тело функции.
```

<a id="sym-1458040"></a>

## FMassStaticMeshRenderStateHelper::GetRenderStaticMeshFragment

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 331 · function

```
const FMassRenderStaticMeshFragment & FMassStaticMeshRenderStateHelper::GetRenderStaticMeshFragment() const
```

Границы Ctags · строки 331–334

```
333 Возвращает GetEntityManager().GetFragmentDataChecked<FMassRenderStaticMeshFragment>(EntityHandle)
```

<a id="sym-1458041"></a>

## FMassStaticMeshRenderStateHelper::GetMutableRenderStaticMeshFragment

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 336 · function

```
FMassRenderStaticMeshFragment & FMassStaticMeshRenderStateHelper::GetMutableRenderStaticMeshFragment()
```

Границы Ctags · строки 336–339

```
338 Возвращает GetEntityManager().GetFragmentDataChecked<FMassRenderStaticMeshFragment>(EntityHandle)
```

<a id="sym-1458042"></a>

## FMassStaticMeshRenderStateHelper::GetSceneProxyDesc

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 341 · function

```
FPrimitiveSceneProxyDesc & FMassStaticMeshRenderStateHelper::GetSceneProxyDesc()
```

Возвращает результат GetStaticMeshSceneProxyDesc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 341–344

```
343 Возвращает GetStaticMeshSceneProxyDesc()
```

<a id="sym-1458043"></a>

## FMassStaticMeshRenderStateHelper::GetSceneProxyDesc

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 346 · function

```
const FPrimitiveSceneProxyDesc & FMassStaticMeshRenderStateHelper::GetSceneProxyDesc() const
```

Возвращает результат GetStaticMeshSceneProxyDesc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 346–349

```
348 Возвращает GetStaticMeshSceneProxyDesc()
```

<a id="sym-1458044"></a>

## FMassStaticMeshRenderStateHelper::GetStaticMeshSceneProxyDesc

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 351 · function

```
FStaticMeshSceneProxyDesc & FMassStaticMeshRenderStateHelper::GetStaticMeshSceneProxyDesc()
```

Границы Ctags · строки 351–356

```
353 Объявляет — FMassRenderStaticMeshFragment& RenderStaticMeshFragment = GetMutableRenderStaticMeshFragment();
354 Вызывает checkf(RenderStaticMeshFragment.StaticMeshSceneProxyDesc, TEXT("Expecting a valid scene proxy desc"))
355 Возвращает *RenderStaticMeshFragment.StaticMeshSceneProxyDesc
```

<a id="sym-1458045"></a>

## FMassStaticMeshRenderStateHelper::GetStaticMeshSceneProxyDesc

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.cpp, строка 358 · function

```
const FStaticMeshSceneProxyDesc & FMassStaticMeshRenderStateHelper::GetStaticMeshSceneProxyDesc() const
```

Границы Ctags · строки 358–363

```
360 Объявляет — const FMassRenderStaticMeshFragment& RenderStaticMeshFragment = GetRenderStaticMeshFragment();
361 Вызывает checkf(RenderStaticMeshFragment.StaticMeshSceneProxyDesc, TEXT("Expecting a valid scene proxy desc"))
362 Возвращает *RenderStaticMeshFragment.StaticMeshSceneProxyDesc
```

<a id="sym-1458046"></a>

## FMassBaseStaticMeshRenderStateHelper::FMassBaseStaticMeshRenderStateHelper

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 25 · prototype

```
FMassBaseStaticMeshRenderStateHelper::FMassBaseStaticMeshRenderStateHelper(FMassEntityHandle InEntityHandle,TNotNull<FMassEntityManager * > InEntityManager,const FMassRenderPrimitiveFragment & RenderPrimitiveFragment,const FMassOverrideMaterialsFragment * OverrideMaterialsFragment)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458003)

<a id="sym-1458047"></a>

## FMassBaseStaticMeshRenderStateHelper::~FMassBaseStaticMeshRenderStateHelper

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 26 · prototype

```
FMassBaseStaticMeshRenderStateHelper::~FMassBaseStaticMeshRenderStateHelper()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1458048"></a>

## FMassBaseStaticMeshRenderStateHelper::GetCollisionResponseToChannels

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 28 · prototype

```
const FCollisionResponseContainer & FMassBaseStaticMeshRenderStateHelper::GetCollisionResponseToChannels() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458008)

<a id="sym-1458049"></a>

## FMassBaseStaticMeshRenderStateHelper::GetNaniteAuditMaterial

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 29 · prototype

```
UMaterialInterface * FMassBaseStaticMeshRenderStateHelper::GetNaniteAuditMaterial(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458009)

<a id="sym-1458050"></a>

## FMassBaseStaticMeshRenderStateHelper::GetNaniteResources

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 30 · prototype

```
const Nanite::FResources * FMassBaseStaticMeshRenderStateHelper::GetNaniteResources() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458004)

<a id="sym-1458051"></a>

## FMassBaseStaticMeshRenderStateHelper::HasValidNaniteData

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 31 · prototype

```
bool FMassBaseStaticMeshRenderStateHelper::HasValidNaniteData() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458013)

<a id="sym-1458052"></a>

## FMassBaseStaticMeshRenderStateHelper::UseNaniteOverrideMaterials

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 32 · prototype

```
bool FMassBaseStaticMeshRenderStateHelper::UseNaniteOverrideMaterials(bool bDoingMaterialAudit) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458010)

<a id="sym-1458053"></a>

## FMassBaseStaticMeshRenderStateHelper::ShouldCreateNaniteProxy

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 33 · prototype

```
bool FMassBaseStaticMeshRenderStateHelper::ShouldCreateNaniteProxy(Nanite::FMaterialAudit * OutNaniteMaterials) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458011)

<a id="sym-1458054"></a>

## FMassBaseStaticMeshRenderStateHelper::AdditionalStatObject

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 34 · prototype

```
UObject const * FMassBaseStaticMeshRenderStateHelper::AdditionalStatObject() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458024)

<a id="sym-1458055"></a>

## FMassBaseStaticMeshRenderStateHelper::IsReverseCulling

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 35 · prototype

```
bool FMassBaseStaticMeshRenderStateHelper::IsReverseCulling() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458026)

<a id="sym-1458056"></a>

## FMassBaseStaticMeshRenderStateHelper::IsDisallowNanite

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 36 · prototype

```
bool FMassBaseStaticMeshRenderStateHelper::IsDisallowNanite() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458027)

<a id="sym-1458057"></a>

## FMassBaseStaticMeshRenderStateHelper::IsForceDisableNanite

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 37 · prototype

```
bool FMassBaseStaticMeshRenderStateHelper::IsForceDisableNanite() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458028)

<a id="sym-1458058"></a>

## FMassBaseStaticMeshRenderStateHelper::IsForceNaniteForMasked

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 38 · prototype

```
bool FMassBaseStaticMeshRenderStateHelper::IsForceNaniteForMasked() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458029)

<a id="sym-1458059"></a>

## FMassBaseStaticMeshRenderStateHelper::GetForcedLodModel

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 39 · prototype

```
int32 FMassBaseStaticMeshRenderStateHelper::GetForcedLodModel() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458030)

<a id="sym-1458060"></a>

## FMassBaseStaticMeshRenderStateHelper::GetOverrideMinLOD

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 40 · prototype

```
bool FMassBaseStaticMeshRenderStateHelper::GetOverrideMinLOD() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458031)

<a id="sym-1458061"></a>

## FMassBaseStaticMeshRenderStateHelper::GetMinLOD

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 41 · prototype

```
int32 FMassBaseStaticMeshRenderStateHelper::GetMinLOD() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458032)

<a id="sym-1458062"></a>

## FMassBaseStaticMeshRenderStateHelper::GetForceNaniteForMasked

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 42 · prototype

```
bool FMassBaseStaticMeshRenderStateHelper::GetForceNaniteForMasked() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458033)

<a id="sym-1458063"></a>

## FMassBaseStaticMeshRenderStateHelper::GetWorldPositionOffsetDisableDistance

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 43 · prototype

```
int32 FMassBaseStaticMeshRenderStateHelper::GetWorldPositionOffsetDisableDistance() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458034)

<a id="sym-1458064"></a>

## FMassBaseStaticMeshRenderStateHelper::GetNanitePixelProgrammableDistance

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 44 · prototype

```
float FMassBaseStaticMeshRenderStateHelper::GetNanitePixelProgrammableDistance() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458035)

<a id="sym-1458065"></a>

## FMassBaseStaticMeshRenderStateHelper::EvaluateWorldPositionOffsetInRayTracing

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 45 · prototype

```
bool FMassBaseStaticMeshRenderStateHelper::EvaluateWorldPositionOffsetInRayTracing() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458036)

<a id="sym-1458066"></a>

## FMassBaseStaticMeshRenderStateHelper::IsDisplayNaniteFallbackMesh

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 47 · prototype

```
bool FMassBaseStaticMeshRenderStateHelper::IsDisplayNaniteFallbackMesh() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458037)

<a id="sym-1458067"></a>

## FMassBaseStaticMeshRenderStateHelper::OnMeshRebuild

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 52 · function

```
void FMassBaseStaticMeshRenderStateHelper::OnMeshRebuild(bool bRenderDataChanged)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1458068"></a>

## FMassBaseStaticMeshRenderStateHelper::PreStaticMeshCompilation

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 53 · function

```
void FMassBaseStaticMeshRenderStateHelper::PreStaticMeshCompilation()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1458069"></a>

## FMassBaseStaticMeshRenderStateHelper::PostStaticMeshCompilation

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 54 · prototype

```
void FMassBaseStaticMeshRenderStateHelper::PostStaticMeshCompilation()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458021)

<a id="sym-1458070"></a>

## FMassBaseStaticMeshRenderStateHelper::GetStaticMesh

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 56 · prototype

```
UStaticMesh * FMassBaseStaticMeshRenderStateHelper::GetStaticMesh() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458022)

<a id="sym-1458071"></a>

## FMassBaseStaticMeshRenderStateHelper::GetPrimitiveComponentInterface

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 57 · prototype

```
IPrimitiveComponent * FMassBaseStaticMeshRenderStateHelper::GetPrimitiveComponentInterface()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458023)

<a id="sym-1458072"></a>

## FMassBaseStaticMeshRenderStateHelper::GetMaterial

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 61 · prototype

```
UMaterialInterface * FMassBaseStaticMeshRenderStateHelper::GetMaterial(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458007)

Комментарий исходника

```
~ Begin FMassPrimitiveRenderStateHelper interface
```

<a id="sym-1458073"></a>

## FMassBaseStaticMeshRenderStateHelper::GetNumMaterials

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 62 · prototype

```
int32 FMassBaseStaticMeshRenderStateHelper::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458006)

<a id="sym-1458074"></a>

## FMassBaseStaticMeshRenderStateHelper::GetUsedMaterials

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 63 · prototype

```
void FMassBaseStaticMeshRenderStateHelper::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458018)

<a id="sym-1458075"></a>

## FMassBaseStaticMeshRenderStateHelper::NotifyRenderStateChanged

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 65 · prototype

```
void FMassBaseStaticMeshRenderStateHelper::NotifyRenderStateChanged()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458005)

<a id="sym-1458076"></a>

## FMassBaseStaticMeshRenderStateHelper::ResetSceneProxyDescUnsupportedProperties

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 71 · prototype

```
void FMassBaseStaticMeshRenderStateHelper::ResetSceneProxyDescUnsupportedProperties()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458014)

Комментарий исходника

```
~ Begin FMassPrimitiveRenderStateHelper interface
```

<a id="sym-1458077"></a>

## FMassBaseStaticMeshRenderStateHelper::InitializeSceneProxyDescDynamicProperties

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 72 · prototype

```
void FMassBaseStaticMeshRenderStateHelper::InitializeSceneProxyDescDynamicProperties()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458015)

<a id="sym-1458078"></a>

## FMassBaseStaticMeshRenderStateHelper::CreateSceneProxy

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 73 · prototype

```
FPrimitiveSceneProxy * FMassBaseStaticMeshRenderStateHelper::CreateSceneProxy(ESceneProxyCreationError * OutError=nullptr)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458016)

<a id="sym-1458079"></a>

## FMassBaseStaticMeshRenderStateHelper::GetOverlayMaterial

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 77 · prototype

```
UMaterialInterface * FMassBaseStaticMeshRenderStateHelper::GetOverlayMaterial() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458025)

Комментарий исходника

```
~ Begin FMassMeshRenderStateHelper interface
```

<a id="sym-1458080"></a>

## FMassBaseStaticMeshRenderStateHelper::GetComponentMaterialSlotsOverlayMaterial

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 78 · prototype

```
const TArray<TObjectPtr<UMaterialInterface>> & FMassBaseStaticMeshRenderStateHelper::GetComponentMaterialSlotsOverlayMaterial() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458020)

<a id="sym-1458081"></a>

## FMassBaseStaticMeshRenderStateHelper::GetDefaultMaterialSlotsOverlayMaterial

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 79 · prototype

```
void FMassBaseStaticMeshRenderStateHelper::GetDefaultMaterialSlotsOverlayMaterial(TArray<TObjectPtr<UMaterialInterface>> & OutMaterialSlotOverlayMaterials) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458019)

<a id="sym-1458082"></a>

## FMassBaseStaticMeshRenderStateHelper::GetStaticMeshSceneProxyDesc

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 82 · prototype

```
FStaticMeshSceneProxyDesc & FMassBaseStaticMeshRenderStateHelper::GetStaticMeshSceneProxyDesc()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1458083"></a>

## FMassBaseStaticMeshRenderStateHelper::GetStaticMeshSceneProxyDesc

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 83 · prototype

```
const FStaticMeshSceneProxyDesc & FMassBaseStaticMeshRenderStateHelper::GetStaticMeshSceneProxyDesc() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1458084"></a>

## FMassBaseStaticMeshRenderStateHelper::CreateStaticMeshSceneProxy

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 84 · prototype

```
FPrimitiveSceneProxy * FMassBaseStaticMeshRenderStateHelper::CreateStaticMeshSceneProxy(const Nanite::FMaterialAudit & NaniteMaterials,bool bCreateNanite)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458017)

<a id="sym-1458085"></a>

## FMassBaseStaticMeshRenderStateHelper::GetMaterial

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 85 · prototype

```
UMaterialInterface * FMassBaseStaticMeshRenderStateHelper::GetMaterial(int32 MaterialIndex,bool bDoingNaniteMaterialAudit) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458012)

<a id="sym-1458086"></a>

## FMassBaseStaticMeshRenderStateHelper::CollectPSOPrecacheData

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 87 · prototype

```
void FMassBaseStaticMeshRenderStateHelper::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458038)

<a id="sym-1458087"></a>

## FMassStaticMeshRenderStateHelper::FMassStaticMeshRenderStateHelper

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 104 · prototype

```
FMassStaticMeshRenderStateHelper::FMassStaticMeshRenderStateHelper(FMassEntityHandle InEntityHandle,TNotNull<FMassEntityManager * > InEntityManager,const FMassRenderPrimitiveFragment & RenderPrimitiveFragment,const FMassOverrideMaterialsFragment * OverrideMaterialsFragment,const FMassRenderStaticMeshFragment & RenderStaticMeshFragment)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458039)

<a id="sym-1458088"></a>

## FMassStaticMeshRenderStateHelper::~FMassStaticMeshRenderStateHelper

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 105 · prototype

```
FMassStaticMeshRenderStateHelper::~FMassStaticMeshRenderStateHelper()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1458089"></a>

## FMassStaticMeshRenderStateHelper::GetRenderStaticMeshFragment

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 108 · prototype

```
const FMassRenderStaticMeshFragment & FMassStaticMeshRenderStateHelper::GetRenderStaticMeshFragment() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458040)

Комментарий исходника

```
StaticMesh Fragments helpers
```

<a id="sym-1458090"></a>

## FMassStaticMeshRenderStateHelper::GetMutableRenderStaticMeshFragment

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 109 · prototype

```
FMassRenderStaticMeshFragment & FMassStaticMeshRenderStateHelper::GetMutableRenderStaticMeshFragment()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458041)

<a id="sym-1458091"></a>

## FMassStaticMeshRenderStateHelper::GetSceneProxyDesc

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 113 · prototype

```
FPrimitiveSceneProxyDesc & FMassStaticMeshRenderStateHelper::GetSceneProxyDesc()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458042)

Комментарий исходника

```
~ Begin FMassPrimitiveRenderStateHelper interface
```

<a id="sym-1458092"></a>

## FMassStaticMeshRenderStateHelper::GetSceneProxyDesc

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 114 · prototype

```
const FPrimitiveSceneProxyDesc & FMassStaticMeshRenderStateHelper::GetSceneProxyDesc() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458043)

<a id="sym-1458093"></a>

## FMassStaticMeshRenderStateHelper::GetStaticMeshSceneProxyDesc

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 118 · prototype

```
FStaticMeshSceneProxyDesc & FMassStaticMeshRenderStateHelper::GetStaticMeshSceneProxyDesc()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458044)

Комментарий исходника

```
~ Begin FMassBaseStaticMeshRenderStateHelper interface
```

<a id="sym-1458094"></a>

## FMassStaticMeshRenderStateHelper::GetStaticMeshSceneProxyDesc

Source/Runtime/Mass/MassEngine/Private/Mesh/MassStaticMeshRenderStateHelper.h, строка 119 · prototype

```
const FStaticMeshSceneProxyDesc & FMassStaticMeshRenderStateHelper::GetStaticMeshSceneProxyDesc() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458045)

<a id="sym-1458095"></a>

## UMassPhysicsBodyInstancesBatcher::UMassPhysicsBodyInstancesBatcher

Source/Runtime/Mass/MassEngine/Private/RigidBody/MassPhysicsProcessors.cpp, строка 34 · function

```
UMassPhysicsBodyInstancesBatcher::UMassPhysicsBodyInstancesBatcher(const FObjectInitializer & ObjectInitializer)
```

AST · строки 34–42

```
35 Инициализирует — : Super(ObjectInitializer) , EntityQuery(*this)
38 Записывает в bRequiresGameThreadExecution значение false
40 Записывает в ExecutionFlags значение static_cast<int32>(EProcessorExecutionFlags::AllWorldModes)
41 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::SetupBatchedInitializations
```

<a id="sym-1458096"></a>

## UMassPhysicsBodyInstancesBatcher::ConfigureQueries

Source/Runtime/Mass/MassEngine/Private/RigidBody/MassPhysicsProcessors.cpp, строка 44 · function

```
void UMassPhysicsBodyInstancesBatcher::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 44–60

```
46 Вызывает EntityQuery.AddConstSharedRequirement<FMassStaticMeshFragment>()
47 Вызывает EntityQuery.AddConstSharedRequirement<FMassPhysicsCollisionSettingsFragment>()
49 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
50 Вызывает EntityQuery.AddRequirement<FMassPhysicsBodyInstanceFragment>(EMassFragmentAccess::ReadWrite)
53 Вызывает EntityQuery.AddTagRequirement<FMassPhysicsBodyInstanceInitializedTag>(EMassFragmentPresence::None)
56 Объявляет — FMassElementBitSet Bitset;
57 Вызывает Bitset.Add<FMassPhysicsBodyInstancesInitializationRequestFragment>()
58 Записывает в BatchInitializationRequestArchetype значение EntityManager->CreateArchetype(Bitset, FMassArchetypeCreationParams{ "PhysicsBodyBatchInitializationRequest" })
59 Вызывает ProcessorEntityCreationRequirements.AddCreatedArchetype(Bitset)
```

<a id="sym-1458097"></a>

## UMassPhysicsBodyInstancesBatcher::Execute

Source/Runtime/Mass/MassEngine/Private/RigidBody/MassPhysicsProcessors.cpp, строка 62 · function

```
void UMassPhysicsBodyInstancesBatcher::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext)
```

AST · строки 62–230

```
64 Объявляет — using namespace UE::MassEngine::Private;
66 Операция — struct FBatchInfo { const FMassStaticMeshFragment& StaticMeshFragment; uint32 SourceSharedFragmentHash = 0; uint32 InstanceCount = 0; uint32 CurrentInstanceIndex = 0; EBodyType BodyType = EBodyType::Static; }
75 Операция — struct FBatches { const FMassPhysicsCollisionSettingsFragment* CollisionSettingsFragment = nullptr; TArray<FBatchInfo> BatchInfos; TArray<FMassEntityHandle> CreatedRequestEntities; }
82 Объявляет — TArray<FBatches> Batches;
84 Объявляет — auto RetrieveBatchInfo = [&Batches](const FMassStaticMeshFragment& StaticMeshFragment , const FMassPhysicsCollisionSettingsFragment* CollisionSettingsFragment , const EBodyType BodyType , const bool bCreateIfNotFound , FMassEntityHandle* OutRequestEntity = nullptr) -> FBatchInfo* { FBatches* Batch = Batches.FindByPredicate([CollisionSettingsFragment](const FBatches& Batch) { return Batch.CollisionSettingsFragment == CollisionSettingsFragment; }); if (Batch == nullptr) { if (!bCreateIfNotFound) { return nullptr; } Batch = &Batches.Emplace_GetRef(CollisionSettingsFragment); } // Build the source shared fragment hash FHashBuilder HashBuilder; HashBuilder << &StaticMeshFragment << BodyType; // Find if the batch info already exists, if not add it FBatchInfo* BatchInfo; int32 Index = Batch->BatchInfos.IndexOfByPredicate([Hash = HashBuilder.GetHash()](const FBatchInfo& EntityInfo) { return EntityInfo.SourceSharedFragmentHash == Hash; }); if (Index == INDEX_NONE) { if (!bCreateIfNotFound) { return nullptr; } Index = Batch->BatchInfos.Num(); BatchInfo = &Batch->BatchInfos.Emplace_GetRef(FBatchInfo{.StaticMeshFragment = StaticMeshFragment, .SourceSharedFragmentHash = HashBuilder.GetHash()}); BatchInfo->BodyType = BodyType; } else { BatchInfo = &Batch->BatchInfos[Index]; } if (OutRequestEntity) { checkf(Index < Batch->CreatedRequestEntities.Num(), TEXT("Expecting all the entities to be created at this point")); *OutRequestEntity = Batch->CreatedRequestEntities[Index]; } return BatchInfo; };
132 Вызывает EntityQuery.ForEachEntityChunk(ExecutionContext, [&RetrieveBatchInfo](const FMassExecutionContext& Context) { const FMassStaticMeshFragment& StaticMeshFragment = Context.GetConstSharedFragment<FMassStaticMeshFragment>(); const FMassPhysicsCollisionSettingsFragment* ColliderFragment = Context.GetConstSharedFragmentPtr<FMassPhysicsCollisionSettingsFragment>(); const EBodyType BodyType = Context.DoesArchetypeHaveTag<FMassPhysicsSimulatedBodyTag>() ? EBodyType::SimulatedDynamic : Context.DoesArchetypeHaveTag<FMassPhysicsDynamicBodyTag>() ? EBodyType::NonSimulatedDynamic : EBodyType::Static; // Find the batch matching the shared fragment FBatchInfo* BatchInfo = RetrieveBatchInfo(StaticMeshFragment, ColliderFragment, BodyType, /*bCreateIfNotFound*/true); checkf(BatchInfo, TEXT("Expecting the batch to be created")); BatchInfo->InstanceCount += Context.GetNumEntities(); })
152 Перебор — for (FBatches& Batch : Batches)
154   Вызывает ExecutionContext.BatchCreateEntities(BatchInitializationRequestArchetype, Batch.BatchInfos.Num(), Batch.CreatedRequestEntities)
158 Вызывает EntityQuery.ForEachEntityChunk(ExecutionContext, [this, &RetrieveBatchInfo](FMassExecutionContext& Context) { const FMassStaticMeshFragment& StaticMeshFragment = Context.GetConstSharedFragment<FMassStaticMeshFragment>(); const FMassPhysicsCollisionSettingsFragment* ColliderFragment = Context.GetConstSharedFragmentPtr<FMassPhysicsCollisionSettingsFragment>(); const TConstArrayView<FTransformFragment> TransformFragments = Context.GetFragmentView<FTransformFragment>(); const TArrayView<FMassPhysicsBodyInstanceFragment> BodyInstanceFragments = Context.GetMutableFragmentView<FMassPhysicsBodyInstanceFragment>(); const bool bSimulated = Context.DoesArchetypeHaveTag<FMassPhysicsSimulatedBodyTag>(); const bool bDynamic = Context.DoesArchetypeHaveTag<FMassPhysicsDynamicBodyTag>(); const EBodyType BodyType = bSimulated ? EBodyType::SimulatedDynamic : bDynamic ? EBodyType::NonSimulatedDynamic : EBodyType::Static; FMassEntityHandle RequestEntityHandle; FBatchInfo* BatchInfo = RetrieveBatchInfo(StaticMeshFragment, ColliderFragment, BodyType, /*bCreateIfNotFound*/false, &RequestEntityHandle); checkf(BatchInfo, TEXT("Expecting the batch to be created")); checkf(BatchInfo->BodyType == BodyType, TEXT("Expecting the batch to be created")); uint32& InstanceIndex = BatchInfo->CurrentInstanceIndex; const FMassEntityManager& EntityManager = Context.GetEntityManagerChecked(); FMassPhysicsBodyInstancesInitializationRequestFragment& RequestFragment = EntityManager.GetFragmentDataChecked<FMassPhysicsBodyInstancesInitializationRequestFragment>(RequestEntityHandle); RequestFragment.StaticMesh = BatchInfo->StaticMeshFragment.Mesh; RequestFragment.Transforms.Reserve(BatchInfo->InstanceCount); RequestFragment.InstanceBodies.Reserve(BatchInfo->InstanceCount); RequestFragment.ChaosUserDefinedEntity.Reserve(BatchInfo->InstanceCount); RequestFragment.bDynamic = BodyType != EBodyType::Static; UE_VLOG_UELOG(this, LogMassEngine, Log, TEXT("Created initialization request for %d %s body instances using mesh: %s") , BatchInfo->InstanceCount , bSimulated ? TEXT("simulated dynamic") : bDynamic ? TEXT("non-simulated dynamic") : TEXT("static") , *GetPathNameSafe(BatchInfo->StaticMeshFragment.Mesh.Get())); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { ensureMsgf(!BodyInstanceFragments[*EntityIt].BodyInstanceOwnerObject.IsExplicitlyNull(), TEXT("BodyInstanceOwnerObject is required to determine the validity of the raw pointers")); if (BodyInstanceFragments[*EntityIt].BodyInstanceOwnerObject.IsValid()) { verifyf(RequestFragment.Transforms.Add(TransformFragments[*EntityIt].GetTransform()) == InstanceIndex , TEXT("Expecting the added index to match the current instance")); // Fragment created from serialized data need to create the body if (!BodyInstanceFragments[*EntityIt].BodyInstance.IsValid()) { BodyInstanceFragments[*EntityIt].BodyInstance = MakeShared<FBodyInstance>(); // @todo: ChaosUserDefinedEntity is currently not required for "mass-only" version } verifyf(RequestFragment.InstanceBodies.Add(BodyInstanceFragments[*EntityIt].BodyInstance) == InstanceIndex , TEXT("Expecting the added index to match the current instance")); verifyf(RequestFragment.ChaosUserDefinedEntity.Add(BodyInstanceFragments[*EntityIt].ChaosUserDefinedEntity) == InstanceIndex , TEXT("Expecting the added index to match the current instance")); ensure(bSimulated == RequestFragment.InstanceBodies[InstanceIndex]->bSimulatePhysics); InstanceIndex++; } else { UE_LOG(LogMassEngine, Warning, TEXT("Skipped instance: BodyInstanceOwnerObject is no longer valid. Removing stale fragment.")); Context.Defer().RemoveFragment<FMassPhysicsBodyInstanceFragment>(Context.GetEntity(*EntityIt)); } // Tag unconditionally to exclude from future Batcher runs. // For valid entities this marks a successful batch; for stale-owner // entities this prevents an infinite retry (the owner is destroyed and IsValid() will never return true again). Context.Defer().AddTag<FMassPhysicsBodyInstanceInitializedTag>(Context.GetEntity(*EntityIt)); } })
```

<a id="sym-1458098"></a>

## UMassPhysicsBodyInstancesBatcher::Execute::__anon9e0992850102

Source/Runtime/Mass/MassEngine/Private/RigidBody/MassPhysicsProcessors.cpp, строка 90 · function

```
FBatchInfo * UMassPhysicsBodyInstancesBatcher::Execute::__anon9e0992850102(const FMassStaticMeshFragment& StaticMeshFragment , const FMassPhysicsCollisionSettingsFragment* CollisionSettingsFragment , const EBodyType BodyType , const bool bCreateIfNotFound , FMassEntityHandle* OutRequestEntity = nullptr)
```

Лямбда AST · строки 90–129

```
85 Захват лямбды — [&Batches]
91 Объявляет — FBatches* Batch = Batches.FindByPredicate([CollisionSettingsFragment](const FBatches& Batch) { return Batch.CollisionSettingsFragment == CollisionSettingsFragment; });
92 Если (Batch == nullptr)
94   Если (!bCreateIfNotFound)
96     Возвращает nullptr
98   Записывает в Batch значение &Batches.Emplace_GetRef(CollisionSettingsFragment)
102 Объявляет — FHashBuilder HashBuilder;
103 Операция — HashBuilder << &StaticMeshFragment << BodyType
106 Объявляет — FBatchInfo* BatchInfo;
107 Объявляет — int32 Index = Batch->BatchInfos.IndexOfByPredicate([Hash = HashBuilder.GetHash()](const FBatchInfo& EntityInfo) { return EntityInfo.SourceSharedFragmentHash == Hash; });
108 Если (Index == INDEX_NONE)
110   Если (!bCreateIfNotFound)
112     Возвращает nullptr
114   Записывает в Index значение Batch->BatchInfos.Num()
115   Записывает в BatchInfo значение &Batch->BatchInfos.Emplace_GetRef(FBatchInfo{.StaticMeshFragment = StaticMeshFragment, .SourceSharedFragmentHash = HashBuilder.GetHash()})
116   Записывает в BatchInfo->BodyType значение BodyType
118 Иначе
120   Записывает в BatchInfo значение &Batch->BatchInfos[Index]
123 Если (OutRequestEntity)
125   Вызывает checkf(Index < Batch->CreatedRequestEntities.Num(), TEXT("Expecting all the entities to be created at this point"))
126   Записывает в *OutRequestEntity значение Batch->CreatedRequestEntities[Index]
128 Возвращает BatchInfo
```

<a id="sym-1458099"></a>

## UMassPhysicsBodyInstancesBatcher::Execute::__anon9e0992850102::__anon9e0992850202

Source/Runtime/Mass/MassEngine/Private/RigidBody/MassPhysicsProcessors.cpp, строка 91 · function

```
UMassPhysicsBodyInstancesBatcher::Execute::__anon9e0992850102::__anon9e0992850202(const FBatches& Batch)
```

Лямбда AST · строки 91–91

```
91 Захват лямбды — [CollisionSettingsFragment]
91 Возвращает Batch.CollisionSettingsFragment == CollisionSettingsFragment
```

<a id="sym-1458100"></a>

## UMassPhysicsBodyInstancesBatcher::Execute::__anon9e0992850102::__anon9e0992850302

Source/Runtime/Mass/MassEngine/Private/RigidBody/MassPhysicsProcessors.cpp, строка 107 · function

```
UMassPhysicsBodyInstancesBatcher::Execute::__anon9e0992850102::__anon9e0992850302(const FBatchInfo& EntityInfo)
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — [Hash = HashBuilder.GetHash()]
107 Возвращает EntityInfo.SourceSharedFragmentHash == Hash
```

<a id="sym-1458101"></a>

## UMassPhysicsBodyInstancesBatcher::Execute::__anon9e0992850402

Source/Runtime/Mass/MassEngine/Private/RigidBody/MassPhysicsProcessors.cpp, строка 134 · function

```
UMassPhysicsBodyInstancesBatcher::Execute::__anon9e0992850402(const FMassExecutionContext& Context)
```

Лямбда AST · строки 134–149

```
133 Захват лямбды — [&RetrieveBatchInfo]
135 Объявляет — const FMassStaticMeshFragment& StaticMeshFragment = Context.GetConstSharedFragment<FMassStaticMeshFragment>();
136 Объявляет — const FMassPhysicsCollisionSettingsFragment* ColliderFragment = Context.GetConstSharedFragmentPtr<FMassPhysicsCollisionSettingsFragment>();
138 Объявляет — const EBodyType BodyType = Context.DoesArchetypeHaveTag<FMassPhysicsSimulatedBodyTag>() ? EBodyType::SimulatedDynamic : Context.DoesArchetypeHaveTag<FMassPhysicsDynamicBodyTag>() ? EBodyType::NonSimulatedDynamic : EBodyType::Static;
146 Объявляет — FBatchInfo* BatchInfo = RetrieveBatchInfo(StaticMeshFragment, ColliderFragment, BodyType, /*bCreateIfNotFound*/true);
147 Вызывает checkf(BatchInfo, TEXT("Expecting the batch to be created"))
148 Обновляет BatchInfo->InstanceCount операцией += с Context.GetNumEntities()
```

<a id="sym-1458102"></a>

## UMassPhysicsBodyInstancesBatcher::Execute::__anon9e0992850502

Source/Runtime/Mass/MassEngine/Private/RigidBody/MassPhysicsProcessors.cpp, строка 160 · function

```
UMassPhysicsBodyInstancesBatcher::Execute::__anon9e0992850502(FMassExecutionContext& Context)
```

Лямбда AST · строки 160–229

```
159 Захват лямбды — [this, &RetrieveBatchInfo]
161 Объявляет — const FMassStaticMeshFragment& StaticMeshFragment = Context.GetConstSharedFragment<FMassStaticMeshFragment>();
162 Объявляет — const FMassPhysicsCollisionSettingsFragment* ColliderFragment = Context.GetConstSharedFragmentPtr<FMassPhysicsCollisionSettingsFragment>();
163 Объявляет — const TConstArrayView<FTransformFragment> TransformFragments = Context.GetFragmentView<FTransformFragment>();
164 Объявляет — const TArrayView<FMassPhysicsBodyInstanceFragment> BodyInstanceFragments = Context.GetMutableFragmentView<FMassPhysicsBodyInstanceFragment>();
166 Объявляет — const bool bSimulated = Context.DoesArchetypeHaveTag<FMassPhysicsSimulatedBodyTag>();
167 Объявляет — const bool bDynamic = Context.DoesArchetypeHaveTag<FMassPhysicsDynamicBodyTag>();
169 Объявляет — const EBodyType BodyType = bSimulated ? EBodyType::SimulatedDynamic : bDynamic ? EBodyType::NonSimulatedDynamic : EBodyType::Static;
174 Объявляет — FMassEntityHandle RequestEntityHandle;
175 Объявляет — FBatchInfo* BatchInfo = RetrieveBatchInfo(StaticMeshFragment, ColliderFragment, BodyType, /*bCreateIfNotFound*/false, &RequestEntityHandle);
176 Вызывает checkf(BatchInfo, TEXT("Expecting the batch to be created"))
177 Вызывает checkf(BatchInfo->BodyType == BodyType, TEXT("Expecting the batch to be created"))
178 Объявляет — uint32& InstanceIndex = BatchInfo->CurrentInstanceIndex;
180 Объявляет — const FMassEntityManager& EntityManager = Context.GetEntityManagerChecked();
182 Объявляет — FMassPhysicsBodyInstancesInitializationRequestFragment& RequestFragment = EntityManager.GetFragmentDataChecked<FMassPhysicsBodyInstancesInitializationRequestFragment>(RequestEntityHandle);
183 Записывает в RequestFragment.StaticMesh значение BatchInfo->StaticMeshFragment.Mesh
184 Вызывает RequestFragment.Transforms.Reserve(BatchInfo->InstanceCount)
185 Вызывает RequestFragment.InstanceBodies.Reserve(BatchInfo->InstanceCount)
186 Вызывает RequestFragment.ChaosUserDefinedEntity.Reserve(BatchInfo->InstanceCount)
187 Записывает в RequestFragment.bDynamic значение BodyType != EBodyType::Static
189 Вызывает UE_VLOG_UELOG(this, LogMassEngine, Log, TEXT("Created initialization request for %d %s body instances using mesh: %s") , BatchInfo->InstanceCount , bSimulated ? TEXT("simulated dynamic") : bDynamic ? TEXT("non-simulated dynamic") : TEXT("static") , *GetPathNameSafe(BatchInfo->StaticMeshFragment.Mesh.Get()))
194 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
196   Вызывает ensureMsgf(!BodyInstanceFragments[*EntityIt].BodyInstanceOwnerObject.IsExplicitlyNull(), TEXT("BodyInstanceOwnerObject is required to determine the validity of the raw pointers"))
197   Если (BodyInstanceFragments[*EntityIt].BodyInstanceOwnerObject.IsValid())
199     Вызывает verifyf(RequestFragment.Transforms.Add(TransformFragments[*EntityIt].GetTransform()) == InstanceIndex , TEXT("Expecting the added index to match the current instance"))
203     Если (!BodyInstanceFragments[*EntityIt].BodyInstance.IsValid())
205       Записывает в BodyInstanceFragments[*EntityIt].BodyInstance значение MakeShared<FBodyInstance>()
209     Вызывает verifyf(RequestFragment.InstanceBodies.Add(BodyInstanceFragments[*EntityIt].BodyInstance) == InstanceIndex , TEXT("Expecting the added index to match the current instance"))
212     Вызывает verifyf(RequestFragment.ChaosUserDefinedEntity.Add(BodyInstanceFragments[*EntityIt].ChaosUserDefinedEntity) == InstanceIndex , TEXT("Expecting the added index to match the current instance"))
215     Вызывает ensure(bSimulated == RequestFragment.InstanceBodies[InstanceIndex]->bSimulatePhysics)
216     Операция — InstanceIndex++
218   Иначе
220     Вызывает UE_LOG(LogMassEngine, Warning, TEXT("Skipped instance: BodyInstanceOwnerObject is no longer valid. Removing stale fragment."))
221     Вызывает Context.Defer().RemoveFragment<FMassPhysicsBodyInstanceFragment>(Context.GetEntity(*EntityIt))
227   Вызывает Context.Defer().AddTag<FMassPhysicsBodyInstanceInitializedTag>(Context.GetEntity(*EntityIt))
```

<a id="sym-1458103"></a>

## UMassPhysicsBodyInstancesBatchInitializer::UMassPhysicsBodyInstancesBatchInitializer

Source/Runtime/Mass/MassEngine/Private/RigidBody/MassPhysicsProcessors.cpp, строка 235 · function

```
UMassPhysicsBodyInstancesBatchInitializer::UMassPhysicsBodyInstancesBatchInitializer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 235–245

```
236 Инициализирует — : Super(ObjectInitializer) , EntityQuery(*this)
239 Записывает в bRequiresGameThreadExecution значение !FPhysScene::SupportsAsyncPhysicsStateCreation()
241 Записывает в ExecutionFlags значение static_cast<int32>(EProcessorExecutionFlags::AllWorldModes)
243 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::ProcessBatchedInitializations
244 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::SetupBatchedInitializations)
```

<a id="sym-1458104"></a>

## UMassPhysicsBodyInstancesBatchInitializer::ConfigureQueries

Source/Runtime/Mass/MassEngine/Private/RigidBody/MassPhysicsProcessors.cpp, строка 247 · function

```
void UMassPhysicsBodyInstancesBatchInitializer::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 247–250

```
249 Вызывает EntityQuery.AddRequirement<FMassPhysicsBodyInstancesInitializationRequestFragment>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-1458105"></a>

## UMassPhysicsBodyInstancesBatchInitializer::Execute

Source/Runtime/Mass/MassEngine/Private/RigidBody/MassPhysicsProcessors.cpp, строка 252 · function

```
void UMassPhysicsBodyInstancesBatchInitializer::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext)
```

AST · строки 252–442

```
254 Объявляет — using namespace UE::MassEngine::Private;
258 Вызывает EntityQuery.ForEachEntityChunk(ExecutionContext, [this](FMassExecutionContext& Context) { const TArrayView<FMassPhysicsBodyInstancesInitializationRequestFragment> RequestFragments = Context.GetMutableFragmentView<FMassPhysicsBodyInstancesInitializationRequestFragment>(); TRACE_CPUPROFILER_EVENT_SCOPE(UMassPhysicsBodyInstancesBatchInitializer::InitAllInstanceBodies); CSV_SCOPED_TIMING_STAT_EXCLUSIVE(UMassPhysicsBodyInstancesBatchInitializer); TArray<FMassEntityHandle> EntitiesToDestroy; EntitiesToDestroy.Reserve(Context.GetNumEntities()); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { EntitiesToDestroy.Add(Context.GetEntity(*EntityIt)); FMassPhysicsBodyInstancesInitializationRequestFragment& RequestFragment = RequestFragments[*EntityIt]; const int32 NumBodies = RequestFragment.InstanceBodies.Num(); if (!ensureMsgf(NumBodies > 0 , TEXT("Initialization request fragment was created with an empty list for body instances." " Make sure all code paths properly fill the request."))) { continue; } if (!ensureMsgf(RequestFragment.Transforms.Num() == NumBodies , TEXT("Initialization request fragment was created with an incorrect number of transforms. Expecting %d but has %d" " Make sure all code paths properly fill the request.") , NumBodies , RequestFragment.Transforms.Num())) { continue; } if (!ensureMsgf(!RequestFragment.StaticMesh.IsExplicitlyNull() , TEXT("Initialization request fragment was created without a valid mesh." " Make sure all code paths properly fill the request."))) { continue; } const UStaticMesh* Mesh = RequestFragment.StaticMesh.Get(); if (Mesh == nullptr) { UE_VLOG_UELOG(this, LogMassEngine, Log, TEXT("Specified mesh is no longer valid. Ignoring the request")); continue; } UBodySetup* BodySetup = Mesh->GetBodySetup(); if (BodySetup == nullptr) { UE_VLOG_UELOG(this, LogMassEngine, Log, TEXT("Invalid BodySetup in the specified mesh. Ignoring the request")); continue; } if (RequestFragment.BodyInstanceOwner.IsStale()) { UE_VLOG_UELOG(this, LogMassEngine, Log, TEXT("Specified instance's owner is no longer valid. Ignoring the request")); continue; } // Sanitized array does not contain any nulls TArray<FBodyInstance*> InstanceBodiesSanitized; InstanceBodiesSanitized.Reserve(NumBodies); TArray<FTransform> Transforms; Transforms.Reserve(NumBodies); EBodyType CommonBodyType = RequestFragment.bDynamic ? EBodyType::NonSimulatedDynamic : EBodyType::Static; for (int32 BodyIndex = 0; BodyIndex < NumBodies; ++BodyIndex) { if (const TSharedPtr<FBodyInstance>& Instance = RequestFragment.InstanceBodies[BodyIndex]) { if (Instance->bSimulatePhysics && CommonBodyType == EBodyType::NonSimulatedDynamic) { CommonBodyType = EBodyType::SimulatedDynamic; } ensure((CommonBodyType == UE::MassEngine::Private::EBodyType::Static && !Instance->bSimulatePhysics) || (CommonBodyType == UE::MassEngine::Private::EBodyType::SimulatedDynamic && Instance->bSimulatePhysics) || (CommonBodyType == UE::MassEngine::Private::EBodyType::NonSimulatedDynamic && !Instance->bSimulatePhysics)); // We need clean up existing static body when getting initialized again with different settings if (Instance->IsValidBodyInstance()) { Instance->TermBody(); } // Instances transforms are in global space const FTransform InstanceTM = FTransform(RequestFragment.Transforms[BodyIndex]); // Skip bodies if associated transform is not valid (e.g., scale too small, NaN, mirroring) const bool bTransformIsValid = Instance->ValidateTransform(InstanceTM, TEXT("batch initializer skipped that instance"), BodySetup); if (bTransformIsValid) { if (!Instance->GetOverrideWalkableSlopeOnInstance()) { Instance->SetWalkableSlopeOverride(BodySetup->WalkableSlopeOverride, false); } InstanceBodiesSanitized.Add(Instance.Get()); Transforms.Add(InstanceTM); } } } if (InstanceBodiesSanitized.Num() > 0) { if (RequestFragment.bDynamic) { const FInitBodySpawnParams SpawnParams( /*bStaticPhysics*/false, /*bPhysicsTypeDeterminesSimulation*/false); constexpr bool bCompileStatic = false; FInitBodiesHelper<bCompileStatic> InitBodyHelper(InstanceBodiesSanitized , Transforms , BodySetup , /*UPrimitiveComponent*/RequestFragment.PrimitiveComponent , GetWorld()->GetPhysicsScene() , SpawnParams , SpawnParams.Aggregate , RequestFragment.BodyInstanceOwner.Get()); InitBodyHelper.InitBodies(); } else { constexpr bool bCompileStatic = true; FInitBodiesHelper<bCompileStatic> InitBodiesHelper(InstanceBodiesSanitized , Transforms , BodySetup , /*UPrimitiveComponent*/RequestFragment.PrimitiveComponent , GetWorld()->GetPhysicsScene() , FInitBodySpawnParams(/*UPrimitiveComponent*/RequestFragment.PrimitiveComponent) , FPhysicsAggregateHandle() , RequestFragment.BodyInstanceOwner.Get()); InitBodiesHelper.InitBodies(); } UE_VLOG_UELOG(this, LogMassEngine, Log, TEXT("Initialized %d %s body instances using mesh: %s") , NumBodies , CommonBodyType == EBodyType::SimulatedDynamic ? TEXT("simulated dynamic") : CommonBodyType == EBodyType::NonSimulatedDynamic ? TEXT("non-simulated dynamic") : TEXT("static") , *GetPathNameSafe(Mesh)); const TArray<TSharedPtr<FChaosUserDefinedEntity>>& UserDefinedEntityList = RequestFragment.ChaosUserDefinedEntity; if (RequestFragment.ChaosUserDefinedEntity.Num() > 0) { const bool bSharedUserDefinedEntity = UserDefinedEntityList.Num() == 1 && RequestFragment.InstanceBodies.Num() > 1; if (bSharedUserDefinedEntity) { TArray<Chaos::FPhysicsObject*> PhysicsObjects; PhysicsObjects.Reserve(RequestFragment.InstanceBodies.Num()); for (const TSharedPtr<FBodyInstance>& InstancedBody : RequestFragment.InstanceBodies) { if (Chaos::FPhysicsObject* PhysicsObject = InstancedBody && InstancedBody->GetPhysicsActor() ? InstancedBody->GetPhysicsActor()->GetPhysicsObject() : nullptr) { PhysicsObjects.Add(PhysicsObject); } } FPhysicsObjectExternalInterface::LockWrite(PhysicsObjects)->SetUserDefinedEntity(PhysicsObjects, UserDefinedEntityList[0].Get()); } else if (ensureMsgf(UserDefinedEntityList.Num() == RequestFragment.InstanceBodies.Num() , TEXT("UserDefinedEntity should be shared or its count should match the number of body instances"))) { FLockedWritePhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockWrite(GetWorld()->GetPhysicsScene()); int32 Index = 0; for (const TSharedPtr<FBodyInstance>& InstancedBody : RequestFragment.InstanceBodies) { if (UserDefinedEntityList[Index]) { if (Chaos::FPhysicsObject* PhysicsObject = InstancedBody && InstancedBody->GetPhysicsActor() ? InstancedBody->GetPhysicsActor()->GetPhysicsObject() : nullptr) { Interface->SetUserDefinedEntity({PhysicsObject}, UserDefinedEntityList[Index].Get()); } } Index++; } } } } } Context.Defer().DestroyEntities(EntitiesToDestroy); })
```

<a id="sym-1458106"></a>

## UMassPhysicsBodyInstancesBatchInitializer::Execute::__anon9e0992850602

Source/Runtime/Mass/MassEngine/Private/RigidBody/MassPhysicsProcessors.cpp, строка 260 · function

```
UMassPhysicsBodyInstancesBatchInitializer::Execute::__anon9e0992850602(FMassExecutionContext& Context)
```

Лямбда AST · строки 260–441

```
259 Захват лямбды — [this]
261 Объявляет — const TArrayView<FMassPhysicsBodyInstancesInitializationRequestFragment> RequestFragments = Context.GetMutableFragmentView<FMassPhysicsBodyInstancesInitializationRequestFragment>();
263 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMassPhysicsBodyInstancesBatchInitializer::InitAllInstanceBodies)
264 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(UMassPhysicsBodyInstancesBatchInitializer)
266 Объявляет — TArray<FMassEntityHandle> EntitiesToDestroy;
267 Вызывает EntitiesToDestroy.Reserve(Context.GetNumEntities())
269 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
271   Вызывает EntitiesToDestroy.Add(Context.GetEntity(*EntityIt))
273   Объявляет — FMassPhysicsBodyInstancesInitializationRequestFragment& RequestFragment = RequestFragments[*EntityIt];
274   Объявляет — const int32 NumBodies = RequestFragment.InstanceBodies.Num();
275   Если (!ensureMsgf(NumBodies > 0 , TEXT("Initialization request fragment was created with an empty list for body instances." " Make sure all code paths properly fill the request.")))
279     Переходит к следующей итерации — continue;
282   Если (!ensureMsgf(RequestFragment.Transforms.Num() == NumBodies , TEXT("Initialization request fragment was created with an incorrect number of transforms. Expecting %d but has %d" " Make sure all code paths properly fill the request.") , NumBodies , RequestFragment.Transforms.Num()))
288     Переходит к следующей итерации — continue;
291   Если (!ensureMsgf(!RequestFragment.StaticMesh.IsExplicitlyNull() , TEXT("Initialization request fragment was created without a valid mesh." " Make sure all code paths properly fill the request.")))
295     Переходит к следующей итерации — continue;
298   Объявляет — const UStaticMesh* Mesh = RequestFragment.StaticMesh.Get();
299   Если (Mesh == nullptr)
301     Вызывает UE_VLOG_UELOG(this, LogMassEngine, Log, TEXT("Specified mesh is no longer valid. Ignoring the request"))
302     Переходит к следующей итерации — continue;
305   Объявляет — UBodySetup* BodySetup = Mesh->GetBodySetup();
306   Если (BodySetup == nullptr)
308     Вызывает UE_VLOG_UELOG(this, LogMassEngine, Log, TEXT("Invalid BodySetup in the specified mesh. Ignoring the request"))
309     Переходит к следующей итерации — continue;
312   Если (RequestFragment.BodyInstanceOwner.IsStale())
314     Вызывает UE_VLOG_UELOG(this, LogMassEngine, Log, TEXT("Specified instance's owner is no longer valid. Ignoring the request"))
315     Переходит к следующей итерации — continue;
319   Объявляет — TArray<FBodyInstance*> InstanceBodiesSanitized;
320   Вызывает InstanceBodiesSanitized.Reserve(NumBodies)
322   Объявляет — TArray<FTransform> Transforms;
323   Вызывает Transforms.Reserve(NumBodies)
325   Объявляет — EBodyType CommonBodyType = RequestFragment.bDynamic ? EBodyType::NonSimulatedDynamic : EBodyType::Static;
326   Цикл — for (int32 BodyIndex = 0; BodyIndex < NumBodies; ++BodyIndex)
328     Если (const TSharedPtr<FBodyInstance>& Instance = RequestFragment.InstanceBodies[BodyIndex])
330       Если (Instance->bSimulatePhysics && CommonBodyType == EBodyType::NonSimulatedDynamic)
333         Записывает в CommonBodyType значение EBodyType::SimulatedDynamic
335       Вызывает ensure((CommonBodyType == UE::MassEngine::Private::EBodyType::Static && !Instance->bSimulatePhysics) || (CommonBodyType == UE::MassEngine::Private::EBodyType::SimulatedDynamic && Instance->bSimulatePhysics) || (CommonBodyType == UE::MassEngine::Private::EBodyType::NonSimulatedDynamic && !Instance->bSimulatePhysics))
340       Если (Instance->IsValidBodyInstance())
342         Вызывает Instance->TermBody()
346       Объявляет — const FTransform InstanceTM = FTransform(RequestFragment.Transforms[BodyIndex]);
349       Объявляет — const bool bTransformIsValid = Instance->ValidateTransform(InstanceTM, TEXT("batch initializer skipped that instance"), BodySetup);
350       Если (bTransformIsValid)
352         Если (!Instance->GetOverrideWalkableSlopeOnInstance())
354           Вызывает Instance->SetWalkableSlopeOverride(BodySetup->WalkableSlopeOverride, false)
356         Вызывает InstanceBodiesSanitized.Add(Instance.Get())
358         Вызывает Transforms.Add(InstanceTM)
363   Если (InstanceBodiesSanitized.Num() > 0)
365     Если (RequestFragment.bDynamic)
367       Объявляет — const FInitBodySpawnParams SpawnParams( /*bStaticPhysics*/false, /*bPhysicsTypeDeterminesSimulation*/false);
371       Объявляет — constexpr bool bCompileStatic = false;
372       Объявляет — FInitBodiesHelper<bCompileStatic> InitBodyHelper(InstanceBodiesSanitized , Transforms , BodySetup , /*UPrimitiveComponent*/RequestFragment.PrimitiveComponent , GetWorld()->GetPhysicsScene() , SpawnParams , SpawnParams.Aggregate , RequestFragment.BodyInstanceOwner.Get());
380       Вызывает InitBodyHelper.InitBodies()
382     Иначе
384       Объявляет — constexpr bool bCompileStatic = true;
385       Объявляет — FInitBodiesHelper<bCompileStatic> InitBodiesHelper(InstanceBodiesSanitized , Transforms , BodySetup , /*UPrimitiveComponent*/RequestFragment.PrimitiveComponent , GetWorld()->GetPhysicsScene() , FInitBodySpawnParams(/*UPrimitiveComponent*/RequestFragment.PrimitiveComponent) , FPhysicsAggregateHandle() , RequestFragment.BodyInstanceOwner.Get());
393       Вызывает InitBodiesHelper.InitBodies()
396     Вызывает UE_VLOG_UELOG(this, LogMassEngine, Log, TEXT("Initialized %d %s body instances using mesh: %s") , NumBodies , CommonBodyType == EBodyType::SimulatedDynamic ? TEXT("simulated dynamic") : CommonBodyType == EBodyType::NonSimulatedDynamic ? TEXT("non-simulated dynamic") : TEXT("static") , *GetPathNameSafe(Mesh))
401     Объявляет — const TArray<TSharedPtr<FChaosUserDefinedEntity>>& UserDefinedEntityList = RequestFragment.ChaosUserDefinedEntity;
402     Если (RequestFragment.ChaosUserDefinedEntity.Num() > 0)
404       Объявляет — const bool bSharedUserDefinedEntity = UserDefinedEntityList.Num() == 1 && RequestFragment.InstanceBodies.Num() > 1;
405       Если (bSharedUserDefinedEntity)
407         Объявляет — TArray<Chaos::FPhysicsObject*> PhysicsObjects;
408         Вызывает PhysicsObjects.Reserve(RequestFragment.InstanceBodies.Num())
409         Перебор — for (const TSharedPtr<FBodyInstance>& InstancedBody : RequestFragment.InstanceBodies)
411           Если (Chaos::FPhysicsObject* PhysicsObject = InstancedBody && InstancedBody->GetPhysicsActor() ? InstancedBody->GetPhysicsActor()->GetPhysicsObject() : nullptr)
413             Вызывает PhysicsObjects.Add(PhysicsObject)
416         Вызывает FPhysicsObjectExternalInterface::LockWrite(PhysicsObjects)->SetUserDefinedEntity(PhysicsObjects, UserDefinedEntityList[0].Get())
418       Иначе
418         Если (ensureMsgf(UserDefinedEntityList.Num() == RequestFragment.InstanceBodies.Num() , TEXT("UserDefinedEntity should be shared or its count should match the number of body instances")))
421           Объявляет — FLockedWritePhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockWrite(GetWorld()->GetPhysicsScene());
422           Объявляет — int32 Index = 0;
423           Перебор — for (const TSharedPtr<FBodyInstance>& InstancedBody : RequestFragment.InstanceBodies)
425             Если (UserDefinedEntityList[Index])
427               Если (Chaos::FPhysicsObject* PhysicsObject = InstancedBody && InstancedBody->GetPhysicsActor() ? InstancedBody->GetPhysicsActor()->GetPhysicsObject() : nullptr)
429                 Вызывает Interface->SetUserDefinedEntity({PhysicsObject}, UserDefinedEntityList[Index].Get())
432             Операция — Index++
440 Вызывает Context.Defer().DestroyEntities(EntitiesToDestroy)
```

<a id="sym-1458107"></a>

## UMassPhysicsBodyInstanceReInitializer::UMassPhysicsBodyInstanceReInitializer

Source/Runtime/Mass/MassEngine/Private/RigidBody/MassPhysicsProcessors.cpp, строка 447 · function

```
UMassPhysicsBodyInstanceReInitializer::UMassPhysicsBodyInstanceReInitializer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 447–457

```
448 Инициализирует — : Super(ObjectInitializer) , EntityQuery(*this)
451 Вызывает ObservedTypes.Append({ FMassPhysicsDynamicBodyTag::StaticStruct() , FMassPhysicsSimulatedBodyTag::StaticStruct() , FMassPhysicsCollisionSettingsFragment::StaticStruct() })
455 Записывает в ObservedOperations значение EMassObservedOperationFlags::All
456 Записывает в ExecutionFlags значение static_cast<int32>(EProcessorExecutionFlags::AllWorldModes)
```

<a id="sym-1458108"></a>

## UMassPhysicsBodyInstanceReInitializer::ConfigureQueries

Source/Runtime/Mass/MassEngine/Private/RigidBody/MassPhysicsProcessors.cpp, строка 459 · function

```
void UMassPhysicsBodyInstanceReInitializer::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 459–462

```
461 Вызывает EntityQuery.AddTagRequirement<FMassPhysicsBodyInstanceInitializedTag>(EMassFragmentPresence::All)
```

<a id="sym-1458109"></a>

## UMassPhysicsBodyInstanceReInitializer::Execute

Source/Runtime/Mass/MassEngine/Private/RigidBody/MassPhysicsProcessors.cpp, строка 464 · function

```
void UMassPhysicsBodyInstanceReInitializer::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext)
```

AST · строки 464–470

```
466 Вызывает EntityQuery.ForEachEntityChunk(ExecutionContext, [this](const FMassExecutionContext& Context) { Context.GetEntityManagerChecked().Defer().PushCommand<FMassCommandRemoveElements<FMassPhysicsBodyInstanceInitializedTag>>(Context.GetEntities()); })
```

<a id="sym-1458110"></a>

## UMassPhysicsBodyInstanceReInitializer::Execute::__anon9e0992850702

Source/Runtime/Mass/MassEngine/Private/RigidBody/MassPhysicsProcessors.cpp, строка 467 · function

```
UMassPhysicsBodyInstanceReInitializer::Execute::__anon9e0992850702(const FMassExecutionContext& Context)
```

Лямбда AST · строки 467–469

```
466 Захват лямбды — [this]
468 Вызывает Context.GetEntityManagerChecked().Defer().PushCommand<FMassCommandRemoveElements<FMassPhysicsBodyInstanceInitializedTag>>(Context.GetEntities())
```

<a id="sym-1458111"></a>

## UMassPhysicsBodyInstancesBatcher::UMassPhysicsBodyInstancesBatcher

Source/Runtime/Mass/MassEngine/Private/RigidBody/MassPhysicsProcessors.h, строка 22 · prototype

```
UMassPhysicsBodyInstancesBatcher::UMassPhysicsBodyInstancesBatcher(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1459.md#sym-1458095)

<a id="sym-1458112"></a>

## UMassPhysicsBodyInstancesBatcher::ConfigureQueries

Source/Runtime/Mass/MassEngine/Private/RigidBody/MassPhysicsProcessors.h, строка 25 · prototype

```
void UMassPhysicsBodyInstancesBatcher::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458096)

<a id="sym-1458113"></a>

## UMassPhysicsBodyInstancesBatcher::Execute

Source/Runtime/Mass/MassEngine/Private/RigidBody/MassPhysicsProcessors.h, строка 26 · prototype

```
void UMassPhysicsBodyInstancesBatcher::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458097)

<a id="sym-1458114"></a>

## UMassPhysicsBodyInstancesBatchInitializer::UMassPhysicsBodyInstancesBatchInitializer

Source/Runtime/Mass/MassEngine/Private/RigidBody/MassPhysicsProcessors.h, строка 41 · prototype

```
UMassPhysicsBodyInstancesBatchInitializer::UMassPhysicsBodyInstancesBatchInitializer(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1459.md#sym-1458103)

<a id="sym-1458115"></a>

## UMassPhysicsBodyInstancesBatchInitializer::ConfigureQueries

Source/Runtime/Mass/MassEngine/Private/RigidBody/MassPhysicsProcessors.h, строка 45 · prototype

```
void UMassPhysicsBodyInstancesBatchInitializer::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458104)

<a id="sym-1458116"></a>

## UMassPhysicsBodyInstancesBatchInitializer::Execute

Source/Runtime/Mass/MassEngine/Private/RigidBody/MassPhysicsProcessors.h, строка 46 · prototype

```
void UMassPhysicsBodyInstancesBatchInitializer::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458105)

<a id="sym-1458117"></a>

## UMassPhysicsBodyInstanceReInitializer::UMassPhysicsBodyInstanceReInitializer

Source/Runtime/Mass/MassEngine/Private/RigidBody/MassPhysicsProcessors.h, строка 60 · prototype

```
UMassPhysicsBodyInstanceReInitializer::UMassPhysicsBodyInstanceReInitializer(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1459.md#sym-1458107)

<a id="sym-1458118"></a>

## UMassPhysicsBodyInstanceReInitializer::ConfigureQueries

Source/Runtime/Mass/MassEngine/Private/RigidBody/MassPhysicsProcessors.h, строка 64 · prototype

```
void UMassPhysicsBodyInstanceReInitializer::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458108)

<a id="sym-1458119"></a>

## UMassPhysicsBodyInstanceReInitializer::Execute

Source/Runtime/Mass/MassEngine/Private/RigidBody/MassPhysicsProcessors.h, строка 65 · prototype

```
void UMassPhysicsBodyInstanceReInitializer::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458109)

<a id="sym-1458120"></a>

## FMassNavigationRelevantFragment::FMassNavigationRelevantFragment

Source/Runtime/Mass/MassEngine/Public/AI/MassEngineNavigationFragments.h, строка 44 · prototype

```
FMassNavigationRelevantFragment::FMassNavigationRelevantFragment()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1458121"></a>

## FMassNavigationRelevantFragment::FMassNavigationRelevantFragment

Source/Runtime/Mass/MassEngine/Public/AI/MassEngineNavigationFragments.h, строка 45 · function

```
FMassNavigationRelevantFragment::FMassNavigationRelevantFragment(const FNavigationElementHandle Handle)
```

AST · строки 45–48

```
46 Инициализирует — : Handle(Handle)
47 Пустое тело функции.
```

<a id="sym-1458122"></a>

## UMassNavigationElementProcessor::UMassNavigationElementProcessor

Source/Runtime/Mass/MassEngine/Public/AI/MassEngineNavigationProcessors.h, строка 24 · prototype

```
UMassNavigationElementProcessor::UMassNavigationElementProcessor(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1458.md#sym-1457693)

<a id="sym-1458123"></a>

## UMassNavigationElementProcessor::ConfigureQueries

Source/Runtime/Mass/MassEngine/Public/AI/MassEngineNavigationProcessors.h, строка 27 · prototype

```
void UMassNavigationElementProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457694)

<a id="sym-1458124"></a>

## UMassNavigationElementProcessor::Execute

Source/Runtime/Mass/MassEngine/Public/AI/MassEngineNavigationProcessors.h, строка 28 · prototype

```
void UMassNavigationElementProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457695)

<a id="sym-1458125"></a>

## UMassDirtyNavigationRelevantUpdateProcessor::UMassDirtyNavigationRelevantUpdateProcessor

Source/Runtime/Mass/MassEngine/Public/AI/MassEngineNavigationProcessors.h, строка 46 · prototype

```
UMassDirtyNavigationRelevantUpdateProcessor::UMassDirtyNavigationRelevantUpdateProcessor(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1458.md#sym-1457697)

<a id="sym-1458126"></a>

## UMassDirtyNavigationRelevantUpdateProcessor::InitializeInternal

Source/Runtime/Mass/MassEngine/Public/AI/MassEngineNavigationProcessors.h, строка 49 · prototype

```
void UMassDirtyNavigationRelevantUpdateProcessor::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457698)

<a id="sym-1458127"></a>

## UMassDirtyNavigationRelevantUpdateProcessor::ConfigureQueries

Source/Runtime/Mass/MassEngine/Public/AI/MassEngineNavigationProcessors.h, строка 50 · prototype

```
void UMassDirtyNavigationRelevantUpdateProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457699)

<a id="sym-1458128"></a>

## UMassDirtyNavigationRelevantUpdateProcessor::SignalEntities

Source/Runtime/Mass/MassEngine/Public/AI/MassEngineNavigationProcessors.h, строка 51 · prototype

```
void UMassDirtyNavigationRelevantUpdateProcessor::SignalEntities(FMassEntityManager & EntityManager,FMassExecutionContext & Context,FMassSignalNameLookup & EntitySignals)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457700)

<a id="sym-1458129"></a>

## UMassNavigationRelevantMassDeinitializer::UMassNavigationRelevantMassDeinitializer

Source/Runtime/Mass/MassEngine/Public/AI/MassEngineNavigationProcessors.h, строка 64 · prototype

```
UMassNavigationRelevantMassDeinitializer::UMassNavigationRelevantMassDeinitializer()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457702)

<a id="sym-1458130"></a>

## UMassNavigationRelevantMassDeinitializer::ConfigureQueries

Source/Runtime/Mass/MassEngine/Public/AI/MassEngineNavigationProcessors.h, строка 67 · prototype

```
void UMassNavigationRelevantMassDeinitializer::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457703)

<a id="sym-1458131"></a>

## UMassNavigationRelevantMassDeinitializer::Execute

Source/Runtime/Mass/MassEngine/Public/AI/MassEngineNavigationProcessors.h, строка 68 · prototype

```
void UMassNavigationRelevantMassDeinitializer::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457704)

<a id="sym-1458132"></a>

## IMassEngineModule::Get

Source/Runtime/Mass/MassEngine/Public/IMassEngineModule.h, строка 23 · function

```
IMassEngineModule & IMassEngineModule::Get()
```

Границы Ctags · строки 23–26

```
25 Возвращает FModuleManager::LoadModuleChecked<IMassEngineModule>( "MassEngine" )
```

<a id="sym-1458133"></a>

## IMassEngineModule::IsAvailable

Source/Runtime/Mass/MassEngine/Public/IMassEngineModule.h, строка 33 · function

```
bool IMassEngineModule::IsAvailable()
```

AST · строки 33–36

```
35 Возвращает FModuleManager::Get().IsModuleLoaded( "MassEngine" )
```

<a id="sym-1458134"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Mass/MassEngine/Public/MassEngineTypes.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMassEngine,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1458135"></a>

## FMassStaticMeshFragment::FMassStaticMeshFragment

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineMeshFragments.h, строка 30 · prototype

```
FMassStaticMeshFragment::FMassStaticMeshFragment()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1458136"></a>

## FMassStaticMeshFragment::FMassStaticMeshFragment

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineMeshFragments.h, строка 31 · prototype

```
UE_API FMassStaticMeshFragment::FMassStaticMeshFragment(TNotNull<const UStaticMesh * > InMesh)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457724)

<a id="sym-1458137"></a>

## FMassRenderStaticMeshFragment::FMassRenderStaticMeshFragment

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineMeshFragments.h, строка 158 · prototype

```
UE_API FMassRenderStaticMeshFragment::FMassRenderStaticMeshFragment()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457725)

<a id="sym-1458138"></a>

## FMassRenderStaticMeshFragment::FMassRenderStaticMeshFragment

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineMeshFragments.h, строка 159 · prototype

```
UE_API FMassRenderStaticMeshFragment::FMassRenderStaticMeshFragment(const TSharedRef<FStaticMeshSceneProxyDesc> & InStaticMeshSceneProxyDesc)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457726)

<a id="sym-1458139"></a>

## FMassRenderStaticMeshFragment::GetStaticMesh

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineMeshFragments.h, строка 161 · prototype

```
UStaticMesh * FMassRenderStaticMeshFragment::GetStaticMesh()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457727)

<a id="sym-1458140"></a>

## FMassRenderStaticMeshFragment::GetStaticMesh

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineMeshFragments.h, строка 162 · prototype

```
const UStaticMesh * FMassRenderStaticMeshFragment::GetStaticMesh() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457728)

<a id="sym-1458141"></a>

## HTypeElementHandleHitProxy::DECLARE_HIT_PROXY

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineMeshFragments.h, строка 182 · prototype

```
HTypeElementHandleHitProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1458142"></a>

## HTypeElementHandleHitProxy::HTypeElementHandleHitProxy

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineMeshFragments.h, строка 184 · function

```
HTypeElementHandleHitProxy::HTypeElementHandleHitProxy(const FTypedElementHandle & InElementHandle)
```

AST · строки 184–188

```
184 Инициализирует — : HHitProxy(HPP_World), ElementHandle(InElementHandle)
187 Пустое тело функции.
```

<a id="sym-1458143"></a>

## HTypeElementHandleHitProxy::HTypeElementHandleHitProxy

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineMeshFragments.h, строка 190 · function

```
HTypeElementHandleHitProxy::HTypeElementHandleHitProxy(const FTypedElementHandle & InElementHandle,int32 InMaterialIndex,int32 InSectionIndex)
```

AST · строки 190–196

```
190 Инициализирует — : HHitProxy(HPP_World), ElementHandle(InElementHandle), SectionIndex(InSectionIndex), MaterialIndex(InMaterialIndex)
195 Пустое тело функции.
```

<a id="sym-1458144"></a>

## HTypeElementHandleHitProxy::AlwaysAllowsTranslucentPrimitives

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineMeshFragments.h, строка 202 · function

```
bool HTypeElementHandleHitProxy::AlwaysAllowsTranslucentPrimitives() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 202–205

```
204 Возвращает false
```

<a id="sym-1458145"></a>

## HTypeElementHandleHitProxy::GetElementHandle

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineMeshFragments.h, строка 207 · function

```
FTypedElementHandle HTypeElementHandleHitProxy::GetElementHandle() const
```

AST · строки 207–210

```
209 Возвращает ElementHandle
```

<a id="sym-1458146"></a>

## HTypeElementHandleHitProxy::GetMouseCursor

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineMeshFragments.h, строка 212 · prototype

```
EMouseCursor::Type HTypeElementHandleHitProxy::GetMouseCursor()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457730)

<a id="sym-1458147"></a>

## FMassRenderISMFragment::FMassRenderISMFragment

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineMeshFragments.h, строка 224 · prototype

```
FMassRenderISMFragment::FMassRenderISMFragment()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457731)

<a id="sym-1458148"></a>

## FMassRenderISMFragment::FMassRenderISMFragment

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineMeshFragments.h, строка 225 · prototype

```
FMassRenderISMFragment::FMassRenderISMFragment(const TSharedRef<FInstancedStaticMeshSceneProxyDesc> & InInstancedStaticMeshSceneProxyDesc)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457732)

<a id="sym-1458149"></a>

## FMassRenderISMFragment::GetStaticMesh

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineMeshFragments.h, строка 227 · prototype

```
UStaticMesh * FMassRenderISMFragment::GetStaticMesh()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457733)

<a id="sym-1458150"></a>

## FMassRenderISMFragment::GetStaticMesh

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineMeshFragments.h, строка 228 · prototype

```
const UStaticMesh * FMassRenderISMFragment::GetStaticMesh() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457734)

<a id="sym-1458151"></a>

## FMassISMGroupingFragment::FMassISMGroupingFragment

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineMeshFragments.h, строка 325 · prototype

```
FMassISMGroupingFragment::FMassISMGroupingFragment()
```

Явное объявление · строки 325–325

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1458152"></a>

## FMassISMGroupingFragment::FMassISMGroupingFragment

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineMeshFragments.h, строка 326 · function

```
FMassISMGroupingFragment::FMassISMGroupingFragment(const FGuid & InGroupId)
```

AST · строки 326–328

```
327 Инициализирует — : GroupId(InGroupId)
328 Пустое тело функции.
```

<a id="sym-1458153"></a>

## UE::MassEngine::Mesh::InitializePrimitiveFragmentsFromComponent

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineMeshUtils.h, строка 29 · prototype

```
UE_API void UE::MassEngine::Mesh::InitializePrimitiveFragmentsFromComponent(TNotNull<const UActorComponent * > Component,FTransformFragment & TransformFragment,FMassRenderPrimitiveFragment & RenderPrimitiveFragment)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457735)

Комментарий исходника

```
Initializes the transform, primitive fragments from a UActorComponent
@param Component to initialize the fragments from
@param TransformFragment to set up
@param RenderPrimitiveFragment to set up
```

<a id="sym-1458154"></a>

## UE::MassEngine::Mesh::InitializeStaticMeshFragmentsFromComponent

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineMeshUtils.h, строка 38 · prototype

```
UE_API void UE::MassEngine::Mesh::InitializeStaticMeshFragmentsFromComponent(TNotNull<const UActorComponent * > Component,FTransformFragment & TransformFragment,FMassRenderPrimitiveFragment & RenderPrimitiveFragment,FMassRenderStaticMeshFragment & RenderStaticMeshFragment)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457736)

Комментарий исходника

```
Initializes the render transform, primitive, render static mesh fragments from a UActorComponent
@param Component to initialize the fragments from
@param TransformFragment the transform fragment to set up
@param RenderPrimitiveFragment the render primitive fragment to set up
@param RenderStaticMeshFragment the render static mesh fragment to set up
```

<a id="sym-1458155"></a>

## UE::MassEngine::Mesh::InitializeISMFragmentsFromComponent

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineMeshUtils.h, строка 47 · prototype

```
UE_API void UE::MassEngine::Mesh::InitializeISMFragmentsFromComponent(TNotNull<const UActorComponent * > Component,FTransformFragment & TransformFragment,FMassRenderPrimitiveFragment & RenderPrimitiveFragment,FMassRenderISMFragment & RenderISMFragment)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457738)

Комментарий исходника

```
Initializes the render transform, primitive, render instanced static mesh fragments from a UActorComponent
@param Component to initialize the fragments from
@param TransformFragment the transform fragment to set up
@param RenderPrimitiveFragment the render primitive fragment to set up
@param RenderISMFragment the render instanced static mesh fragment to set up
```

<a id="sym-1458156"></a>

## UE::MassEngine::Mesh::CalculateInstancedStaticMeshBounds

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineMeshUtils.h, строка 63 · prototype

```
UE_API FBoxSphereBounds UE::MassEngine::Mesh::CalculateInstancedStaticMeshBounds(const FTransformFragment & TransformFragment,const FMassRenderISMFragment & RenderISMFragment,const EBoundsType BoundsType)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457737)

Комментарий исходника

```
Calculates the bounds of the instanced static mesh from the mass fragments
@param TransformFragment Transform to use as a root of the ISM
@param RenderISMFragment List of instances transform of the ISM
@param BoundsType Bounds type to calculate
@return
```

<a id="sym-1458157"></a>

## UE::MassEngine::Mesh::InitializePrimitiveSceneProxyDescFromEditorFragment

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineMeshUtils.h, строка 71 · prototype

```
void UE::MassEngine::Mesh::InitializePrimitiveSceneProxyDescFromEditorFragment(const FMassEditorVisualizationMeshFragment & EditorMeshFragment,FPrimitiveSceneProxyDesc & PrimitiveSceneProxyDesc)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457739)

Комментарий исходника

```
Initialize the scene proxy desc from the editor mesh fragments
@param EditorMeshFragment fragment describing the editor mesh parameters
@param PrimitiveSceneProxyDesc scene proxy desc to initialize
```

<a id="sym-1458158"></a>

## UE::MassEngine::Mesh::InitializeStaticMeshSceneProxyDescFromFragment

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineMeshUtils.h, строка 81 · prototype

```
void UE::MassEngine::Mesh::InitializeStaticMeshSceneProxyDescFromFragment(const FMassStaticMeshFragment & StaticMeshFragment,const FMassVisualizationMeshFragment & MeshFragment,const FTransformFragment & TransformFragment,FStaticMeshSceneProxyDesc & StaticMeshSceneProxyDesc)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457740)

Комментарий исходника

```
Initialize the static mesh scene proxy desc from mass fragments
@param StaticMeshFragment fragment describing the static mesh
@param MeshFragment fragment describing the mesh parameters
@param TransformFragment fragment specifying the transform
@param StaticMeshSceneProxyDesc scene proxy desc to initialize
```

<a id="sym-1458159"></a>

## UE::MassEngine::Mesh::InitializeInstanceStaticMeshSceneProxyDescFromFragment

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineMeshUtils.h, строка 90 · prototype

```
void UE::MassEngine::Mesh::InitializeInstanceStaticMeshSceneProxyDescFromFragment(const FMassStaticMeshFragment & StaticMeshFragment,const FMassVisualizationMeshFragment & MeshFragment,const FTransformFragment & TransformFragment,FInstancedStaticMeshSceneProxyDesc & ISMSceneProxyDesc)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457741)

Комментарий исходника

```
Initialize the instanced static mesh scene proxy desc from mass fragments
@param StaticMeshFragment fragment describing the static mesh
@param MeshFragment fragment describing the mesh parameters
@param TransformFragment fragment specifying the transform
@param ISMSceneProxyDesc scene proxy desc to initialize
```

<a id="sym-1458160"></a>

## UMassInstantiateStaticMeshAndCreateISMRenderStateProcessor::ConfigureQueries

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineRenderISMProcessors.h, строка 24 · prototype

```
void UMassInstantiateStaticMeshAndCreateISMRenderStateProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457742)

<a id="sym-1458161"></a>

## UMassInstantiateStaticMeshAndCreateISMRenderStateProcessor::Execute

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineRenderISMProcessors.h, строка 25 · prototype

```
void UMassInstantiateStaticMeshAndCreateISMRenderStateProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457743)

<a id="sym-1458162"></a>

## UMassDirtyRenderISMInstanceProcessor::UMassDirtyRenderISMInstanceProcessor

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineRenderISMProcessors.h, строка 52 · prototype

```
UMassDirtyRenderISMInstanceProcessor::UMassDirtyRenderISMInstanceProcessor(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1458.md#sym-1457749)

<a id="sym-1458163"></a>

## UMassDirtyRenderISMInstanceProcessor::InitializeInternal

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineRenderISMProcessors.h, строка 55 · prototype

```
void UMassDirtyRenderISMInstanceProcessor::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457750)

<a id="sym-1458164"></a>

## UMassDirtyRenderISMInstanceProcessor::ConfigureQueries

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineRenderISMProcessors.h, строка 56 · prototype

```
void UMassDirtyRenderISMInstanceProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457751)

<a id="sym-1458165"></a>

## UMassDirtyRenderISMInstanceProcessor::SignalEntities

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineRenderISMProcessors.h, строка 57 · prototype

```
void UMassDirtyRenderISMInstanceProcessor::SignalEntities(FMassEntityManager & EntityManager,FMassExecutionContext & Context,FMassSignalNameLookup & EntitySignals)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457752)

<a id="sym-1458166"></a>

## UMassISMDestroyRenderStateProcessor::UMassISMDestroyRenderStateProcessor

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineRenderISMProcessors.h, строка 69 · prototype

```
UMassISMDestroyRenderStateProcessor::UMassISMDestroyRenderStateProcessor()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457754)

<a id="sym-1458167"></a>

## UMassISMDestroyRenderStateProcessor::ConfigureQueries

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineRenderISMProcessors.h, строка 72 · prototype

```
void UMassISMDestroyRenderStateProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457755)

<a id="sym-1458168"></a>

## UMassISMDestroyRenderStateProcessor::Execute

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineRenderISMProcessors.h, строка 73 · prototype

```
void UMassISMDestroyRenderStateProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457756)

<a id="sym-1458169"></a>

## UMassCreateRenderStateProcessor::UMassCreateRenderStateProcessor

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineRenderStateProcessors.h, строка 22 · prototype

```
UMassCreateRenderStateProcessor::UMassCreateRenderStateProcessor(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1458.md#sym-1457758)

<a id="sym-1458170"></a>

## UMassCreateRenderStateProcessor::ConfigureQueries

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineRenderStateProcessors.h, строка 25 · prototype

```
void UMassCreateRenderStateProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457759)

<a id="sym-1458171"></a>

## UMassCreateRenderStateProcessor::Execute

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineRenderStateProcessors.h, строка 26 · prototype

```
void UMassCreateRenderStateProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457760)

<a id="sym-1458172"></a>

## UMassRenderStateDirtyUpdateProcessor::UMassRenderStateDirtyUpdateProcessor

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineRenderStateProcessors.h, строка 47 · prototype

```
UMassRenderStateDirtyUpdateProcessor::UMassRenderStateDirtyUpdateProcessor(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1458.md#sym-1457762)

<a id="sym-1458173"></a>

## UMassRenderStateDirtyUpdateProcessor::InitializeInternal

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineRenderStateProcessors.h, строка 50 · prototype

```
void UMassRenderStateDirtyUpdateProcessor::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457763)

<a id="sym-1458174"></a>

## UMassRenderStateDirtyUpdateProcessor::ConfigureQueries

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineRenderStateProcessors.h, строка 51 · prototype

```
void UMassRenderStateDirtyUpdateProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457764)

<a id="sym-1458175"></a>

## UMassRenderStateDirtyUpdateProcessor::SignalEntities

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineRenderStateProcessors.h, строка 52 · prototype

```
void UMassRenderStateDirtyUpdateProcessor::SignalEntities(FMassEntityManager & EntityManager,FMassExecutionContext & Context,FMassSignalNameLookup & EntitySignals)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457765)

<a id="sym-1458176"></a>

## UMassDestroyRenderStateProcessor::UMassDestroyRenderStateProcessor

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineRenderStateProcessors.h, строка 64 · prototype

```
UMassDestroyRenderStateProcessor::UMassDestroyRenderStateProcessor()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457767)

<a id="sym-1458177"></a>

## UMassDestroyRenderStateProcessor::ConfigureQueries

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineRenderStateProcessors.h, строка 67 · prototype

```
void UMassDestroyRenderStateProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457768)

<a id="sym-1458178"></a>

## UMassDestroyRenderStateProcessor::Execute

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineRenderStateProcessors.h, строка 68 · prototype

```
void UMassDestroyRenderStateProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457769)

<a id="sym-1458179"></a>

## UMassBaseStaticMeshSetupRenderStateProcessor::UMassBaseStaticMeshSetupRenderStateProcessor

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineRenderStaticMeshProcessors.h, строка 22 · prototype

```
UMassBaseStaticMeshSetupRenderStateProcessor::UMassBaseStaticMeshSetupRenderStateProcessor(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1458.md#sym-1457771)

<a id="sym-1458180"></a>

## UMassBaseStaticMeshSetupRenderStateProcessor::ConfigureQueries

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineRenderStaticMeshProcessors.h, строка 25 · prototype

```
void UMassBaseStaticMeshSetupRenderStateProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457772)

<a id="sym-1458181"></a>

## UMassStaticMeshSetupRenderStateProcessor::ConfigureQueries

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineRenderStaticMeshProcessors.h, строка 39 · prototype

```
void UMassStaticMeshSetupRenderStateProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457773)

<a id="sym-1458182"></a>

## UMassStaticMeshSetupRenderStateProcessor::Execute

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineRenderStaticMeshProcessors.h, строка 40 · prototype

```
void UMassStaticMeshSetupRenderStateProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457774)

<a id="sym-1458183"></a>

## UMassStaticMeshUpdateRenderStateProcessor::UMassStaticMeshUpdateRenderStateProcessor

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineRenderStaticMeshProcessors.h, строка 58 · prototype

```
UMassStaticMeshUpdateRenderStateProcessor::UMassStaticMeshUpdateRenderStateProcessor(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1458.md#sym-1457776)

<a id="sym-1458184"></a>

## UMassStaticMeshUpdateRenderStateProcessor::InitializeInternal

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineRenderStaticMeshProcessors.h, строка 61 · prototype

```
void UMassStaticMeshUpdateRenderStateProcessor::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457777)

<a id="sym-1458185"></a>

## UMassStaticMeshUpdateRenderStateProcessor::ConfigureQueries

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineRenderStaticMeshProcessors.h, строка 62 · prototype

```
void UMassStaticMeshUpdateRenderStateProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457778)

<a id="sym-1458186"></a>

## UMassStaticMeshUpdateRenderStateProcessor::SignalEntities

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineRenderStaticMeshProcessors.h, строка 63 · prototype

```
void UMassStaticMeshUpdateRenderStateProcessor::SignalEntities(FMassEntityManager & EntityManager,FMassExecutionContext & Context,FMassSignalNameLookup & EntitySignals)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457779)

<a id="sym-1458187"></a>

## UMassBaseStaticMeshDestroyRenderStateProcessor::UMassBaseStaticMeshDestroyRenderStateProcessor

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineRenderStaticMeshProcessors.h, строка 76 · prototype

```
UMassBaseStaticMeshDestroyRenderStateProcessor::UMassBaseStaticMeshDestroyRenderStateProcessor()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457781)

<a id="sym-1458188"></a>

## UMassBaseStaticMeshDestroyRenderStateProcessor::ConfigureQueries

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineRenderStaticMeshProcessors.h, строка 78 · prototype

```
void UMassBaseStaticMeshDestroyRenderStateProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457782)

<a id="sym-1458189"></a>

## UMassStaticMeshDestroyRenderStateProcessor::ConfigureQueries

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineRenderStaticMeshProcessors.h, строка 93 · prototype

```
void UMassStaticMeshDestroyRenderStateProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457783)

<a id="sym-1458190"></a>

## UMassStaticMeshDestroyRenderStateProcessor::Execute

Source/Runtime/Mass/MassEngine/Public/Mesh/MassEngineRenderStaticMeshProcessors.h, строка 94 · prototype

```
void UMassStaticMeshDestroyRenderStateProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457784)

<a id="sym-1458191"></a>

## FMassPhysicsBodyInstanceFragment::FMassPhysicsBodyInstanceFragment

Source/Runtime/Mass/MassEngine/Public/Physics/MassEnginePhysicsFragments.h, строка 40 · prototype

```
FMassPhysicsBodyInstanceFragment::FMassPhysicsBodyInstanceFragment()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1458192"></a>

## FMassPhysicsBodyInstanceFragment::FMassPhysicsBodyInstanceFragment

Source/Runtime/Mass/MassEngine/Public/Physics/MassEnginePhysicsFragments.h, строка 42 · function

```
FMassPhysicsBodyInstanceFragment::FMassPhysicsBodyInstanceFragment(const TSharedRef<FBodyInstance> & BodyInstance)
```

AST · строки 42–45

```
43 Инициализирует — : BodyInstance(BodyInstance)
44 Пустое тело функции.
```

<a id="sym-1458193"></a>

## UMassSignalProcessorBase::UMassSignalProcessorBase

Source/Runtime/Mass/MassSignals/Private/MassSignalProcessorBase.cpp, строка 13 · function

```
UMassSignalProcessorBase::UMassSignalProcessorBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–17

```
14 Инициализирует — : EntityQuery(*this)
16 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
```

<a id="sym-1458194"></a>

## UMassSignalProcessorBase::BeginDestroy

Source/Runtime/Mass/MassSignals/Private/MassSignalProcessorBase.cpp, строка 19 · function

```
void UMassSignalProcessorBase::BeginDestroy()
```

AST · строки 19–30

```
21 Если (UMassSignalSubsystem* SignalSubsystem = UWorld::GetSubsystem<UMassSignalSubsystem>(GetWorld()))
23   Перебор — for (const FName& SignalName : RegisteredSignals)
25     Вызывает SignalSubsystem->GetSignalDelegateByName(SignalName).RemoveAll(this)
29 Вызывает Super::BeginDestroy()
```

<a id="sym-1458195"></a>

## UMassSignalProcessorBase::SubscribeToSignal

Source/Runtime/Mass/MassSignals/Private/MassSignalProcessorBase.cpp, строка 32 · function

```
void UMassSignalProcessorBase::SubscribeToSignal(UMassSignalSubsystem & SignalSubsystem,const FName SignalName)
```

AST · строки 32–37

```
34 Вызывает check(!RegisteredSignals.Contains(SignalName))
35 Вызывает RegisteredSignals.Add(SignalName)
36 Вызывает SignalSubsystem.GetSignalDelegateByName(SignalName).AddUObject(this, &UMassSignalProcessorBase::OnSignalReceived)
```

<a id="sym-1458196"></a>

## UMassSignalProcessorBase::Execute

Source/Runtime/Mass/MassSignals/Private/MassSignalProcessorBase.cpp, строка 39 · function

```
void UMassSignalProcessorBase::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 39–143

```
41 Вызывает QUICK_SCOPE_CYCLE_COUNTER(SignalEntities)
43 Объявляет — const int32 ProcessingFrameBufferIndex = CurrentFrameBufferIndex;
47 Объявляет — UE::TRWScopeLock Lock(ReceivedSignalLock, SLT_Write);
48 Записывает в CurrentFrameBufferIndex значение (CurrentFrameBufferIndex + 1) % BuffersCount
51 Объявляет — FFrameReceivedSignals& ProcessingFrameBuffer = FrameReceivedSignals[ProcessingFrameBufferIndex];
52 Объявляет — TArray<FEntitySignalRange>& ReceivedSignalRanges = ProcessingFrameBuffer.ReceivedSignalRanges;
53 Объявляет — TArray<FMassEntityHandle>& SignaledEntities = ProcessingFrameBuffer.SignaledEntities;
55 Если (ReceivedSignalRanges.IsEmpty())
57   Завершает вызов без значения
60 Объявляет — TArray<FMassArchetypeHandle> ValidArchetypes;
61 Вызывает GetArchetypesMatchingOwnedQueries(EntityManager, ValidArchetypes)
63 Если (ValidArchetypes.Num() > 0)
67   Операция — struct FEntitySet { void Reset() { Entities.Reset(); } FMassArchetypeHandle Archetype; TArray<FMassEntityHandle> Entities; }
77   Объявляет — TArray<FEntitySet> EntitySets;
79   Перебор — for (const FMassArchetypeHandle& Archetype : ValidArchetypes)
81     Объявляет — FEntitySet& Set = EntitySets.AddDefaulted_GetRef();
82     Записывает в Set.Archetype значение Archetype
86   Объявляет — int32 SignalsToProcess = ReceivedSignalRanges.Num();
87   Цикл с условием — while(SignalsToProcess > 0)
89     Вызывает SignalNameLookup.Reset()
92     Перебор — for (FEntitySignalRange& Range : ReceivedSignalRanges)
94       Если (Range.bProcessed)
96         Переходит к следующей итерации — continue;
99       Объявляет — const uint64 SignalFlag = SignalNameLookup.GetOrAddSignalName(Range.SignalName);
100       Если (SignalFlag == 0)
103         Переходит к следующей итерации — continue;
107       Объявляет — TArrayView<FMassEntityHandle> Entities(&SignaledEntities[Range.Begin], Range.End - Range.Begin);
108       Объявляет — FEntitySet* PrevSet = &EntitySets[0];
109       Перебор — for (const FMassEntityHandle Entity : Entities)
112         Объявляет — FMassArchetypeHandle Archetype = EntityManager.GetArchetypeForEntity(Entity);
113         Объявляет — FEntitySet* Set = PrevSet->Archetype == Archetype ? PrevSet : EntitySets.FindByPredicate([&Archetype](const FEntitySet& Set) { return Archetype == Set.Archetype; });
114         Если (Set != nullptr)
117           Вызывает Set->Entities.Add(Entity)
118           Вызывает SignalNameLookup.AddSignalToEntity(Entity, SignalFlag)
119           Записывает в PrevSet значение Set
123       Записывает в Range.bProcessed значение true
124       Операция — SignalsToProcess--
128     Перебор — for (FEntitySet& Set : EntitySets)
130       Если (Set.Entities.Num() > 0)
132         Вызывает Context.SetEntityCollection(FMassArchetypeEntityCollection(Set.Archetype, Set.Entities, FMassArchetypeEntityCollection::FoldDuplicates))
133         Вызывает SignalEntities(EntityManager, Context, SignalNameLookup)
134         Вызывает Context.ClearEntityCollection()
136       Вызывает Set.Reset()
141 Вызывает ReceivedSignalRanges.Reset()
142 Вызывает SignaledEntities.Reset()
```

<a id="sym-1458197"></a>

## UMassSignalProcessorBase::Execute::FEntitySet::Reset

Source/Runtime/Mass/MassSignals/Private/MassSignalProcessorBase.cpp, строка 69 · function

```
void UMassSignalProcessorBase::Execute::FEntitySet::Reset()
```

Передаёт управление Entities.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает Entities.Reset()
```

<a id="sym-1458198"></a>

## UMassSignalProcessorBase::Execute::__anon05134c370102

Source/Runtime/Mass/MassSignals/Private/MassSignalProcessorBase.cpp, строка 113 · function

```
UMassSignalProcessorBase::Execute::__anon05134c370102(const FEntitySet& Set)
```

Лямбда AST · строки 113–113

```
113 Захват лямбды — [&Archetype]
113 Возвращает Archetype == Set.Archetype
```

<a id="sym-1458199"></a>

## UMassSignalProcessorBase::OnSignalReceived

Source/Runtime/Mass/MassSignals/Private/MassSignalProcessorBase.cpp, строка 145 · function

```
void UMassSignalProcessorBase::OnSignalReceived(FName SignalName,TConstArrayView<FMassEntityHandle> Entities)
```

AST · строки 145–158

```
147 Объявляет — FEntitySignalRange Range;
148 Записывает в Range.SignalName значение SignalName
150 Объявляет — UE::TRWScopeLock Lock(ReceivedSignalLock, SLT_Write);
152 Объявляет — FFrameReceivedSignals& CurrentFrameBuffer = FrameReceivedSignals[CurrentFrameBufferIndex];
154 Записывает в Range.Begin значение CurrentFrameBuffer.SignaledEntities.Num()
155 Вызывает CurrentFrameBuffer.SignaledEntities.Append(Entities.GetData(), Entities.Num())
156 Записывает в Range.End значение CurrentFrameBuffer.SignaledEntities.Num()
157 Вызывает CurrentFrameBuffer.ReceivedSignalRanges.Add(MoveTemp(Range))
```

<a id="sym-1458200"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Mass/MassSignals/Private/MassSignalSubsystem.cpp, строка 14 · prototype

```
CSV_DEFINE_CATEGORY(MassSignalsCounters,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1458201"></a>

## UMassSignalSubsystem::Initialize

Source/Runtime/Mass/MassSignals/Private/MassSignalSubsystem.cpp, строка 16 · function

```
void UMassSignalSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 16–23

```
18 Вызывает Super::Initialize(Collection)
19 Записывает в CachedWorld значение &GetWorldRef()
20 Вызывает checkf(CachedWorld, TEXT("UMassSignalSubsystem instances are expected to always be tied to a valid UWorld instance"))
22 Вызывает OverrideSubsystemTraits<UMassSignalSubsystem>(Collection)
```

<a id="sym-1458202"></a>

## UMassSignalSubsystem::Deinitialize

Source/Runtime/Mass/MassSignals/Private/MassSignalSubsystem.cpp, строка 25 · function

```
void UMassSignalSubsystem::Deinitialize()
```

AST · строки 25–29

```
27 Записывает в CachedWorld значение nullptr
28 Вызывает Super::Deinitialize()
```

<a id="sym-1458203"></a>

## UMassSignalSubsystem::Tick

Source/Runtime/Mass/MassSignals/Private/MassSignalSubsystem.cpp, строка 31 · function

```
void UMassSignalSubsystem::Tick(float DeltaTime)
```

AST · строки 31–65

```
34 Если (AutoRTFM::IsTransactional())
36   Вызывает AutoRTFM::OnCommit([WeakThis = TWeakObjectPtr(this), DeltaTime]() { if (ensure(WeakThis.IsValid())) { WeakThis->Tick(DeltaTime); } })
44   Завершает вызов без значения
47 Вызывает CA_ASSUME(CachedWorld)
48 Объявляет — const double CurrentTime = CachedWorld->GetTimeSeconds();
50 Вызывает UE_MT_SCOPED_WRITE_ACCESS(DelayedSignalsAccessDetector)
52 Цикл — for (int i = 0; i < DelayedSignals.Num();)
54   Объявляет — FDelayedSignal& DelayedSignal = DelayedSignals[i];
55   Если (DelayedSignal.TargetTimestamp <= CurrentTime)
57     Вызывает SignalEntities(DelayedSignal.SignalName, MakeArrayView(DelayedSignal.Entities))
58     Вызывает DelayedSignals.RemoveAtSwap(i, EAllowShrinking::No)
60   Иначе
62     Операция — i++
```

<a id="sym-1458204"></a>

## UMassSignalSubsystem::Tick::__anon9fe10ecb0102

Source/Runtime/Mass/MassSignals/Private/MassSignalSubsystem.cpp, строка 37 · function

```
UMassSignalSubsystem::Tick::__anon9fe10ecb0102()
```

Лямбда AST · строки 37–42

```
36 Захват лямбды — [WeakThis = TWeakObjectPtr(this), DeltaTime]
38 Если (ensure(WeakThis.IsValid()))
40   Вызывает WeakThis->Tick(DeltaTime)
```

<a id="sym-1458205"></a>

## UMassSignalSubsystem::GetStatId

Source/Runtime/Mass/MassSignals/Private/MassSignalSubsystem.cpp, строка 67 · function

```
TStatId UMassSignalSubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UMassSignalSubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UMassSignalSubsystem, STATGROUP_Tickables)
```

<a id="sym-1458206"></a>

## UMassSignalSubsystem::SignalEntity

Source/Runtime/Mass/MassSignals/Private/MassSignalSubsystem.cpp, строка 72 · function

```
void UMassSignalSubsystem::SignalEntity(FName SignalName,const FMassEntityHandle Entity)
```

AST · строки 72–76

```
74 Вызывает checkf(Entity.IsSet(), TEXT("Expecting a valid entity to signal"))
75 Вызывает SignalEntities(SignalName, MakeArrayView(&Entity, 1))
```

<a id="sym-1458207"></a>

## UMassSignalSubsystem::SignalEntities

Source/Runtime/Mass/MassSignals/Private/MassSignalSubsystem.cpp, строка 78 · function

```
void UMassSignalSubsystem::SignalEntities(FName SignalName,TConstArrayView<FMassEntityHandle> Entities)
```

AST · строки 78–90

```
80 Вызывает checkf(Entities.Num() > 0, TEXT("Expecting entities to signal"))
81 Объявляет — const UE::MassSignal::FSignalDelegate& SignalDelegate = GetSignalDelegateByName(SignalName);
82 Вызывает SignalDelegate.Broadcast(SignalName, Entities)
84 Ветка препроцессора — #if CSV_PROFILER_STATS
85   Вызывает FCsvProfiler::RecordCustomStat(*SignalName.ToString(), CSV_CATEGORY_INDEX(MassSignalsCounters), Entities.Num(), ECsvCustomStatOp::Accumulate)
88 Вызывает UE_CVLOG(Entities.Num() == 1, this, LogMassSignals, Log, TEXT("Raising signal [%s] to entity [%s]"), *SignalName.ToString(), *Entities[0].DebugGetDescription())
89 Вызывает UE_CVLOG(Entities.Num() > 1, this, LogMassSignals, Log, TEXT("Raising signal [%s] to %d entities"), *SignalName.ToString(), Entities.Num())
```

<a id="sym-1458208"></a>

## UMassSignalSubsystem::DelaySignalEntity

Source/Runtime/Mass/MassSignals/Private/MassSignalSubsystem.cpp, строка 92 · function

```
void UMassSignalSubsystem::DelaySignalEntity(FName SignalName,const FMassEntityHandle Entity,const float DelayInSeconds)
```

AST · строки 92–96

```
94 Вызывает checkf(Entity.IsSet(), TEXT("Expecting a valid entity to signal"))
95 Вызывает DelaySignalEntities(SignalName, MakeArrayView(&Entity, 1), DelayInSeconds)
```

<a id="sym-1458209"></a>

## UMassSignalSubsystem::DelaySignalEntities

Source/Runtime/Mass/MassSignals/Private/MassSignalSubsystem.cpp, строка 98 · function

```
void UMassSignalSubsystem::DelaySignalEntities(FName SignalName,TConstArrayView<FMassEntityHandle> Entities,const float DelayInSeconds)
```

AST · строки 98–116

```
105 Вызывает UE_MT_SCOPED_WRITE_ACCESS(DelayedSignalsAccessDetector)
107 Объявляет — FDelayedSignal& DelayedSignal = DelayedSignals.Emplace_GetRef();
108 Записывает в DelayedSignal.SignalName значение SignalName
109 Записывает в DelayedSignal.Entities значение Entities
111 Вызывает check(CachedWorld)
112 Записывает в DelayedSignal.TargetTimestamp значение CachedWorld->GetTimeSeconds() + DelayInSeconds
114 Вызывает UE_CVLOG(Entities.Num() == 1, this, LogMassSignals, Log, TEXT("Delay signal [%s] to entity [%s] in %.2f"), *SignalName.ToString(), *Entities[0].DebugGetDescription(), DelayInSeconds)
115 Вызывает UE_CVLOG(Entities.Num() > 1,this, LogMassSignals, Log, TEXT("Delay signal [%s] to %d entities in %.2f"), *SignalName.ToString(), Entities.Num(), DelayInSeconds)
```

<a id="sym-1458210"></a>

## UMassSignalSubsystem::SignalEntityDeferred

Source/Runtime/Mass/MassSignals/Private/MassSignalSubsystem.cpp, строка 118 · function

```
void UMassSignalSubsystem::SignalEntityDeferred(FMassExecutionContext & Context,FName SignalName,const FMassEntityHandle Entity)
```

AST · строки 118–122

```
120 Вызывает checkf(Entity.IsSet(), TEXT("Expecting a valid entity to signal"))
121 Вызывает SignalEntitiesDeferred(Context, SignalName, MakeArrayView(&Entity, 1))
```

<a id="sym-1458211"></a>

## UMassSignalSubsystem::SignalEntitiesDeferred

Source/Runtime/Mass/MassSignals/Private/MassSignalSubsystem.cpp, строка 124 · function

```
void UMassSignalSubsystem::SignalEntitiesDeferred(FMassExecutionContext & Context,FName SignalName,TConstArrayView<FMassEntityHandle> Entities)
```

AST · строки 124–135

```
126 Вызывает checkf(Entities.Num() > 0, TEXT("Expecting entities to signal"))
127 Вызывает Context.Defer().PushCommand<FMassDeferredSetCommand>([SignalName, InEntities = TArray<FMassEntityHandle>(Entities)](const FMassEntityManager& InOutEntityManager) { UMassSignalSubsystem* SignalSubsystem = UWorld::GetSubsystem<UMassSignalSubsystem>(InOutEntityManager.GetWorld()); SignalSubsystem->SignalEntities(SignalName, InEntities); })
133 Вызывает UE_CVLOG(Entities.Num() == 1, this, LogMassSignals, Log, TEXT("Raising deferred signal [%s] to entity [%s]"), *SignalName.ToString(), *Entities[0].DebugGetDescription())
134 Вызывает UE_CVLOG(Entities.Num() > 1, this, LogMassSignals, Log, TEXT("Raising deferred signal [%s] to %d entities"), *SignalName.ToString(), Entities.Num())
```

<a id="sym-1458212"></a>

## UMassSignalSubsystem::SignalEntitiesDeferred::__anon9fe10ecb0202

Source/Runtime/Mass/MassSignals/Private/MassSignalSubsystem.cpp, строка 128 · function

```
UMassSignalSubsystem::SignalEntitiesDeferred::__anon9fe10ecb0202(const FMassEntityManager& InOutEntityManager)
```

Лямбда AST · строки 128–131

```
127 Захват лямбды — [SignalName, InEntities = TArray<FMassEntityHandle>(Entities)]
129 Объявляет — UMassSignalSubsystem* SignalSubsystem = UWorld::GetSubsystem<UMassSignalSubsystem>(InOutEntityManager.GetWorld());
130 Вызывает SignalSubsystem->SignalEntities(SignalName, InEntities)
```

<a id="sym-1458213"></a>

## UMassSignalSubsystem::DelaySignalEntityDeferred

Source/Runtime/Mass/MassSignals/Private/MassSignalSubsystem.cpp, строка 137 · function

```
void UMassSignalSubsystem::DelaySignalEntityDeferred(FMassExecutionContext & Context,FName SignalName,const FMassEntityHandle Entity,const float DelayInSeconds)
```

AST · строки 137–141

```
139 Вызывает checkf(Entity.IsSet(), TEXT("Expecting a valid entity to signal"))
140 Вызывает DelaySignalEntitiesDeferred(Context, SignalName, MakeArrayView(&Entity, 1), DelayInSeconds)
```

<a id="sym-1458214"></a>

## UMassSignalSubsystem::DelaySignalEntitiesDeferred

Source/Runtime/Mass/MassSignals/Private/MassSignalSubsystem.cpp, строка 143 · function

```
void UMassSignalSubsystem::DelaySignalEntitiesDeferred(FMassExecutionContext & Context,FName SignalName,TConstArrayView<FMassEntityHandle> Entities,const float DelayInSeconds)
```

AST · строки 143–154

```
145 Вызывает checkf(Entities.Num() > 0, TEXT("Expecting entities to signal"))
146 Вызывает Context.Defer().PushCommand<FMassDeferredSetCommand>([SignalName, InEntities = TArray<FMassEntityHandle>(Entities), DelayInSeconds](const FMassEntityManager& InOutEntityManager) { UMassSignalSubsystem* SignalSubsystem = UWorld::GetSubsystem<UMassSignalSubsystem>(InOutEntityManager.GetWorld()); SignalSubsystem->DelaySignalEntities(SignalName, InEntities, DelayInSeconds); })
152 Вызывает UE_CVLOG(Entities.Num() == 1, this, LogMassSignals, Log, TEXT("Delay deferred signal [%s] to entity [%s] in %.2f"), *SignalName.ToString(), *Entities[0].DebugGetDescription(), DelayInSeconds)
153 Вызывает UE_CVLOG(Entities.Num() > 1,this, LogMassSignals, Log, TEXT("Delay deferred signal [%s] to %d entities in %.2f"), *SignalName.ToString(), Entities.Num(), DelayInSeconds)
```

<a id="sym-1458215"></a>

## UMassSignalSubsystem::DelaySignalEntitiesDeferred::__anon9fe10ecb0302

Source/Runtime/Mass/MassSignals/Private/MassSignalSubsystem.cpp, строка 147 · function

```
UMassSignalSubsystem::DelaySignalEntitiesDeferred::__anon9fe10ecb0302(const FMassEntityManager& InOutEntityManager)
```

Лямбда AST · строки 147–150

```
146 Захват лямбды — [SignalName, InEntities = TArray<FMassEntityHandle>(Entities), DelayInSeconds]
148 Объявляет — UMassSignalSubsystem* SignalSubsystem = UWorld::GetSubsystem<UMassSignalSubsystem>(InOutEntityManager.GetWorld());
149 Вызывает SignalSubsystem->DelaySignalEntities(SignalName, InEntities, DelayInSeconds)
```

<a id="sym-1458216"></a>

## FMassSignalNameLookup::GetOrAddSignalName

Source/Runtime/Mass/MassSignals/Private/MassSignalTypes.cpp, строка 6 · function

```
uint64 FMassSignalNameLookup::GetOrAddSignalName(const FName SignalName)
```

AST · строки 6–18

```
8 Объявляет — int32 Index = SignalNames.Find(SignalName);
9 Если (Index == INDEX_NONE)
11   Если (SignalNames.Num() >= MaxSignalNames)
13     Возвращает 0
15   Записывает в Index значение SignalNames.Add(SignalName)
17 Возвращает 1ULL << Index
```

<a id="sym-1458217"></a>

## FMassSignalNameLookup::AddSignalToEntity

Source/Runtime/Mass/MassSignals/Private/MassSignalTypes.cpp, строка 20 · function

```
void FMassSignalNameLookup::AddSignalToEntity(const FMassEntityHandle Entity,const uint64 SignalFlag)
```

AST · строки 20–24

```
22 Объявляет — uint64& Signals = EntitySignals.FindOrAdd(Entity, 0);
23 Обновляет Signals операцией |= с SignalFlag
```

<a id="sym-1458218"></a>

## FMassSignalNameLookup::GetSignalsForEntity

Source/Runtime/Mass/MassSignals/Private/MassSignalTypes.cpp, строка 26 · function

```
void FMassSignalNameLookup::GetSignalsForEntity(const FMassEntityHandle Entity,TArray<FName> & OutSignals) const
```

AST · строки 26–42

```
28 Вызывает OutSignals.Reset()
29 Если (const uint64* Signals = EntitySignals.Find(Entity))
31   Объявляет — const uint64 Start = FMath::CountTrailingZeros64(*Signals);
32   Объявляет — const uint64 End = FMath::CountLeadingZeros64(*Signals);
33   Цикл — for (uint64 i = Start; i < 64 - End; i++)
35     Объявляет — const uint64 SignalFlag = 1ULL << i;
36     Если ((*Signals) & SignalFlag)
38       Вызывает OutSignals.Add(SignalNames[(uint32)i])
```

<a id="sym-1458219"></a>

## FMassSignalNameLookup::Reset

Source/Runtime/Mass/MassSignals/Private/MassSignalTypes.cpp, строка 44 · function

```
void FMassSignalNameLookup::Reset()
```

AST · строки 44–48

```
46 Вызывает SignalNames.Reset()
47 Вызывает EntitySignals.Reset()
```

<a id="sym-1458220"></a>

## FMassSignalsModule::StartupModule

Source/Runtime/Mass/MassSignals/Private/MassSignalsModule.cpp, строка 13 · prototype

```
void FMassSignalsModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-1458221"></a>

## FMassSignalsModule::ShutdownModule

Source/Runtime/Mass/MassSignals/Private/MassSignalsModule.cpp, строка 14 · prototype

```
void FMassSignalsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458223)

<a id="sym-1458222"></a>

## IMPLEMENT_MODULE

Source/Runtime/Mass/MassSignals/Private/MassSignalsModule.cpp, строка 17 · function

```
IMPLEMENT_MODULE(FMassSignalsModule,MassSignals)
```

Границы Ctags · строки 17–24

```
22 Пустое тело функции.
```

<a id="sym-1458223"></a>

## FMassSignalsModule::ShutdownModule

Source/Runtime/Mass/MassSignals/Private/MassSignalsModule.cpp, строка 27 · function

```
void FMassSignalsModule::ShutdownModule()
```

AST · строки 27–31

```
28 Пустое тело функции.
```

<a id="sym-1458224"></a>

## IMassSignalsModule::Get

Source/Runtime/Mass/MassSignals/Public/IMassSignalsModule.h, строка 25 · function

```
IMassSignalsModule & IMassSignalsModule::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked<IMassSignalsModule>( "MassSignals" )
```

<a id="sym-1458225"></a>

## IMassSignalsModule::IsAvailable

Source/Runtime/Mass/MassSignals/Public/IMassSignalsModule.h, строка 35 · function

```
bool IMassSignalsModule::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded( "MassSignals" )
```

<a id="sym-1458226"></a>

## UMassSignalProcessorBase::UMassSignalProcessorBase

Source/Runtime/Mass/MassSignals/Public/MassSignalProcessorBase.h, строка 27 · prototype

```
UE_API UMassSignalProcessorBase::UMassSignalProcessorBase(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1459.md#sym-1458193)

<a id="sym-1458227"></a>

## UMassSignalProcessorBase::BeginDestroy

Source/Runtime/Mass/MassSignals/Public/MassSignalProcessorBase.h, строка 30 · prototype

```
UE_API void UMassSignalProcessorBase::BeginDestroy()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458194)

<a id="sym-1458228"></a>

## UMassSignalProcessorBase::ConfigureQueries

Source/Runtime/Mass/MassSignals/Public/MassSignalProcessorBase.h, строка 33 · function

```
void UMassSignalProcessorBase::ConfigureQueries(const TSharedRef<FMassEntityManager> &)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1458229"></a>

## UMassSignalProcessorBase::SignalEntities

Source/Runtime/Mass/MassSignals/Public/MassSignalProcessorBase.h, строка 41 · prototype

```
void UMassSignalProcessorBase::SignalEntities(FMassEntityManager & EntityManager,FMassExecutionContext & Context,FMassSignalNameLookup & EntitySignals)
```

Явное объявление · строки 41–41

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1458230"></a>

## UMassSignalProcessorBase::OnSignalReceived

Source/Runtime/Mass/MassSignals/Public/MassSignalProcessorBase.h, строка 48 · prototype

```
UE_API void UMassSignalProcessorBase::OnSignalReceived(FName SignalName,TConstArrayView<FMassEntityHandle> Entities)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458199)

Комментарий исходника

```
Callback that is being called when new signal is raised
@param SignalName is the name of the signal being raised
@param Entities are the targeted entities for this signal
```

<a id="sym-1458231"></a>

## UMassSignalProcessorBase::Execute

Source/Runtime/Mass/MassSignals/Public/MassSignalProcessorBase.h, строка 55 · prototype

```
UE_API void UMassSignalProcessorBase::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458196)

Комментарий исходника

```
Execution method for this processor
@param EntitySubsystem is the system to execute the lambdas on each entity chunk
@param Context is the execution context to be passed when executing the lambdas
```

<a id="sym-1458232"></a>

## UMassSignalProcessorBase::ShouldAllowQueryBasedPruning

Source/Runtime/Mass/MassSignals/Public/MassSignalProcessorBase.h, строка 61 · function

```
bool UMassSignalProcessorBase::ShouldAllowQueryBasedPruning(const bool bRuntimeMode=true) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–61

```
61 Возвращает false
```

<a id="sym-1458233"></a>

## UMassSignalProcessorBase::SubscribeToSignal

Source/Runtime/Mass/MassSignals/Public/MassSignalProcessorBase.h, строка 68 · prototype

```
UE_API void UMassSignalProcessorBase::SubscribeToSignal(UMassSignalSubsystem & SignalSubsystem,const FName SignalName)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458195)

Комментарий исходника

```
To receive notification about a particular signal, you need to subscribe to it.
@param SignalName is the name of the signal to receive notification about
```

<a id="sym-1458234"></a>

## UE::MassSignal::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Mass/MassSignals/Public/MassSignalSubsystem.h, строка 18 · prototype

```
UE::MassSignal::DECLARE_MULTICAST_DELEGATE_TwoParams(FSignalDelegate,FName,TConstArrayView<FMassEntityHandle>)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FSignalDelegate,FName,TConstArrayView<FMassEntityHandle>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1458235"></a>

## UMassSignalSubsystem::GetSignalDelegateByName

Source/Runtime/Mass/MassSignals/Public/MassSignalSubsystem.h, строка 35 · function

```
UE::MassSignal::FSignalDelegate & UMassSignalSubsystem::GetSignalDelegateByName(FName SignalName)
```

Возвращает результат NamedSignals.FindOrAdd с аргументами SignalName. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 35–38

```
37 Возвращает NamedSignals.FindOrAdd(SignalName)
```

<a id="sym-1458236"></a>

## UMassSignalSubsystem::SignalEntity

Source/Runtime/Mass/MassSignals/Public/MassSignalSubsystem.h, строка 45 · prototype

```
void UMassSignalSubsystem::SignalEntity(FName SignalName,const FMassEntityHandle Entity)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458206)

Комментарий исходника

```
Inform a single entity of a signal being raised
@param SignalName is the name of the signal raised
@param Entity entity that should be informed that signal 'SignalName' was raised
```

<a id="sym-1458237"></a>

## UMassSignalSubsystem::SignalEntities

Source/Runtime/Mass/MassSignals/Public/MassSignalSubsystem.h, строка 52 · prototype

```
void UMassSignalSubsystem::SignalEntities(FName SignalName,TConstArrayView<FMassEntityHandle> Entities)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458207)

Комментарий исходника

```
Inform multiple entities of a signal being raised
@param SignalName is the name of the signal raised
@param Entities list of entities that should be informed that signal 'SignalName' was raised
```

<a id="sym-1458238"></a>

## UMassSignalSubsystem::DelaySignalEntity

Source/Runtime/Mass/MassSignals/Public/MassSignalSubsystem.h, строка 60 · prototype

```
void UMassSignalSubsystem::DelaySignalEntity(FName SignalName,const FMassEntityHandle Entity,const float DelayInSeconds)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458208)

Комментарий исходника

```
Inform a single entity of a signal being raised in a certain amount of seconds
@param SignalName is the name of the signal raised
@param Entity entity that should be informed that signal 'SignalName' was raised
@param DelayInSeconds is the amount of time before signaling the entity
```

<a id="sym-1458239"></a>

## UMassSignalSubsystem::DelaySignalEntities

Source/Runtime/Mass/MassSignals/Public/MassSignalSubsystem.h, строка 68 · prototype

```
void UMassSignalSubsystem::DelaySignalEntities(FName SignalName,TConstArrayView<FMassEntityHandle> Entities,const float DelayInSeconds)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458209)

Комментарий исходника

```
Inform multiple entities of a signal being raised in a certain amount of seconds
@param SignalName is the name of the signal raised
@param Entities being informed of the raised signal
@param DelayInSeconds is the amount of time before signaling the entities
```

<a id="sym-1458240"></a>

## UMassSignalSubsystem::SignalEntityDeferred

Source/Runtime/Mass/MassSignals/Public/MassSignalSubsystem.h, строка 76 · prototype

```
void UMassSignalSubsystem::SignalEntityDeferred(FMassExecutionContext & Context,FName SignalName,const FMassEntityHandle Entity)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458210)

Комментарий исходника

```
Inform single entity of a signal being raised asynchronously using the Mass Command Buffer
@param Context is the Entity System execution context to push the async command
@param SignalName is the name of the signal raised
@param Entity entity that should be informed that signal 'SignalName' was raised
```

<a id="sym-1458241"></a>

## UMassSignalSubsystem::SignalEntitiesDeferred

Source/Runtime/Mass/MassSignals/Public/MassSignalSubsystem.h, строка 84 · prototype

```
void UMassSignalSubsystem::SignalEntitiesDeferred(FMassExecutionContext & Context,FName SignalName,TConstArrayView<FMassEntityHandle> Entities)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458211)

Комментарий исходника

```
Inform multiple entities of a signal being raised asynchronously using the Mass Command Buffer
@param Context is the Entity System execution context to push the async command
@param SignalName is the name of the signal raised
@param Entities list of entities that should be informed that signal 'SignalName' was raised
```

<a id="sym-1458242"></a>

## UMassSignalSubsystem::DelaySignalEntityDeferred

Source/Runtime/Mass/MassSignals/Public/MassSignalSubsystem.h, строка 93 · prototype

```
void UMassSignalSubsystem::DelaySignalEntityDeferred(FMassExecutionContext & Context,FName SignalName,const FMassEntityHandle Entity,const float DelayInSeconds)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458213)

Комментарий исходника

```
Inform single entity of a signal being raised asynchronously using the Mass Command Buffer
@param Context is the Entity System execution context to push the async command
@param SignalName is the name of the signal raised
@param Entity entity that should be informed that signal 'SignalName' was raised
@param DelayInSeconds is the amount of time before signaling the entities
```

<a id="sym-1458243"></a>

## UMassSignalSubsystem::DelaySignalEntitiesDeferred

Source/Runtime/Mass/MassSignals/Public/MassSignalSubsystem.h, строка 102 · prototype

```
void UMassSignalSubsystem::DelaySignalEntitiesDeferred(FMassExecutionContext & Context,FName SignalName,TConstArrayView<FMassEntityHandle> Entities,const float DelayInSeconds)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458214)

Комментарий исходника

```
Inform multiple entities of a signal being raised asynchronously using the Mass Command Buffer
@param Context is the Entity System execution context to push the async command
@param SignalName is the name of the signal raised
@param Entities being informed of that signal was raised
@param DelayInSeconds is the amount of time before signaling the entities
```

<a id="sym-1458244"></a>

## UMassSignalSubsystem::Initialize

Source/Runtime/Mass/MassSignals/Public/MassSignalSubsystem.h, строка 106 · prototype

```
void UMassSignalSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458201)

Комментарий исходника

```
USubsystem implementation Begin
```

<a id="sym-1458245"></a>

## UMassSignalSubsystem::Deinitialize

Source/Runtime/Mass/MassSignals/Public/MassSignalSubsystem.h, строка 107 · prototype

```
void UMassSignalSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458202)

<a id="sym-1458246"></a>

## UMassSignalSubsystem::Tick

Source/Runtime/Mass/MassSignals/Public/MassSignalSubsystem.h, строка 110 · prototype

```
void UMassSignalSubsystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458203)

<a id="sym-1458247"></a>

## UMassSignalSubsystem::GetStatId

Source/Runtime/Mass/MassSignals/Public/MassSignalSubsystem.h, строка 111 · prototype

```
TStatId UMassSignalSubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458205)

<a id="sym-1458248"></a>

## UMassSignalSubsystem::UE_MT_DECLARE_RW_ACCESS_DETECTOR

Source/Runtime/Mass/MassSignals/Public/MassSignalSubsystem.h, строка 114 · prototype

```
UMassSignalSubsystem::UE_MT_DECLARE_RW_ACCESS_DETECTOR(DelayedSignalsAccessDetector)
```

[Одноимённые определения макроса](macros.md#macro-1949)

Комментарий исходника

```
Multithreading access detector to validate accesses to the list of delayed signals
```

<a id="sym-1458249"></a>

## FMassSignalNameLookup::GetOrAddSignalName

Source/Runtime/Mass/MassSignals/Public/MassSignalTypes.h, строка 27 · prototype

```
uint64 FMassSignalNameLookup::GetOrAddSignalName(const FName SignalName)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458216)

Комментарий исходника

```
Retrieve if it is already registered or adds new signal to the lookup and return the bitflag for that Signal
@SignalName is the name of the signal to retrieve or add to the lookup.
@return bitflag describing the name, or 0 if max names is reached.
```

<a id="sym-1458250"></a>

## FMassSignalNameLookup::AddSignalToEntity

Source/Runtime/Mass/MassSignals/Public/MassSignalTypes.h, строка 34 · prototype

```
void FMassSignalNameLookup::AddSignalToEntity(const FMassEntityHandle Entity,const uint64 SignalFlag)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458217)

Комментарий исходника

```
Adds specified Signal name bitflag to an entity 
@param Entity is the entity where the signal has been raised
@param SignalFlag is the actual bitflag describing the signal
```

<a id="sym-1458251"></a>

## FMassSignalNameLookup::GetSignalsForEntity

Source/Runtime/Mass/MassSignals/Public/MassSignalTypes.h, строка 40 · prototype

```
void FMassSignalNameLookup::GetSignalsForEntity(const FMassEntityHandle Entity,TArray<FName> & OutSignals) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458218)

Комментарий исходника

```
Retrieve for a specific entity the raised signal this frame
@return Array of signal names raised for this entity
```

<a id="sym-1458252"></a>

## FMassSignalNameLookup::Reset

Source/Runtime/Mass/MassSignals/Public/MassSignalTypes.h, строка 43 · prototype

```
void FMassSignalNameLookup::Reset()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458219)

Комментарий исходника

```
Empties the name lookup and entity signals
```

<a id="sym-1458253"></a>

## UE::Mass::SanitizeChunkMemorySize

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 28 · prototype

```
uint32 UE::Mass::SanitizeChunkMemorySize(const uint32 InChunkMemorySize,const bool bLogMismatch=true)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458430)

<a id="sym-1458254"></a>

## UE::Mass::FChunkSparseElements::FChunkSparseElements

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 32 · prototype

```
UE::Mass::FChunkSparseElements::FChunkSparseElements()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1458255"></a>

## UE::Mass::FChunkSparseElements::FChunkSparseElements

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 33 · function

```
UE::Mass::FChunkSparseElements::FChunkSparseElements(const uint32 NumEntitiesPerChunk)
```

Передаёт управление Init с аргументами NumEntitiesPerChunk. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает Init(NumEntitiesPerChunk)
```

<a id="sym-1458256"></a>

## UE::Mass::FChunkSparseElements::Init

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 38 · function

```
void UE::Mass::FChunkSparseElements::Init(const uint32 NumEntitiesPerChunk)
```

Передаёт управление PerEntityElements.AddDefaulted с аргументами NumEntitiesPerChunk. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает PerEntityElements.AddDefaulted(NumEntitiesPerChunk)
```

<a id="sym-1458257"></a>

## UE::Mass::FChunkSparseElements::Add

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 44 · prototype

```
bool UE::Mass::FChunkSparseElements::Add(const FMassRawEntityInChunkData & EntityInChunkHandle,TNotNull<const UScriptStruct * > ElementType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458431)

Комментарий исходника

```
@return whether it is the first instance of ElementType added to this chunk, i.e. SparseElementsPresent has been modified
```

<a id="sym-1458258"></a>

## UE::Mass::FChunkSparseElements::Remove

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 46 · prototype

```
bool UE::Mass::FChunkSparseElements::Remove(const FMassRawEntityInChunkData & EntityInChunkHandle,TNotNull<const UScriptStruct * > ElementType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458432)

Комментарий исходника

```
@return whether it is the last instance of ElementType removes from this chunk, i.e. SparseElementsPresent has been modified
```

<a id="sym-1458259"></a>

## UE::Mass::FChunkSparseElements::UpdateElementsPresenceOnEntityRemoval

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 48 · prototype

```
bool UE::Mass::FChunkSparseElements::UpdateElementsPresenceOnEntityRemoval(const int32 IndexWithinChunk)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458433)

Комментарий исходника

```
@return whether SparseElementsPresent has been modified
```

<a id="sym-1458260"></a>

## UE::Mass::FChunkSparseElements::BatchAdd

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 51 · prototype

```
bool UE::Mass::FChunkSparseElements::BatchAdd(TNotNull<const UScriptStruct * > ElementType,int32 SubchunkStart,int32 RangeLength)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458434)

Комментарий исходника

```
@return whether these are the first instances of ElementType added to this chunk, i.e. SparseElementsPresent has been modified
```

<a id="sym-1458261"></a>

## UE::Mass::FChunkSparseElements::BatchRemove

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 53 · prototype

```
bool UE::Mass::FChunkSparseElements::BatchRemove(TNotNull<const UScriptStruct * > ElementType,int32 SubchunkStart,int32 RangeLength)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458435)

Комментарий исходника

```
@return whether these are the last instances of ElementType removed this chunk, i.e. SparseElementsPresent has been modified
```

<a id="sym-1458262"></a>

## UE::Mass::FChunkSparseElements::IsEmpty

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 55 · function

```
bool UE::Mass::FChunkSparseElements::IsEmpty() const
```

Возвращает результат PerEntityElements.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает PerEntityElements.IsEmpty()
```

<a id="sym-1458263"></a>

## UE::Mass::FChunkSparseElements::Contains

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 60 · prototype

```
bool UE::Mass::FChunkSparseElements::Contains(const FMassRawEntityInChunkData & EntityInChunkHandle,TNotNull<const UScriptStruct * > ElementType) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458436)

<a id="sym-1458264"></a>

## UE::Mass::FChunkSparseElements::Contains

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 62 · function

```
bool UE::Mass::FChunkSparseElements::Contains(TNotNull<const UScriptStruct * > ElementType) const
```

Возвращает результат SparseElementsPresent.Contains с аргументами ElementType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает SparseElementsPresent.Contains(ElementType)
```

<a id="sym-1458265"></a>

## UE::Mass::FChunkSparseElements::HasElementsInRange

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 67 · function

```
bool UE::Mass::FChunkSparseElements::HasElementsInRange(int32 IndexWithinChunk,int32 Num) const
```

AST · строки 67–78

```
69 Цикл — for (int32 Index = 0; Index < Num; ++Index)
71   Если (PerEntityElements.IsValidIndex(IndexWithinChunk + Index) && PerEntityElements[IndexWithinChunk + Index].IsEmpty() == false)
74     Возвращает true
77 Возвращает false
```

<a id="sym-1458266"></a>

## UE::Mass::FChunkSparseElements::MoveElementsFrom

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 85 · prototype

```
bool UE::Mass::FChunkSparseElements::MoveElementsFrom(FChunkSparseElements & OriginalSparseElements,int32 OriginalIndexWithinChunk,int32 NewIndexWithinChunk,int32 Num)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458438)

Комментарий исходника

```
Moves Num sparse elements bitsets from OriginalSparseElements, starting at index OriginalIndexWithinChunk
to `this` FChunkSparseElements instances, starting at index NewIndexWithinChunk
@return true if any bits have been added to or remove from SparseElementsPresent, both from `this` and OriginalSparseElements (if it's not the same).
```

<a id="sym-1458267"></a>

## UE::Mass::FChunkSparseElements::GetSparseElementsPresent

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 87 · function

```
const FMassElementBitSet & UE::Mass::FChunkSparseElements::GetSparseElementsPresent() const
```

Границы Ctags · строки 87–90

```
89 Возвращает SparseElementsPresent
```

<a id="sym-1458268"></a>

## UE::Mass::FChunkSparseElements::GetElementsForEntity

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 92 · function

```
FMassElementBitSet & UE::Mass::FChunkSparseElements::GetElementsForEntity(const FMassRawEntityInChunkData & EntityInChunkHandle)
```

Границы Ctags · строки 92–96

```
94 Вызывает check(PerEntityElements.IsEmpty() == false)
95 Возвращает PerEntityElements[EntityInChunkHandle.IndexWithinChunk]
```

<a id="sym-1458269"></a>

## UE::Mass::FChunkSparseElements::GetElementsForEntity

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 98 · function

```
const FMassElementBitSet & UE::Mass::FChunkSparseElements::GetElementsForEntity(const FMassRawEntityInChunkData & EntityInChunkHandle) const
```

Границы Ctags · строки 98–102

```
100 Вызывает check(PerEntityElements.IsEmpty() == false)
101 Возвращает PerEntityElements[EntityInChunkHandle.IndexWithinChunk]
```

<a id="sym-1458270"></a>

## UE::Mass::FChunkSparseElements::GetElementsForEntityUnsafe

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 104 · function

```
FMassElementBitSet & UE::Mass::FChunkSparseElements::GetElementsForEntityUnsafe(const int32 Index)
```

Границы Ctags · строки 104–108

```
106 Вызывает check(PerEntityElements.IsValidIndex(Index))
107 Возвращает PerEntityElements[Index]
```

<a id="sym-1458271"></a>

## UE::Mass::FChunkSparseElements::GetAllocatedSize

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 115 · prototype

```
SIZE_T UE::Mass::FChunkSparseElements::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458437)

Комментарий исходника

```
Reports the size of memory allocations owned by this instance, including the per-entity bitset payloads
and the FElementCounter dense arrays. Returns 0 when the instance has not been initialized
(i.e. IsEmpty() == true).
```

<a id="sym-1458272"></a>

## UE::Mass::FChunkSparseElements::FElementCounter::Get

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 123 · function

```
uint16 & UE::Mass::FChunkSparseElements::FElementCounter::Get(const int32 TypeIndex)
```

Границы Ctags · строки 123–149

```
125 Если (LIKELY(DenseIndexToElementIndex.IsValidIndex(LastAccessedDenseIndex) && DenseIndexToElementIndex[LastAccessedDenseIndex] == TypeIndex))
128   Возвращает DenseCounters[LastAccessedDenseIndex]
130 Если (UNLIKELY(DenseIndexToElementIndex.IsEmpty()))
133   Записывает в LastAccessedDenseIndex значение DenseIndexToElementIndex.Add(static_cast<uint16>(TypeIndex))
134   Возвращает DenseCounters.Add_GetRef(0)
137 Объявляет — const int32 DenseIndex = Algo::LowerBound(DenseIndexToElementIndex, TypeIndex);
138 Записывает в LastAccessedDenseIndex значение DenseIndex
140 Если (DenseIndex == DenseIndexToElementIndex.Num() || DenseIndexToElementIndex[DenseIndex] != TypeIndex)
144   Вызывает DenseIndexToElementIndex.Insert(static_cast<uint16>(TypeIndex), DenseIndex)
145   Возвращает DenseCounters.Insert_GetRef(0, DenseIndex)
148 Возвращает DenseCounters[DenseIndex]
```

<a id="sym-1458273"></a>

## UE::Mass::FChunkSparseElements::FElementCounter::GetAllocatedSize

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 151 · function

```
SIZE_T UE::Mass::FChunkSparseElements::FElementCounter::GetAllocatedSize() const
```

AST · строки 151–154

```
153 Возвращает DenseCounters.GetAllocatedSize() + DenseIndexToElementIndex.GetAllocatedSize()
```

<a id="sym-1458274"></a>

## FMassArchetypeChunk::FMassArchetypeChunk

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 179 · function

```
FMassArchetypeChunk::FMassArchetypeChunk(const SIZE_T InAllocSize,TConstArrayView<FInstancedStruct> InChunkFragmentTemplates,const FMassArchetypeSharedFragmentValues & InSharedFragmentValues)
```

AST · строки 179–187

```
180 Инициализирует — : AllocSize(InAllocSize) , ChunkFragmentData(InChunkFragmentTemplates) , SharedFragmentValues(InSharedFragmentValues)
185 Вызывает LLM_SCOPE_BYNAME(TEXT("Mass/ArchetypeChunk"))
186 Записывает в RawMemory значение static_cast<uint8*>(FMemory::Malloc(AllocSize))
```

<a id="sym-1458275"></a>

## FMassArchetypeChunk::~FMassArchetypeChunk

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 189 · function

```
FMassArchetypeChunk::~FMassArchetypeChunk()
```

AST · строки 189–197

```
192 Если (RawMemory != nullptr)
194   Вызывает FMemory::Free(RawMemory)
195   Записывает в RawMemory значение nullptr
```

<a id="sym-1458276"></a>

## FMassArchetypeChunk::GetEntityArrayElementRef

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 200 · function

```
FMassEntityHandle & FMassArchetypeChunk::GetEntityArrayElementRef(int32 ChunkBase,int32 IndexWithinChunk)
```

Границы Ctags · строки 200–206

```
202 Объявляет — uint8* RawMemoryChunkBase = RawMemory + ChunkBase;
203 Вызывает checkSlow(ChunkBase + IndexWithinChunk * sizeof(FMassEntityHandle) < AllocSize && (reinterpret_cast<SIZE_T>(RawMemoryChunkBase) % alignof(FMassEntityHandle)) == 0)
205 Возвращает reinterpret_cast<FMassEntityHandle*>(RawMemoryChunkBase)[IndexWithinChunk]
```

<a id="sym-1458277"></a>

## FMassArchetypeChunk::GetEntityArray

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 208 · function

```
const FMassEntityHandle * FMassArchetypeChunk::GetEntityArray(int32 ChunkBase) const
```

AST · строки 208–214

```
210 Объявляет — uint8* RawMemoryChunkBase = RawMemory + ChunkBase;
211 Вызывает checkSlow(ChunkBase < AllocSize && (reinterpret_cast<SIZE_T>(RawMemoryChunkBase) % alignof(FMassEntityHandle)) == 0)
213 Возвращает reinterpret_cast<const FMassEntityHandle*>(RawMemoryChunkBase)
```

<a id="sym-1458278"></a>

## FMassArchetypeChunk::GetRawMemory

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 216 · function

```
uint8 * FMassArchetypeChunk::GetRawMemory() const
```

AST · строки 216–219

```
218 Возвращает RawMemory
```

<a id="sym-1458279"></a>

## FMassArchetypeChunk::GetNumInstances

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 221 · function

```
int32 FMassArchetypeChunk::GetNumInstances() const
```

AST · строки 221–224

```
223 Возвращает NumInstances
```

<a id="sym-1458280"></a>

## FMassArchetypeChunk::HasSparseElements

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 226 · function

```
bool FMassArchetypeChunk::HasSparseElements() const
```

AST · строки 226–229

```
228 Возвращает SparseElements.IsEmpty() == false
```

<a id="sym-1458281"></a>

## FMassArchetypeChunk::GetSparseElements

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 231 · function

```
UE::Mass::FChunkSparseElements & FMassArchetypeChunk::GetSparseElements(const uint32 NumEntitiesPerChunk)
```

Границы Ctags · строки 231–238

```
233 Если (SparseElements.IsEmpty())
235   Вызывает SparseElements.Init(NumEntitiesPerChunk)
237 Возвращает SparseElements
```

<a id="sym-1458282"></a>

## FMassArchetypeChunk::GetSparseElementsUnsafe

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 245 · function

```
UE::Mass::FChunkSparseElements & FMassArchetypeChunk::GetSparseElementsUnsafe()
```

Границы Ctags · строки 245–248

```
247 Возвращает SparseElements
```

<a id="sym-1458283"></a>

## FMassArchetypeChunk::GetSparseElementsUnsafe

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 251 · function

```
const UE::Mass::FChunkSparseElements & FMassArchetypeChunk::GetSparseElementsUnsafe() const
```

Границы Ctags · строки 251–254

```
253 Возвращает SparseElements
```

<a id="sym-1458284"></a>

## FMassArchetypeChunk::GetAllocatedSize

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 261 · function

```
SIZE_T FMassArchetypeChunk::GetAllocatedSize() const
```

Возвращает результат SparseElements.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает SparseElements.GetAllocatedSize()
```

<a id="sym-1458285"></a>

## FMassArchetypeChunk::DoesMatchComposition

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 266 · function

```
bool FMassArchetypeChunk::DoesMatchComposition(const FMassElementBitSet & RequiredAllSparseElements,const FMassElementBitSet & RequiredAnySparseElements) const
```

AST · строки 266–274

```
268 Если (SparseElements.IsEmpty() == false)
270   Возвращает (RequiredAllSparseElements.IsEmpty() || SparseElements.GetSparseElementsPresent().HasAll(RequiredAllSparseElements)) && (RequiredAnySparseElements.IsEmpty() || SparseElements.GetSparseElementsPresent().HasAny(RequiredAnySparseElements))
273 Возвращает RequiredAllSparseElements.IsEmpty() && RequiredAnySparseElements.IsEmpty()
```

<a id="sym-1458286"></a>

## FMassArchetypeChunk::AddMultipleInstances

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 276 · function

```
void FMassArchetypeChunk::AddMultipleInstances(uint32 Count)
```

AST · строки 276–280

```
278 Обновляет NumInstances операцией += с Count
279 Операция — SerialModificationNumber++
```

<a id="sym-1458287"></a>

## FMassArchetypeChunk::RemoveMultipleInstances

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 282 · function

```
void FMassArchetypeChunk::RemoveMultipleInstances(uint32 Count)
```

AST · строки 282–295

```
284 Обновляет NumInstances операцией -= с Count
285 Вызывает check(NumInstances >= 0)
286 Операция — SerialModificationNumber++
290 Если (NumInstances == 0)
292   Вызывает FMemory::Free(RawMemory)
293   Записывает в RawMemory значение nullptr
```

<a id="sym-1458288"></a>

## FMassArchetypeChunk::AddInstance

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 297 · function

```
void FMassArchetypeChunk::AddInstance()
```

Передаёт управление AddMultipleInstances с аргументами 1. Сам вызов записан как отдельная инструкция.

AST · строки 297–300

```
299 Вызывает AddMultipleInstances(1)
```

<a id="sym-1458289"></a>

## FMassArchetypeChunk::RemoveInstance

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 302 · function

```
void FMassArchetypeChunk::RemoveInstance()
```

Передаёт управление RemoveMultipleInstances с аргументами 1. Сам вызов записан как отдельная инструкция.

AST · строки 302–305

```
304 Вызывает RemoveMultipleInstances(1)
```

<a id="sym-1458290"></a>

## FMassArchetypeChunk::GetSerialModificationNumber

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 307 · function

```
int32 FMassArchetypeChunk::GetSerialModificationNumber() const
```

AST · строки 307–310

```
309 Возвращает SerialModificationNumber
```

<a id="sym-1458291"></a>

## FMassArchetypeChunk::GetMutableChunkFragmentViewChecked

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 312 · function

```
FStructView FMassArchetypeChunk::GetMutableChunkFragmentViewChecked(const int32 Index)
```

Возвращает результат FStructView с аргументами ChunkFragmentData[Index]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–315

```
314 Возвращает FStructView(ChunkFragmentData[Index])
```

<a id="sym-1458292"></a>

## FMassArchetypeChunk::FindMutableChunkFragment

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 317 · function

```
FInstancedStruct * FMassArchetypeChunk::FindMutableChunkFragment(const UScriptStruct * Type)
```

AST · строки 317–323

```
319 Возвращает ChunkFragmentData.FindByPredicate([Type](const FInstancedStruct& Element) { return Element.GetScriptStruct()->IsChildOf(Type); })
```

<a id="sym-1458293"></a>

## FMassArchetypeChunk::FindMutableChunkFragment::__anon00857a2d0102

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 320 · function

```
FMassArchetypeChunk::FindMutableChunkFragment::__anon00857a2d0102(const FInstancedStruct& Element)
```

Лямбда AST · строки 320–322

```
319 Захват лямбды — [Type]
321 Возвращает Element.GetScriptStruct()->IsChildOf(Type)
```

<a id="sym-1458294"></a>

## FMassArchetypeChunk::Recycle

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 325 · function

```
void FMassArchetypeChunk::Recycle(TConstArrayView<FInstancedStruct> InChunkFragmentsTemplate,const FMassArchetypeSharedFragmentValues & InSharedFragmentValues)
```

AST · строки 325–337

```
327 Вызывает checkf(NumInstances == 0, TEXT("Recycling a chunk that is not empty."))
328 Операция — SerialModificationNumber++
329 Записывает в ChunkFragmentData значение InChunkFragmentsTemplate
330 Записывает в SharedFragmentValues значение InSharedFragmentValues
333 Если (RawMemory == nullptr)
335   Записывает в RawMemory значение static_cast<uint8*>(FMemory::Malloc(AllocSize))
```

<a id="sym-1458295"></a>

## FMassArchetypeChunk::IsValidSubChunk

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 339 · function

```
bool FMassArchetypeChunk::IsValidSubChunk(const int32 StartIndex,const int32 Length) const
```

AST · строки 339–342

```
341 Возвращает StartIndex >= 0 && StartIndex < NumInstances && (StartIndex + Length) <= NumInstances
```

<a id="sym-1458296"></a>

## FMassArchetypeChunk::DebugGetChunkFragmentCount

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 345 · function

```
int32 FMassArchetypeChunk::DebugGetChunkFragmentCount() const
```

Возвращает результат ChunkFragmentData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 345–348

```
347 Возвращает ChunkFragmentData.Num()
```

<a id="sym-1458297"></a>

## FMassArchetypeChunk::GetMutableSharedFragmentValues

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 351 · function

```
FMassArchetypeSharedFragmentValues & FMassArchetypeChunk::GetMutableSharedFragmentValues()
```

Границы Ctags · строки 351–354

```
353 Возвращает SharedFragmentValues
```

<a id="sym-1458298"></a>

## FMassArchetypeChunk::GetSharedFragmentValues

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 355 · function

```
const FMassArchetypeSharedFragmentValues & FMassArchetypeChunk::GetSharedFragmentValues() const
```

Границы Ctags · строки 355–358

```
357 Возвращает SharedFragmentValues
```

<a id="sym-1458299"></a>

## FMassArchetypeFragmentConfig::GetFragmentData

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 367 · function

```
void * FMassArchetypeFragmentConfig::GetFragmentData(uint8 * ChunkBase,int32 IndexWithinChunk) const
```

AST · строки 367–370

```
369 Возвращает ChunkBase + ArrayOffsetWithinChunk + (IndexWithinChunk * FragmentType->GetStructureSize())
```

<a id="sym-1458300"></a>

## FMassArchetypeData::UE_MT_DECLARE_TS_RW_ACCESS_DETECTOR

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 432 · prototype

```
FMassArchetypeData::UE_MT_DECLARE_TS_RW_ACCESS_DETECTOR(ChunkIterationDetector)
```

[Одноимённые определения макроса](macros.md#macro-1951)

<a id="sym-1458301"></a>

## FMassArchetypeData::FMassArchetypeData

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 453 · prototype

```
FMassArchetypeData::FMassArchetypeData(const FMassArchetypeCreationParams & CreationParams=FMassArchetypeCreationParams ())
```

[Разбор связанной реализации](symbols-1459.md#sym-1458439)

<a id="sym-1458302"></a>

## FMassArchetypeData::GetFragmentConfigs

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 455 · function

```
TConstArrayView<FMassArchetypeFragmentConfig> FMassArchetypeData::GetFragmentConfigs() const
```

AST · строки 455–458

```
457 Возвращает FragmentConfigs
```

<a id="sym-1458303"></a>

## FMassArchetypeData::GetCompositionBitSet

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 459 · prototype

```
const FMassElementBitSet & FMassArchetypeData::GetCompositionBitSet() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458423)

<a id="sym-1458304"></a>

## FMassArchetypeData::GetCompositionDescriptor

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 460 · prototype

```
FMassArchetypeCompositionDescriptor FMassArchetypeData::GetCompositionDescriptor() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458424)

<a id="sym-1458305"></a>

## FMassArchetypeData::GetSharedFragmentValues

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 462 · function

```
const FMassArchetypeSharedFragmentValues & FMassArchetypeData::GetSharedFragmentValues(int32 EntityIndex) const
```

Границы Ctags · строки 462–468

```
464 Объявляет — const int32 AbsoluteIndex = EntityMap.FindChecked(EntityIndex);
465 Объявляет — const int32 ChunkIndex = AbsoluteIndex / NumEntitiesPerChunk;
467 Возвращает Chunks[ChunkIndex].GetSharedFragmentValues()
```

<a id="sym-1458306"></a>

## FMassArchetypeData::GetSharedFragmentValues

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 469 · function

```
const FMassArchetypeSharedFragmentValues & FMassArchetypeData::GetSharedFragmentValues(FMassEntityHandle Entity) const
```

Возвращает результат GetSharedFragmentValues с аргументами Entity.Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 469–472

```
471 Возвращает GetSharedFragmentValues(Entity.Index)
```

<a id="sym-1458307"></a>

## FMassArchetypeData::GetGroups

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 474 · prototype

```
const UE::Mass::FArchetypeGroups & FMassArchetypeData::GetGroups() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458417)

<a id="sym-1458308"></a>

## FMassArchetypeData::IsInGroup

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 475 · prototype

```
bool FMassArchetypeData::IsInGroup(const UE::Mass::FArchetypeGroupHandle GroupHandle) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458418)

<a id="sym-1458309"></a>

## FMassArchetypeData::IsInGroupOfType

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 476 · prototype

```
bool FMassArchetypeData::IsInGroupOfType(const UE::Mass::FArchetypeGroupType GroupType) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458419)

<a id="sym-1458310"></a>

## FMassArchetypeData::ForEachFragmentType

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 479 · prototype

```
void FMassArchetypeData::ForEachFragmentType(TFunction<void (const UScriptStruct *)> Function) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458440)

Комментарий исходника

```
Method to iterate on all the fragment types
```

<a id="sym-1458311"></a>

## FMassArchetypeData::HasFragmentType

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 484 · function

```
bool FMassArchetypeData::HasFragmentType(const UScriptStruct * FragmentType) const
```

AST · строки 484–488

```
486 Возвращает UE::Mass::IsA<FMassFragment>(FragmentType) && CompositionBitSet.Contains(FragmentType)
```

<a id="sym-1458312"></a>

## FMassArchetypeData::HasTagType

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 493 · function

```
bool FMassArchetypeData::HasTagType(const UScriptStruct * TagType) const
```

AST · строки 493–497

```
495 Возвращает UE::Mass::IsA<FMassTag>(TagType) && CompositionBitSet.Contains(TagType)
```

<a id="sym-1458313"></a>

## FMassArchetypeData::HasElement

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 502 · function

```
bool FMassArchetypeData::HasElement(TNotNull<const UScriptStruct * > ElementType) const
```

Возвращает результат CompositionBitSet.Contains с аргументами ElementType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 502–505

```
504 Возвращает CompositionBitSet.Contains(ElementType)
```

<a id="sym-1458314"></a>

## FMassArchetypeData::DoesContainEntitiesWithSparseElement

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 507 · function

```
bool FMassArchetypeData::DoesContainEntitiesWithSparseElement(const UScriptStruct * ElementType) const
```

AST · строки 507–510

```
509 Возвращает UE::Mass::IsSparse(ElementType) && GetSparseElementsBitSet().Contains(ElementType)
```

<a id="sym-1458315"></a>

## FMassArchetypeData::IsEquivalent

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 512 · prototype

```
bool FMassArchetypeData::IsEquivalent(const FMassElementBitSet & OtherCompositionBitSet,const UE::Mass::FArchetypeGroups & OtherGroups) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458503)

<a id="sym-1458316"></a>

## FMassArchetypeData::Initialize

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 514 · prototype

```
void FMassArchetypeData::Initialize(const FMassEntityManager & EntityManager,const FMassElementBitSet & InCompositionBitSet,const uint32 ArchetypeDataVersion,UE::Mass::FSparseElementsStorage & InSparseElementsStorage)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458441)

<a id="sym-1458317"></a>

## FMassArchetypeData::InitializeWithSimilar

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 521 · prototype

```
void FMassArchetypeData::InitializeWithSimilar(const FMassEntityManager & EntityManager,const FMassArchetypeData & BaseArchetype,FMassElementBitSet && InCompositionBitSet,const UE::Mass::FArchetypeGroups & InGroups,const uint32 ArchetypeDataVersion,UE::Mass::FSparseElementsStorage & InSparseElementsStorage)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458442)

Комментарий исходника

```
A special way of initializing an archetype resulting in a copy of BaseArchetype's setup with OverrideTags
replacing original tags of BaseArchetype
```

<a id="sym-1458318"></a>

## FMassArchetypeData::AddEntity

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 525 · prototype

```
void FMassArchetypeData::AddEntity(FMassEntityHandle Entity,const FMassArchetypeSharedFragmentValues & InSharedFragmentValues)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458444)

<a id="sym-1458319"></a>

## FMassArchetypeData::RemoveEntity

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 526 · prototype

```
void FMassArchetypeData::RemoveEntity(FMassEntityHandle Entity)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458453)

<a id="sym-1458320"></a>

## FMassArchetypeData::AddSparseElementToEntity

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 532 · prototype

```
FStructView FMassArchetypeData::AddSparseElementToEntity(FMassEntityHandle EntityHandle,TNotNull<const UScriptStruct * > ElementType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458446)

Комментарий исходника

```
@return if ElementType is a tag the function will return an empty struct view. Otherwise, the function will
return a valid view to the element owned by the entity, provided it does own one, or an empty view otherwise.
```

<a id="sym-1458321"></a>

## FMassArchetypeData::RemoveSparseElementFromEntity

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 534 · prototype

```
void FMassArchetypeData::RemoveSparseElementFromEntity(FMassEntityHandle EntityHandle,TNotNull<const UScriptStruct * > ElementType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458447)

Комментарий исходника

```
Works with all sparse element types (fragments and tags).
```

<a id="sym-1458322"></a>

## FMassArchetypeData::RemoveSparseElementFromEntity

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 536 · prototype

```
void FMassArchetypeData::RemoveSparseElementFromEntity(FMassEntityHandle EntityHandle,const FMassElementBitSet & SparseElementsBitSet)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458448)

Комментарий исходника

```
Removes all sparse elements indicated by SparseElementsBitSet from the given entity. Works with all sparse element types (fragments and tags).
```

<a id="sym-1458323"></a>

## FMassArchetypeData::GetMutableSparseElementDataForEntity

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 540 · prototype

```
FStructView FMassArchetypeData::GetMutableSparseElementDataForEntity(TNotNull<const UScriptStruct * > ElementType,const FMassEntityHandle EntityHandle) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458449)

Комментарий исходника

```
Expects non-tag sparse element type. Will assert if the assumption is broken.
@todo this method is const but returns mutable data (const doesn't propagate through the SparseElementsStorage
raw pointer indirection). Consider making non-const to match GetMutableFragmentDataForEntity's convention.
```

<a id="sym-1458324"></a>

## FMassArchetypeData::GetSparseElementDataForEntity

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 542 · prototype

```
FConstStructView FMassArchetypeData::GetSparseElementDataForEntity(TNotNull<const UScriptStruct * > ElementType,const FMassEntityHandle EntityHandle) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458450)

Комментарий исходника

```
Expects non-tag sparse element type. Will assert if the assumption is broken.
```

<a id="sym-1458325"></a>

## FMassArchetypeData::GetSparseElementsBitSetForEntity

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 544 · prototype

```
FMassElementBitSet FMassArchetypeData::GetSparseElementsBitSetForEntity(const FMassEntityHandle EntityHandle) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458451)

Комментарий исходника

```
@return a bitset indicating all sparse elements (both tags and fragments) owned by the given entity
```

<a id="sym-1458326"></a>

## FMassArchetypeData::GetMutableFragmentDataForEntityChecked

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 546 · prototype

```
void * FMassArchetypeData::GetMutableFragmentDataForEntityChecked(TNotNull<const UScriptStruct * > FragmentType,const FMassEntityHandle EntityHandle)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458459)

<a id="sym-1458327"></a>

## FMassArchetypeData::GetMutableFragmentDataForEntity

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 547 · prototype

```
void * FMassArchetypeData::GetMutableFragmentDataForEntity(TNotNull<const UScriptStruct * > FragmentType,const FMassEntityHandle EntityHandle)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458461)

<a id="sym-1458328"></a>

## FMassArchetypeData::GetFragmentDataForEntityChecked

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 548 · prototype

```
const void * FMassArchetypeData::GetFragmentDataForEntityChecked(TNotNull<const UScriptStruct * > FragmentType,const FMassEntityHandle EntityHandle) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458460)

<a id="sym-1458329"></a>

## FMassArchetypeData::GetFragmentDataForEntity

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 549 · prototype

```
const void * FMassArchetypeData::GetFragmentDataForEntity(TNotNull<const UScriptStruct * > FragmentType,const FMassEntityHandle EntityHandle) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458462)

<a id="sym-1458330"></a>

## FMassArchetypeData::HasSparseElementForEntity

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 551 · prototype

```
bool FMassArchetypeData::HasSparseElementForEntity(TNotNull<const UScriptStruct * > ElementType,const FMassEntityHandle EntityHandle) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458457)

<a id="sym-1458331"></a>

## FMassArchetypeData::HasSparseElementForEntity

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 552 · prototype

```
bool FMassArchetypeData::HasSparseElementForEntity(TNotNull<const UScriptStruct * > ElementType,const FMassEntityInChunkDataHandle & EntityInChunkHandle) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458458)

<a id="sym-1458332"></a>

## FMassArchetypeData::DoesEntityMatchSparseComposition

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 553 · prototype

```
bool FMassArchetypeData::DoesEntityMatchSparseComposition(const FMassEntityInChunkDataHandle & EntityInChunkHandle,const FMassElementBitSet & RequiredAllSparseElements,const FMassElementBitSet & RequiredAnySparseElements,const FMassElementBitSet & RequiredNoneSparseElements) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458463)

<a id="sym-1458333"></a>

## FMassArchetypeData::ContainsAnySparseData

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 557 · prototype

```
bool FMassArchetypeData::ContainsAnySparseData() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458427)

<a id="sym-1458334"></a>

## FMassArchetypeData::ContainsSparseElement

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 558 · prototype

```
bool FMassArchetypeData::ContainsSparseElement(TNotNull<const UScriptStruct * > ElementType) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458428)

<a id="sym-1458335"></a>

## FMassArchetypeData::GetSparseElementsBitSet

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 559 · prototype

```
const FMassElementBitSet & FMassArchetypeData::GetSparseElementsBitSet() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458429)

<a id="sym-1458336"></a>

## FMassArchetypeData::GetInternalIndexForEntity

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 561 · function

```
const int32 * FMassArchetypeData::GetInternalIndexForEntity(const int32 EntityIndex) const
```

Возвращает результат EntityMap.Find с аргументами EntityIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 561–564

```
563 Возвращает EntityMap.Find(EntityIndex)
```

<a id="sym-1458337"></a>

## FMassArchetypeData::GetInternalIndexForEntityChecked

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 565 · function

```
int32 FMassArchetypeData::GetInternalIndexForEntityChecked(const int32 EntityIndex) const
```

Возвращает результат EntityMap.FindChecked с аргументами EntityIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 565–568

```
567 Возвращает EntityMap.FindChecked(EntityIndex)
```

<a id="sym-1458338"></a>

## FMassArchetypeData::GetNumEntitiesPerChunk

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 569 · function

```
int32 FMassArchetypeData::GetNumEntitiesPerChunk() const
```

AST · строки 569–572

```
571 Возвращает NumEntitiesPerChunk
```

<a id="sym-1458339"></a>

## FMassArchetypeData::GetBytesPerEntity

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 573 · function

```
SIZE_T FMassArchetypeData::GetBytesPerEntity() const
```

AST · строки 573–576

```
575 Возвращает TotalBytesPerEntity
```

<a id="sym-1458340"></a>

## FMassArchetypeData::GetNumEntities

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 578 · function

```
int32 FMassArchetypeData::GetNumEntities() const
```

Возвращает результат EntityMap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 578–581

```
580 Возвращает EntityMap.Num()
```

<a id="sym-1458341"></a>

## FMassArchetypeData::GetChunkAllocSize

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 583 · function

```
SIZE_T FMassArchetypeData::GetChunkAllocSize() const
```

AST · строки 583–586

```
585 Возвращает ChunkMemorySize
```

<a id="sym-1458342"></a>

## FMassArchetypeData::GetChunkCount

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 588 · function

```
int32 FMassArchetypeData::GetChunkCount() const
```

Возвращает результат Chunks.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 588–591

```
590 Возвращает Chunks.Num()
```

<a id="sym-1458343"></a>

## FMassArchetypeData::GetNonEmptyChunkCount

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 592 · prototype

```
int32 FMassArchetypeData::GetNonEmptyChunkCount() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458479)

<a id="sym-1458344"></a>

## FMassArchetypeData::CalculateRangeLength

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 594 · function

```
int32 FMassArchetypeData::CalculateRangeLength(FMassArchetypeEntityCollection::FArchetypeEntityRange EntityRange,const FMassArchetypeChunk & Chunk)
```

AST · строки 594–599

```
596 Возвращает EntityRange.Length > 0 ? EntityRange.Length : (Chunk.GetNumInstances() - EntityRange.SubchunkStart)
```

<a id="sym-1458345"></a>

## FMassArchetypeData::CalculateRangeLength

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 601 · function

```
int32 FMassArchetypeData::CalculateRangeLength(FMassArchetypeEntityCollection::FArchetypeEntityRange EntityRange) const
```

AST · строки 601–606

```
603 Вызывает check(Chunks.IsValidIndex(EntityRange.ChunkIndex))
604 Объявляет — const FMassArchetypeChunk& Chunk = Chunks[EntityRange.ChunkIndex];
605 Возвращает CalculateRangeLength(EntityRange, Chunk)
```

<a id="sym-1458346"></a>

## FMassArchetypeData::GetCreatedArchetypeDataVersion

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 608 · prototype

```
uint32 FMassArchetypeData::GetCreatedArchetypeDataVersion() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458420)

<a id="sym-1458347"></a>

## FMassArchetypeData::GetEntityOrderVersion

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 609 · prototype

```
uint32 FMassArchetypeData::GetEntityOrderVersion() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458421)

<a id="sym-1458348"></a>

## FMassArchetypeData::GetArchetypeVersion

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 610 · prototype

```
uint32 FMassArchetypeData::GetArchetypeVersion() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458422)

<a id="sym-1458349"></a>

## FMassArchetypeData::ExecuteFunction

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 612 · prototype

```
void FMassArchetypeData::ExecuteFunction(FMassExecutionContext & RunContext,const FMassExecuteFunction & Function,const FMassQueryRequirementIndicesMapping & RequirementMapping,FMassArchetypeEntityCollection::FConstEntityRangeArrayView EntityRangeContainer,const FMassChunkConditionFunction & ChunkCondition)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458466)

<a id="sym-1458350"></a>

## FMassArchetypeData::ExecuteFunction

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 614 · prototype

```
void FMassArchetypeData::ExecuteFunction(FMassExecutionContext & RunContext,const FMassExecuteFunction & Function,const FMassQueryRequirementIndicesMapping & RequirementMapping,const FMassChunkConditionFunction & ChunkCondition,UE::Mass::FExecutionLimiter * ExecutionLimiter=nullptr)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458467)

<a id="sym-1458351"></a>

## FMassArchetypeData::ExecutionFunctionForChunk

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 617 · prototype

```
void FMassArchetypeData::ExecutionFunctionForChunk(FMassExecutionContext & RunContext,const FMassExecuteFunction & Function,const FMassQueryRequirementIndicesMapping & RequirementMapping,const FMassArchetypeEntityCollection::FArchetypeEntityRange & EntityRange,const FMassChunkConditionFunction & ChunkCondition=FMassChunkConditionFunction ())
```

[Разбор связанной реализации](symbols-1459.md#sym-1458468)

<a id="sym-1458352"></a>

## FMassArchetypeData::CompactEntities

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 624 · prototype

```
int32 FMassArchetypeData::CompactEntities(const double TimeAllowed)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458469)

Комментарий исходника

```
Compacts entities to fill up chunks as much as possible
@return number of entities moved around
```

<a id="sym-1458353"></a>

## FMassArchetypeData::MoveEntityToAnotherArchetype

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 633 · prototype

```
void FMassArchetypeData::MoveEntityToAnotherArchetype(FMassEntityHandle Entity,FMassArchetypeData & NewArchetype,const FMassArchetypeSharedFragmentValues * SharedFragmentValuesOverride=nullptr)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458465)

Комментарий исходника

```
Moves the entity from this archetype to another, will only copy all matching fragment types.
Uses an internally-cached fragment index mapping for the source->target archetype pair.
@param Entity is the entity to move
@param NewArchetype the archetype to move to
@param SharedFragmentValuesOverride if provided will override all given Entity's shared fragment values
```

<a id="sym-1458354"></a>

## FMassArchetypeData::SetFragmentsData

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 641 · prototype

```
void FMassArchetypeData::SetFragmentsData(const FMassEntityHandle Entity,TConstArrayView<TStruct> FragmentSources)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458425)

Комментарий исходника

```
Set all fragment sources data on specified entity, will check if there are fragment sources type that does not exist in the archetype
@param Entity is the entity to set the data of all fragments
@param FragmentSources are the fragments to copy the data from
```

<a id="sym-1458355"></a>

## FMassArchetypeData::SetFragmentData

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 648 · prototype

```
void FMassArchetypeData::SetFragmentData(FMassArchetypeEntityCollection::FConstEntityRangeArrayView EntityRangeContainer,const TStruct & FragmentSource)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458426)

Комментарий исходника

```
For all entities indicated by EntityCollection the function sets the value of fragment of type
 FragmentSource.GetScriptStruct to the value represented by FragmentSource.GetMemory
```

<a id="sym-1458356"></a>

## FMassArchetypeData::GetRequirementsFragmentMapping

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 651 · prototype

```
void FMassArchetypeData::GetRequirementsFragmentMapping(TConstArrayView<FMassFragmentRequirementDescription> Requirements,FMassFragmentIndicesMapping & OutFragmentIndices) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458471)

Комментарий исходника

```
Returns conversion from given Requirements to archetype's fragment indices
```

<a id="sym-1458357"></a>

## FMassArchetypeData::GetRequirementsChunkFragmentMapping

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 654 · prototype

```
void FMassArchetypeData::GetRequirementsChunkFragmentMapping(TConstArrayView<FMassFragmentRequirementDescription> ChunkRequirements,FMassFragmentIndicesMapping & OutFragmentIndices) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458472)

Комментарий исходника

```
Returns conversion from given ChunkRequirements to archetype's chunk fragment indices
```

<a id="sym-1458358"></a>

## FMassArchetypeData::GetRequirementsConstSharedFragmentMapping

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 657 · prototype

```
void FMassArchetypeData::GetRequirementsConstSharedFragmentMapping(TConstArrayView<FMassFragmentRequirementDescription> Requirements,FMassFragmentIndicesMapping & OutFragmentIndices) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458473)

Комментарий исходника

```
Returns conversion from given const shared requirements to archetype's const shared fragment indices
```

<a id="sym-1458359"></a>

## FMassArchetypeData::GetRequirementsSharedFragmentMapping

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 660 · prototype

```
void FMassArchetypeData::GetRequirementsSharedFragmentMapping(TConstArrayView<FMassFragmentRequirementDescription> Requirements,FMassFragmentIndicesMapping & OutFragmentIndices) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458474)

Комментарий исходника

```
Returns conversion from given shared requirements to archetype's shared fragment indices
```

<a id="sym-1458360"></a>

## FMassArchetypeData::GetAllocatedSize

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 662 · prototype

```
SIZE_T FMassArchetypeData::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458480)

<a id="sym-1458361"></a>

## FMassArchetypeData::GetSparseElementsBookkeepingAllocatedSize

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 665 · prototype

```
SIZE_T FMassArchetypeData::GetSparseElementsBookkeepingAllocatedSize() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458481)

Комментарий исходника

```
Sum of FChunkSparseElements::GetAllocatedSize across all chunks; subset of GetAllocatedSize.
```

<a id="sym-1458362"></a>

## FMassArchetypeData::ExportEntityHandles

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 667 · prototype

```
void FMassArchetypeData::ExportEntityHandles(const TConstArrayView<FMassArchetypeEntityCollection::FArchetypeEntityRange> Ranges,TArray<FMassEntityHandle> & InOutHandles) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458482)

<a id="sym-1458363"></a>

## FMassArchetypeData::ExportEntityHandles

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 669 · prototype

```
void FMassArchetypeData::ExportEntityHandles(TArray<FMassEntityHandle> & InOutHandles) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458483)

<a id="sym-1458364"></a>

## FMassArchetypeData::ListEntitiesForEachChunk

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 671 · prototype

```
void FMassArchetypeData::ListEntitiesForEachChunk(TFunctionRef<void (TConstArrayView<FMassEntityHandle>)> Function) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458484)

<a id="sym-1458365"></a>

## FMassArchetypeData::DebugGetDescription

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 674 · prototype

```
FString FMassArchetypeData::DebugGetDescription() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458485)

Комментарий исходника

```
Converts the list of fragments into a user-readable debug string
```

<a id="sym-1458366"></a>

## FMassArchetypeData::CopyDebugNamesFrom

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 677 · function

```
void FMassArchetypeData::CopyDebugNamesFrom(const FMassArchetypeData & Other)
```

AST · строки 677–682

```
679 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
680   Записывает в DebugNames значение Other.DebugNames
```

<a id="sym-1458367"></a>

## FMassArchetypeData::DebugGetEntityMemoryNumbers

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 686 · prototype

```
void FMassArchetypeData::DebugGetEntityMemoryNumbers(SIZE_T & OutActiveChunksMemorySize,SIZE_T & OutActiveEntitiesMemorySize) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458486)

Комментарий исходника

```
Fetches how much memory is allocated for active chunks, and how much of that memory is actually occupied
```

<a id="sym-1458368"></a>

## FMassArchetypeData::AddUniqueDebugName

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 689 · function

```
void FMassArchetypeData::AddUniqueDebugName(const FName & Name)
```

Передаёт управление DebugNames.AddUnique с аргументами Name. Сам вызов записан как отдельная инструкция.

AST · строки 689–692

```
691 Вызывает DebugNames.AddUnique(Name)
```

<a id="sym-1458369"></a>

## FMassArchetypeData::IsUnnamedArchetype

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 695 · function

```
bool FMassArchetypeData::IsUnnamedArchetype() const
```

AST · строки 695–698

```
697 Возвращает DebugNames.Num() >= 1 && DebugNames[0].IsNone()
```

<a id="sym-1458370"></a>

## FMassArchetypeData::GetDebugNames

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 701 · function

```
TConstArrayView<FName> FMassArchetypeData::GetDebugNames() const
```

AST · строки 701–706

```
704 Объявляет — const TConstArrayView<FName> AllNames = DebugNames;
705 Возвращает IsUnnamedArchetype() ? AllNames.RightChop(1) : AllNames
```

<a id="sym-1458371"></a>

## FMassArchetypeData::GetCombinedDebugNamesAsString

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 709 · prototype

```
FString FMassArchetypeData::GetCombinedDebugNamesAsString() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458487)

Комментарий исходника

```
@return string of all debug names combined
```

<a id="sym-1458372"></a>

## FMassArchetypeData::DebugPrintArchetype

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 714 · prototype

```
void FMassArchetypeData::DebugPrintArchetype(FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458488)

Комментарий исходника

```
Prints out debug information about the archetype
```

<a id="sym-1458373"></a>

## FMassArchetypeData::DebugPrintEntity

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 722 · prototype

```
void FMassArchetypeData::DebugPrintEntity(FMassEntityHandle Entity,FOutputDevice & Ar,const TCHAR * InPrefix=TEXT ("")) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458489)

Комментарий исходника

```
Prints out fragment's values for the specified entity. 
@param Entity The entity for which we want to print fragment values
@param Ar The output device
@param InPrefix Optional prefix to remove from fragment names
```

<a id="sym-1458374"></a>

## FMassArchetypeData::DebugGetChunk

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 724 · prototype

```
const FMassArchetypeChunk & FMassArchetypeData::DebugGetChunk(const int32 Index) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458490)

<a id="sym-1458375"></a>

## FMassArchetypeData::SetDebugColor

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 727 · prototype

```
void FMassArchetypeData::SetDebugColor(const FColor InDebugColor)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458491)

<a id="sym-1458376"></a>

## FMassArchetypeData::REMOVEME_GetArrayViewForFragmentInChunk

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 729 · prototype

```
void FMassArchetypeData::REMOVEME_GetArrayViewForFragmentInChunk(int32 ChunkIndex,const UScriptStruct * FragmentType,void * & OutChunkBase,int32 & OutNumEntities)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458492)

<a id="sym-1458377"></a>

## FMassArchetypeData::GetFragmentIndex

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 733 · function

```
const int32 * FMassArchetypeData::GetFragmentIndex(const UScriptStruct * FragmentType) const
```

Возвращает результат FragmentIndexMap.Find с аргументами FragmentType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 733–736

```
735 Возвращает FragmentIndexMap.Find(FragmentType)
```

<a id="sym-1458378"></a>

## FMassArchetypeData::GetFragmentIndexChecked

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 737 · function

```
int32 FMassArchetypeData::GetFragmentIndexChecked(const UScriptStruct * FragmentType) const
```

Возвращает результат FragmentIndexMap.FindChecked с аргументами FragmentType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 737–740

```
739 Возвращает FragmentIndexMap.FindChecked(FragmentType)
```

<a id="sym-1458379"></a>

## FMassArchetypeData::GetFragmentData

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 742 · function

```
void * FMassArchetypeData::GetFragmentData(const int32 FragmentIndex,const FMassRawEntityInChunkData RawEntityInChunkHandle) const
```

AST · строки 742–745

```
744 Возвращает FragmentConfigs[FragmentIndex].GetFragmentData(RawEntityInChunkHandle.ChunkRawMemory, RawEntityInChunkHandle.IndexWithinChunk)
```

<a id="sym-1458380"></a>

## FMassArchetypeData::IsValidHandle

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 747 · function

```
bool FMassArchetypeData::IsValidHandle(const FMassEntityInChunkDataHandle Handle) const
```

AST · строки 747–750

```
749 Возвращает Handle.IsSet() && Chunks.IsValidIndex(Handle.ChunkIndex) && Chunks[Handle.ChunkIndex].GetSerialModificationNumber() == Handle.ChunkSerialNumber
```

<a id="sym-1458381"></a>

## FMassArchetypeData::GetFragmentData

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 752 · function

```
void * FMassArchetypeData::GetFragmentData(const int32 FragmentIndex,const FMassEntityInChunkDataHandle EntityInChunkHandle) const
```

AST · строки 752–756

```
754 Вызывает checkf(IsValidHandle(EntityInChunkHandle), TEXT("Input FMassRawEntityInChunkData is out of date."))
755 Возвращает FragmentConfigs[FragmentIndex].GetFragmentData(EntityInChunkHandle.ChunkRawMemory, EntityInChunkHandle.IndexWithinChunk)
```

<a id="sym-1458382"></a>

## FMassArchetypeData::MakeRawEntityHandle

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 758 · function

```
FMassRawEntityInChunkData FMassArchetypeData::MakeRawEntityHandle(int32 EntityIndex) const
```

AST · строки 758–764

```
760 Объявляет — const int32 AbsoluteIndex = EntityMap.FindChecked(EntityIndex);
761 Объявляет — const int32 ChunkIndex = AbsoluteIndex / NumEntitiesPerChunk;
763 Возвращает FMassRawEntityInChunkData(Chunks[ChunkIndex].GetRawMemory(), AbsoluteIndex - (NumEntitiesPerChunk * ChunkIndex))
```

<a id="sym-1458383"></a>

## FMassArchetypeData::MakeRawEntityHandle

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 766 · function

```
FMassRawEntityInChunkData FMassArchetypeData::MakeRawEntityHandle(const FMassEntityHandle Entity) const
```

Возвращает результат MakeRawEntityHandle с аргументами Entity.Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 766–769

```
768 Возвращает MakeRawEntityHandle(Entity.Index)
```

<a id="sym-1458384"></a>

## FMassArchetypeData::MakeEntityHandle

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 771 · function

```
FMassEntityInChunkDataHandle FMassArchetypeData::MakeEntityHandle(int32 EntityIndex) const
```

AST · строки 771–780

```
773 Объявляет — const int32 AbsoluteIndex = EntityMap.FindChecked(EntityIndex);
774 Объявляет — const int32 ChunkIndex = AbsoluteIndex / NumEntitiesPerChunk;
775 Вызывает checkf(Chunks.IsValidIndex(ChunkIndex), TEXT("Provided Entity Index %d is not hosted by this archetype"), EntityIndex)
776 Объявляет — const FMassArchetypeChunk& Chunk = Chunks[ChunkIndex];
778 Возвращает FMassEntityInChunkDataHandle(Chunk.GetRawMemory(), AbsoluteIndex - (NumEntitiesPerChunk * ChunkIndex) , ChunkIndex, Chunk.GetSerialModificationNumber())
```

<a id="sym-1458385"></a>

## FMassArchetypeData::MakeEntityHandle

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 782 · function

```
FMassEntityInChunkDataHandle FMassArchetypeData::MakeEntityHandle(const FMassEntityHandle Entity) const
```

Возвращает результат MakeEntityHandle с аргументами Entity.Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 782–785

```
784 Возвращает MakeEntityHandle(Entity.Index)
```

<a id="sym-1458386"></a>

## FMassArchetypeData::IsInitialized

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 787 · function

```
bool FMassArchetypeData::IsInitialized() const
```

AST · строки 787–790

```
789 Возвращает TotalBytesPerEntity > 0 && FragmentConfigs.IsEmpty() == false
```

<a id="sym-1458387"></a>

## FMassArchetypeData::BatchDestroyEntityChunks

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 794 · prototype

```
void FMassArchetypeData::BatchDestroyEntityChunks(FMassArchetypeEntityCollection::FConstEntityRangeArrayView EntityRangeContainer,TArray<FMassEntityHandle> & OutEntitiesRemoved)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458455)

Комментарий исходника

```

batched api
```

<a id="sym-1458388"></a>

## FMassArchetypeData::BatchAddEntities

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 795 · prototype

```
void FMassArchetypeData::BatchAddEntities(TConstArrayView<FMassEntityHandle> Entities,const FMassArchetypeSharedFragmentValues & SharedFragmentValues,TArray<FMassArchetypeEntityCollection::FArchetypeEntityRange> & OutNewRanges)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458493)

<a id="sym-1458389"></a>

## FMassArchetypeData::BatchMoveEntitiesToAnotherArchetype

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 800 · prototype

```
void FMassArchetypeData::BatchMoveEntitiesToAnotherArchetype(const FMassArchetypeEntityCollection & EntityCollection,FMassArchetypeData & NewArchetype,TArray<FMassEntityHandle> & OutEntitiesBeingMoved,TArray<FMassArchetypeEntityCollection::FArchetypeEntityRange> * OutNewChunks=nullptr,const FMassArchetypeSharedFragmentValues * SharedFragmentValuesToAdd=nullptr,const FMassSharedFragmentBitSet * SharedFragmentToRemoveBitSet=nullptr,const FMassConstSharedFragmentBitSet * ConstSharedFragmentToRemoveBitSet=nullptr)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458494)

Комментарий исходника

```
@param SharedFragmentValuesOverride if provided will override shared fragment values for the entities being moved
```

<a id="sym-1458390"></a>

## FMassArchetypeData::BatchSetFragmentValues

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 805 · prototype

```
void FMassArchetypeData::BatchSetFragmentValues(TConstArrayView<FMassArchetypeEntityCollection::FArchetypeEntityRange> EntityCollection,const FMassGenericPayloadViewSlice & Payload)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458500)

<a id="sym-1458391"></a>

## FMassArchetypeData::BatchAddSparseElementToEntities

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 808 · prototype

```
void FMassArchetypeData::BatchAddSparseElementToEntities(const FMassArchetypeEntityCollection & EntityCollection,TNotNull<const UScriptStruct * > ElementType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458501)

Комментарий исходника

```
Works with all sparse element types (fragments and tags).
```

<a id="sym-1458392"></a>

## FMassArchetypeData::BatchRemoveSparseElementFromEntities

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 810 · prototype

```
void FMassArchetypeData::BatchRemoveSparseElementFromEntities(const FMassArchetypeEntityCollection & EntityCollection,TNotNull<const UScriptStruct * > ElementType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458502)

Комментарий исходника

```
Works with all sparse element types (fragments and tags).
```

<a id="sym-1458393"></a>

## FMassArchetypeData::SetSharedFragmentsData

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 816 · prototype

```
FMassArchetypeData::SetSharedFragmentsData(Entity,MakeArrayView (SharedFragmentValueOverrides))
```

Вхождение вызова · строки 816–816

```
816 В теле другой функции вызывается SetSharedFragmentsData(Entity, MakeArrayView(SharedFragmentValueOverrides)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1458394"></a>

## FMassArchetypeData::Sort

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 837 · prototype

```
NewSharedFragmentValues. FMassArchetypeData::Sort()
```

Реализация для этой записи пока не установлена.

<a id="sym-1458395"></a>

## FMassArchetypeData::SetSharedFragmentsData

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 839 · prototype

```
FMassArchetypeData::SetSharedFragmentsData(Entity,EntityInChunkHandle,MoveTemp (NewSharedFragmentValues))
```

Вхождение вызова · строки 839–839

```
839 В теле другой функции вызывается SetSharedFragmentsData(Entity, EntityInChunkHandle, MoveTemp(NewSharedFragmentValues)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1458396"></a>

## FMassArchetypeData::SetSharedFragmentsData

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 843 · prototype

```
void FMassArchetypeData::SetSharedFragmentsData(FMassEntityHandle Entity,FMassEntityInChunkDataHandle EntityInChunkHandle,FMassArchetypeSharedFragmentValues && SharedFragmentValues)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458464)

<a id="sym-1458397"></a>

## FMassArchetypeData::PrepareNextEntitiesSpanInternal

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 845 · prototype

```
FMassArchetypeEntityCollection::FArchetypeEntityRange FMassArchetypeData::PrepareNextEntitiesSpanInternal(TConstArrayView<FMassEntityHandle> Entities,const FMassArchetypeSharedFragmentValues & InSharedFragmentValues,const int32 StartingChunk=0)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458496)

<a id="sym-1458398"></a>

## FMassArchetypeData::BatchRemoveEntitiesInternal

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 846 · prototype

```
void FMassArchetypeData::BatchRemoveEntitiesInternal(const int32 ChunkIndex,const int32 StartIndexWithinChunk,const int32 NumberToRemove)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458497)

<a id="sym-1458399"></a>

## FMassArchetypeData::MoveFragmentsToAnotherArchetypeInternal

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 854 · prototype

```
void FMassArchetypeData::MoveFragmentsToAnotherArchetypeInternal(FMassArchetypeData & TargetArchetype,FMassArchetypeChunk & TargetChunk,int32 NewIndexWithinChunk,FMassArchetypeChunk & SourceChunk,int32 OriginalIndexWithinChunk,int32 ElementsNum)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458498)

<a id="sym-1458400"></a>

## FMassArchetypeData::MoveFragmentsToNewLocationInternal

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 856 · prototype

```
void FMassArchetypeData::MoveFragmentsToNewLocationInternal(FTransientChunkLocation Target,const FTransientChunkLocation Source,const int32 NumberToMove)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 758](symbols-1459.md#sym-1458464) · [строка 986](symbols-1459.md#sym-1458469) · [строка 1729](symbols-1459.md#sym-1458497)

<a id="sym-1458401"></a>

## FMassArchetypeData::ConfigureFragments

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 857 · prototype

```
void FMassArchetypeData::ConfigureFragments(const FMassEntityManager & EntityManager)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458443)

<a id="sym-1458402"></a>

## FMassArchetypeData::GetFragmentData

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 859 · function

```
void * FMassArchetypeData::GetFragmentData(const int32 FragmentIndex,uint8 * ChunkRawMemory,const int32 IndexWithinChunk) const
```

AST · строки 859–862

```
861 Возвращает FragmentConfigs[FragmentIndex].GetFragmentData(ChunkRawMemory, IndexWithinChunk)
```

<a id="sym-1458403"></a>

## FMassArchetypeData::BindEntityRequirements

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 864 · prototype

```
void FMassArchetypeData::BindEntityRequirements(FMassExecutionContext & RunContext,const FMassFragmentIndicesMapping & EntityFragmentsMapping,FMassArchetypeChunk & Chunk,const int32 SubchunkStart,const int32 SubchunkLength)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458475)

<a id="sym-1458404"></a>

## FMassArchetypeData::BindChunkFragmentRequirements

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 865 · prototype

```
void FMassArchetypeData::BindChunkFragmentRequirements(FMassExecutionContext & RunContext,const FMassFragmentIndicesMapping & ChunkFragmentsMapping,FMassArchetypeChunk & Chunk)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458476)

<a id="sym-1458405"></a>

## FMassArchetypeData::BindConstSharedFragmentRequirements

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 866 · prototype

```
void FMassArchetypeData::BindConstSharedFragmentRequirements(FMassExecutionContext & RunContext,const FMassArchetypeSharedFragmentValues & SharedFragmentValues,const FMassFragmentIndicesMapping & ChunkFragmentsMapping)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458477)

<a id="sym-1458406"></a>

## FMassArchetypeData::BindSharedFragmentRequirements

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 867 · prototype

```
void FMassArchetypeData::BindSharedFragmentRequirements(FMassExecutionContext & RunContext,FMassArchetypeSharedFragmentValues & SharedFragmentValues,const FMassFragmentIndicesMapping & ChunkFragmentsMapping)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458478)

<a id="sym-1458407"></a>

## FMassArchetypeData::GetOrAddChunk

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 869 · prototype

```
FMassArchetypeChunk & FMassArchetypeData::GetOrAddChunk(const FMassArchetypeSharedFragmentValues & SharedFragmentValues,int32 & OutAbsoluteIndex,int32 & OutIndexWithinChunk)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458452)

<a id="sym-1458408"></a>

## FMassArchetypeData::AddEntityInternal

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 872 · prototype

```
int32 FMassArchetypeData::AddEntityInternal(FMassEntityHandle Entity,const FMassArchetypeSharedFragmentValues & InSharedFragmentValues)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458445)

<a id="sym-1458409"></a>

## FMassArchetypeData::RemoveEntityInternal

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 873 · prototype

```
void FMassArchetypeData::RemoveEntityInternal(const int32 AbsoluteIndex)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458454)

<a id="sym-1458410"></a>

## FMassArchetypeHelper::ArchetypeDataFromHandle

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 879 · function

```
FMassArchetypeData * FMassArchetypeHelper::ArchetypeDataFromHandle(const FMassArchetypeHandle & ArchetypeHandle)
```

Возвращает результат ArchetypeHandle.DataPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 879–882

```
881 Возвращает ArchetypeHandle.DataPtr.Get()
```

<a id="sym-1458411"></a>

## FMassArchetypeHelper::ArchetypeDataFromHandleChecked

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 883 · function

```
FMassArchetypeData & FMassArchetypeHelper::ArchetypeDataFromHandleChecked(const FMassArchetypeHandle & ArchetypeHandle)
```

Границы Ctags · строки 883–887

```
885 Вызывает check(ArchetypeHandle.IsValid())
886 Возвращает *ArchetypeHandle.DataPtr.Get()
```

<a id="sym-1458412"></a>

## FMassArchetypeHelper::ArchetypeHandleFromData

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 888 · function

```
FMassArchetypeHandle FMassArchetypeHelper::ArchetypeHandleFromData(const TSharedPtr<FMassArchetypeData> & Archetype)
```

Возвращает результат FMassArchetypeHandle с аргументами Archetype. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 888–891

```
890 Возвращает FMassArchetypeHandle(Archetype)
```

<a id="sym-1458413"></a>

## FMassArchetypeHelper::DoesArchetypeMatchRequirements

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 900 · prototype

```
bool FMassArchetypeHelper::DoesArchetypeMatchRequirements(const FMassArchetypeData & Archetype,const FMassFragmentRequirements & Requirements,const bool bBailOutOnFirstFail=true,FOutputDevice * OutputDevice=nullptr)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458507)

<a id="sym-1458414"></a>

## FMassArchetypeHelper::DoesArchetypeMatchRequirements

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 904 · prototype

```
bool FMassArchetypeHelper::DoesArchetypeMatchRequirements(const FMassArchetypeData & Archetype,const FMassFragmentRequirements & Requirements)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458504)

<a id="sym-1458415"></a>

## FMassArchetypeHelper::DoesArchetypeMatchRequirements

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 905 · prototype

```
bool FMassArchetypeHelper::DoesArchetypeMatchRequirements(const FMassArchetypeCompositionDescriptor & ArchetypeComposition,const FMassFragmentRequirements & Requirements)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458505)

<a id="sym-1458416"></a>

## FMassArchetypeHelper::DoesArchetypeMatchRequirements

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 906 · prototype

```
bool FMassArchetypeHelper::DoesArchetypeMatchRequirements(const FMassElementBitSet & ArchetypeCompositionBitSet,const FMassFragmentRequirements & Requirements)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458506)

<a id="sym-1458417"></a>

## FMassArchetypeData::GetGroups

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 912 · function

```
const UE::Mass::FArchetypeGroups & FMassArchetypeData::GetGroups() const
```

Границы Ctags · строки 912–915

```
914 Возвращает Groups
```

<a id="sym-1458418"></a>

## FMassArchetypeData::IsInGroup

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 917 · function

```
bool FMassArchetypeData::IsInGroup(const UE::Mass::FArchetypeGroupHandle GroupHandle) const
```

AST · строки 917–925

```
919 Если (GroupHandle.IsValid())
921   Объявляет — UE::Mass::FArchetypeGroupID FoundGroupID = Groups.GetID(GroupHandle.GetGroupType());
922   Возвращает FoundGroupID.IsValid() && FoundGroupID == GroupHandle.GetGroupID()
924 Возвращает false
```

<a id="sym-1458419"></a>

## FMassArchetypeData::IsInGroupOfType

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 927 · function

```
bool FMassArchetypeData::IsInGroupOfType(const UE::Mass::FArchetypeGroupType GroupType) const
```

Возвращает результат Groups.ContainsType с аргументами GroupType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 927–930

```
929 Возвращает Groups.ContainsType(GroupType)
```

<a id="sym-1458420"></a>

## FMassArchetypeData::GetCreatedArchetypeDataVersion

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 932 · function

```
uint32 FMassArchetypeData::GetCreatedArchetypeDataVersion() const
```

AST · строки 932–935

```
934 Возвращает CreatedArchetypeDataVersion
```

<a id="sym-1458421"></a>

## FMassArchetypeData::GetEntityOrderVersion

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 937 · function

```
uint32 FMassArchetypeData::GetEntityOrderVersion() const
```

AST · строки 937–940

```
939 Возвращает EntityOrderVersion
```

<a id="sym-1458422"></a>

## FMassArchetypeData::GetArchetypeVersion

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 942 · function

```
uint32 FMassArchetypeData::GetArchetypeVersion() const
```

AST · строки 942–945

```
944 Возвращает ArchetypeVersion
```

<a id="sym-1458423"></a>

## FMassArchetypeData::GetCompositionBitSet

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 947 · function

```
const FMassElementBitSet & FMassArchetypeData::GetCompositionBitSet() const
```

Границы Ctags · строки 947–950

```
949 Возвращает CompositionBitSet
```

<a id="sym-1458424"></a>

## FMassArchetypeData::GetCompositionDescriptor

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 952 · function

```
FMassArchetypeCompositionDescriptor FMassArchetypeData::GetCompositionDescriptor() const
```

Возвращает результат FMassArchetypeCompositionDescriptor с аргументами CompositionBitSet. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 952–955

```
954 Возвращает FMassArchetypeCompositionDescriptor(CompositionBitSet)
```

<a id="sym-1458425"></a>

## FMassArchetypeData::SetFragmentsData

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 958 · function

```
void FMassArchetypeData::SetFragmentsData(const FMassEntityHandle Entity,TConstArrayView<TStruct> FragmentSources)
```

AST · строки 958–981

```
960 Объявляет — FMassEntityInChunkDataHandle EntityInChunkHandle = MakeEntityHandle(Entity);
962 Перебор — for (const TStruct& Instance : FragmentSources)
964   Объявляет — const UScriptStruct* FragmentType = Instance.GetScriptStruct();
965   Вызывает check(FragmentType)
967   Если (UE::Mass::IsSparse(FragmentType) == false)
969     Объявляет — const int32 FragmentIndex = FragmentIndexMap.FindChecked(FragmentType);
970     Объявляет — void* FragmentMemory = GetFragmentData(FragmentIndex, EntityInChunkHandle);
971     Вызывает FragmentType->CopyScriptStruct(FragmentMemory, Instance.GetMemory())
973   Иначе
975     Записывает в bSparseElementsBitSetDirty значение true
976     Объявляет — UE::Mass::FChunkSparseElements& SparseElements = Chunks[EntityInChunkHandle.ChunkIndex].GetSparseElements(NumEntitiesPerChunk);
977     Вызывает SparseElements.Add(EntityInChunkHandle, FragmentType)
978     Объявляет — FStructView _ = SparseElementsStorage->AddElementInstanceToEntity(Entity, Instance);
```

<a id="sym-1458426"></a>

## FMassArchetypeData::SetFragmentData

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 984 · function

```
void FMassArchetypeData::SetFragmentData(FMassArchetypeEntityCollection::FConstEntityRangeArrayView EntityRangeContainer,const TStruct & FragmentSource)
```

AST · строки 984–1033

```
986 Вызывает check(FragmentSource.IsValid())
987 Объявляет — const UScriptStruct* FragmentType = FragmentSource.GetScriptStruct();
988 Вызывает check(FragmentType)
990 Если (UE::Mass::IsSparse(FragmentType) == false)
992   Объявляет — const int32* FragmentIndex = FragmentIndexMap.Find(FragmentType);
993   Если (LIKELY(FragmentIndex))
995     Объявляет — const int32 FragmentTypeSize = FragmentType->GetStructureSize();
996     Объявляет — const uint8* FragmentSourceMemory = FragmentSource.GetMemory();
997     Вызывает check(FragmentSourceMemory)
999     Цикл — for (FMassArchetypeChunkIterator ChunkIterator(EntityRangeContainer); ChunkIterator; ++ChunkIterator)
1001       Объявляет — uint8* FragmentMemory = static_cast<uint8*>(FragmentConfigs[*FragmentIndex].GetFragmentData(Chunks[ChunkIterator->ChunkIndex].GetRawMemory(), ChunkIterator->SubchunkStart));
1004       Цикл — for (int i = ChunkIterator->Length; i; --i, FragmentMemory += FragmentTypeSize)
1006         Вызывает FragmentType->CopyScriptStruct(FragmentMemory, FragmentSourceMemory)
1010   Иначе
1012     Вызывает UE_LOGF(LogMass, Warning , "Attempting to set value of fragment of type %ls, while it's not part of the archetype's composition" , *FragmentType->GetName())
1017 Иначе
1019   Записывает в bSparseElementsBitSetDirty значение true
1020   Цикл — for (FMassArchetypeChunkIterator ChunkIterator(EntityRangeContainer); ChunkIterator; ++ChunkIterator)
1022     Объявляет — FMassArchetypeChunk& Chunk = Chunks[ChunkIterator->ChunkIndex];
1023     Объявляет — const FMassArchetypeEntityCollection::FArchetypeEntityRange& EntityRange = *ChunkIterator;
1025     Объявляет — UE::Mass::FChunkSparseElements& SparseElements = Chunk.GetSparseElements(NumEntitiesPerChunk);
1026     Вызывает SparseElements.BatchAdd(FragmentType, EntityRange.SubchunkStart, EntityRange.Length)
1028     Объявляет — const FMassEntityHandle* EntitiesArray = Chunk.GetEntityArray(EntityListOffsetWithinChunk);
1029     Объявляет — TArrayView<const FMassEntityHandle> EntityHandlesView(&EntitiesArray[EntityRange.SubchunkStart], EntityRange.Length);
1030     Вызывает SparseElementsStorage->BatchAddElementInstancesToEntities(EntityHandlesView, FragmentSource)
```

<a id="sym-1458427"></a>

## FMassArchetypeData::ContainsAnySparseData

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 1035 · function

```
bool FMassArchetypeData::ContainsAnySparseData() const
```

AST · строки 1035–1038

```
1037 Возвращает !GetSparseElementsBitSet().IsEmpty()
```

<a id="sym-1458428"></a>

## FMassArchetypeData::ContainsSparseElement

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 1040 · function

```
bool FMassArchetypeData::ContainsSparseElement(TNotNull<const UScriptStruct * > ElementType) const
```

AST · строки 1040–1043

```
1042 Возвращает GetSparseElementsBitSet().Contains(ElementType)
```

<a id="sym-1458429"></a>

## FMassArchetypeData::GetSparseElementsBitSet

Source/Runtime/MassEntity/Internal/MassArchetypeData.h, строка 1045 · function

```
const FMassElementBitSet & FMassArchetypeData::GetSparseElementsBitSet() const
```

Границы Ctags · строки 1045–1062

```
1047 Вызывает UE_MT_SCOPED_READ_ACCESS(ChunkIterationDetector)
1049 Если (bSparseElementsBitSetDirty)
1051   Вызывает CachedSparseElementsBitSet.Reset()
1052   Перебор — for (const FMassArchetypeChunk& Chunk : Chunks)
1054     Если (Chunk.HasSparseElements())
1056       Обновляет CachedSparseElementsBitSet операцией += с Chunk.GetSparseElementsUnsafe().GetSparseElementsPresent()
1059   Записывает в bSparseElementsBitSetDirty значение false
1061 Возвращает CachedSparseElementsBitSet
```

<a id="sym-1458430"></a>

## UE::Mass::SanitizeChunkMemorySize

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 23 · function

```
uint32 UE::Mass::SanitizeChunkMemorySize(const uint32 InChunkMemorySize,const bool bLogMismatch)
```

AST · строки 23–30

```
25 Объявляет — const uint32 SanitizedSize = FMath::Clamp(InChunkMemorySize, Private::MinChunkMemorySize, Private::MaxChunkMemorySize);
26 Вызывает UE_CLOGF(bLogMismatch && SanitizedSize != InChunkMemorySize, LogMass, Warning , "ChunkMemorySize sanitization resulted in changing value. Old: %u, modified: %u" , InChunkMemorySize, SanitizedSize)
29 Возвращает SanitizedSize
```

<a id="sym-1458431"></a>

## UE::Mass::FChunkSparseElements::Add

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 35 · function

```
bool UE::Mass::FChunkSparseElements::Add(const FMassRawEntityInChunkData & EntityInChunkHandle,TNotNull<const UScriptStruct * > ElementType)
```

AST · строки 35–52

```
37 Вызывает check(IsEmpty() == false)
39 Объявляет — const int32 TypeIndex = FMassElementBitSet::GetTypeIndex(ElementType);
41 Объявляет — FMassElementBitSet& EntitySparseElements = PerEntityElements[EntityInChunkHandle.IndexWithinChunk];
42 Если (EntitySparseElements.IsBitSet(TypeIndex) == false)
44   Вызывает EntitySparseElements.AddAtIndex(TypeIndex)
45   Если (SparseElementTypesCount.Get(TypeIndex)++ == 0)
47     Вызывает SparseElementsPresent.AddAtIndex(TypeIndex)
48     Возвращает true
51 Возвращает false
```

<a id="sym-1458432"></a>

## UE::Mass::FChunkSparseElements::Remove

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 54 · function

```
bool UE::Mass::FChunkSparseElements::Remove(const FMassRawEntityInChunkData & EntityInChunkHandle,TNotNull<const UScriptStruct * > ElementType)
```

AST · строки 54–72

```
56 Вызывает check(IsEmpty() == false)
58 Объявляет — FMassElementBitSet& EntitySparseElements = PerEntityElements[EntityInChunkHandle.IndexWithinChunk];
60 Объявляет — const int32 TypeIndex = FMassElementBitSet::GetTypeIndex(ElementType);
61 Если (EntitySparseElements.IsBitSet(TypeIndex))
63   Вызывает EntitySparseElements.RemoveAtIndex(TypeIndex)
64   Если (--SparseElementTypesCount.Get(TypeIndex) == 0)
66     Вызывает SparseElementsPresent.RemoveAtIndex(TypeIndex)
67     Возвращает true
71 Возвращает false
```

<a id="sym-1458433"></a>

## UE::Mass::FChunkSparseElements::UpdateElementsPresenceOnEntityRemoval

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 74 · function

```
bool UE::Mass::FChunkSparseElements::UpdateElementsPresenceOnEntityRemoval(const int32 IndexWithinChunk)
```

AST · строки 74–87

```
76 Объявляет — bool bSparseElementsPresentDirty = false;
77 Цикл — for (FMassElementBitSet::FIndexIterator It = PerEntityElements[IndexWithinChunk].GetIndexIterator(); It; ++It)
79   Если (--SparseElementTypesCount.Get(*It) == 0)
81     Вызывает SparseElementsPresent.RemoveAtIndex(*It)
82     Записывает в bSparseElementsPresentDirty значение true
85 Вызывает PerEntityElements[IndexWithinChunk].Reset()
86 Возвращает bSparseElementsPresentDirty
```

<a id="sym-1458434"></a>

## UE::Mass::FChunkSparseElements::BatchAdd

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 89 · function

```
bool UE::Mass::FChunkSparseElements::BatchAdd(TNotNull<const UScriptStruct * > ElementType,const int32 SubchunkStart,const int32 RangeLength)
```

AST · строки 89–114

```
91 Вызывает check(IsEmpty() == false)
92 Вызывает check(SubchunkStart >= 0 && SubchunkStart + RangeLength <= PerEntityElements.Num())
94 Объявляет — uint16 NumAdded = 0;
95 Объявляет — const int32 TypeIndex = FMassElementBitSet::GetTypeIndex(ElementType);
96 Цикл — for (int32 EntityIndex = SubchunkStart; EntityIndex < SubchunkStart + RangeLength; ++EntityIndex)
98   Обновляет NumAdded операцией += с static_cast<int>(PerEntityElements[EntityIndex].IsBitSet(TypeIndex) == false)
99   Вызывает PerEntityElements[EntityIndex].AddAtIndex(TypeIndex)
102 Объявляет — bool bSparseElementsPresentDirty = false;
103 Если (NumAdded)
105   Объявляет — uint16& TotalElementsCount = SparseElementTypesCount.Get(TypeIndex);
106   Если (TotalElementsCount == 0)
108     Вызывает SparseElementsPresent.AddAtIndex(TypeIndex)
109     Записывает в bSparseElementsPresentDirty значение true
111   Обновляет TotalElementsCount операцией += с NumAdded
113 Возвращает bSparseElementsPresentDirty
```

<a id="sym-1458435"></a>

## UE::Mass::FChunkSparseElements::BatchRemove

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 116 · function

```
bool UE::Mass::FChunkSparseElements::BatchRemove(TNotNull<const UScriptStruct * > ElementType,const int32 SubchunkStart,const int32 RangeLength)
```

AST · строки 116–142

```
118 Вызывает check(IsEmpty() == false)
119 Вызывает check(SubchunkStart >= 0 && SubchunkStart + RangeLength <= PerEntityElements.Num())
121 Объявляет — uint16 NumRemoved = 0;
122 Объявляет — const int32 TypeIndex = FMassElementBitSet::GetTypeIndex(ElementType);
123 Цикл — for (int32 EntityIndex = SubchunkStart; EntityIndex < SubchunkStart + RangeLength; ++EntityIndex)
125   Обновляет NumRemoved операцией += с static_cast<int>(PerEntityElements[EntityIndex].IsBitSet(TypeIndex))
126   Вызывает PerEntityElements[EntityIndex].RemoveAtIndex(TypeIndex)
129 Объявляет — bool bSparseElementsPresentDirty = false;
130 Если (NumRemoved)
132   Объявляет — uint16& TotalElementsCount = SparseElementTypesCount.Get(TypeIndex);
133   Вызывает check(TotalElementsCount >= NumRemoved)
134   Обновляет TotalElementsCount операцией -= с NumRemoved
135   Если (TotalElementsCount == 0)
137     Вызывает SparseElementsPresent.RemoveAtIndex(TypeIndex)
138     Записывает в bSparseElementsPresentDirty значение true
141 Возвращает bSparseElementsPresentDirty
```

<a id="sym-1458436"></a>

## UE::Mass::FChunkSparseElements::Contains

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 144 · function

```
bool UE::Mass::FChunkSparseElements::Contains(const FMassRawEntityInChunkData & EntityInChunkHandle,TNotNull<const UScriptStruct * > ElementType) const
```

AST · строки 144–148

```
146 Возвращает PerEntityElements.IsValidIndex(EntityInChunkHandle.IndexWithinChunk) && PerEntityElements[EntityInChunkHandle.IndexWithinChunk].Contains(ElementType)
```

<a id="sym-1458437"></a>

## UE::Mass::FChunkSparseElements::GetAllocatedSize

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 150 · function

```
SIZE_T UE::Mass::FChunkSparseElements::GetAllocatedSize() const
```

AST · строки 150–170

```
154 Если (PerEntityElements.IsEmpty())
156   Возвращает 0
159 Объявляет — SIZE_T TotalSize = SparseElementsPresent.GetAllocatedSize() + PerEntityElements.GetAllocatedSize() + SparseElementTypesCount.GetAllocatedSize();
164 Перебор — for (const FMassElementBitSet& EntityElements : PerEntityElements)
166   Обновляет TotalSize операцией += с EntityElements.GetAllocatedSize()
169 Возвращает TotalSize
```

<a id="sym-1458438"></a>

## UE::Mass::FChunkSparseElements::MoveElementsFrom

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 172 · function

```
bool UE::Mass::FChunkSparseElements::MoveElementsFrom(FChunkSparseElements & OriginalSparseElements,const int32 OriginalIndexWithinChunk,const int32 NewIndexWithinChunk,const int32 Num)
```

AST · строки 172–218

```
174 Вызывает check(OriginalSparseElements.PerEntityElements.IsValidIndex(OriginalIndexWithinChunk) && OriginalIndexWithinChunk + Num <= OriginalSparseElements.PerEntityElements.Num() && PerEntityElements.IsValidIndex(NewIndexWithinChunk) && NewIndexWithinChunk + Num <= PerEntityElements.Num())
179 Объявляет — bool bSparseElementsPresentDirty = false;
180 Если (&OriginalSparseElements == this)
185   Цикл — for (int32 Index = NewIndexWithinChunk; Index < NewIndexWithinChunk + Num; ++Index)
187     Обновляет bSparseElementsPresentDirty операцией |= с UpdateElementsPresenceOnEntityRemoval(Index)
191 Объявляет — int32 OriginalIndex = OriginalIndexWithinChunk;
192 Объявляет — int32 NewIndex = NewIndexWithinChunk;
193 Цикл — for (int32 ItemCount = 0; ItemCount < Num; ++ItemCount, ++OriginalIndex, ++NewIndex)
195   Записывает в PerEntityElements[NewIndex] значение MoveTemp(OriginalSparseElements.PerEntityElements[OriginalIndex])
198 Если (&OriginalSparseElements != this)
200   Цикл — for (int32 Index = NewIndexWithinChunk; Index < NewIndexWithinChunk + Num; ++Index)
202     Цикл — for (FMassElementBitSet::FIndexIterator It = PerEntityElements[Index].GetIndexIterator(); It; ++It)
204       Если (SparseElementTypesCount.Get(*It)++ == 0)
206         Вызывает SparseElementsPresent.AddAtIndex(*It)
207         Записывает в bSparseElementsPresentDirty значение true
209       Если (--OriginalSparseElements.SparseElementTypesCount.Get(*It) == 0)
211         Вызывает OriginalSparseElements.SparseElementsPresent.RemoveAtIndex(*It)
212         Записывает в bSparseElementsPresentDirty значение true
217 Возвращает bSparseElementsPresentDirty
```

<a id="sym-1458439"></a>

## FMassArchetypeData::FMassArchetypeData

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 224 · function

```
FMassArchetypeData::FMassArchetypeData(const FMassArchetypeCreationParams & CreationParams)
```

AST · строки 224–233

```
225 Инициализирует — : NumEntitiesPerChunk(UE::Mass::Private::UninitializedInt32) , EntityListOffsetWithinChunk(UE::Mass::Private::UninitializedInt32) , ChunkMemorySize(UE::Mass::SanitizeChunkMemorySize(CreationParams.ChunkMemorySize ? CreationParams.ChunkMemorySize : GetDefault<UMassEntitySettings>()->ChunkMemorySize))
229 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
230   Вызывает DebugNames.Add(CreationParams.DebugName)
231   Записывает в DebugColor значение CreationParams.DebugColor
```

<a id="sym-1458440"></a>

## FMassArchetypeData::ForEachFragmentType

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 235 · function

```
void FMassArchetypeData::ForEachFragmentType(TFunction<void (const UScriptStruct *)> Function) const
```

AST · строки 235–241

```
237 Перебор — for (const FMassArchetypeFragmentConfig& FragmentData : FragmentConfigs)
239   Вызывает Function(FragmentData.FragmentType)
```

<a id="sym-1458441"></a>

## FMassArchetypeData::Initialize

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 243 · function

```
void FMassArchetypeData::Initialize(const FMassEntityManager & EntityManager,const FMassElementBitSet & InCompositionBitSet,const uint32 ArchetypeDataVersion,UE::Mass::FSparseElementsStorage & InSparseElementsStorage)
```

AST · строки 243–282

```
246 Если (!ensureMsgf(Chunks.Num() == 0, TEXT("Trying to re-initialize non-empty Mass Archetype is not supported")))
248   Завершает вызов без значения
250 Если (!ensureMsgf(CreatedArchetypeDataVersion == 0, TEXT("MassArchetype has already been initialized")))
252   Завершает вызов без значения
255 Записывает в CreatedArchetypeDataVersion значение ArchetypeDataVersion
256 Записывает в SparseElementsStorage значение &InSparseElementsStorage
258 Записывает в CompositionBitSet значение InCompositionBitSet
260 Вызывает ConfigureFragments(EntityManager)
263 Объявляет — TArray<const UScriptStruct*, TInlineAllocator<16>> ChunkFragmentList;
264 Вызывает CompositionBitSet.Get<FMassChunkFragmentBitSet>().ExportTypes(ChunkFragmentList)
265 Вызывает ChunkFragmentList.Sort(FScriptStructSortOperator())
266 Перебор — for (const UScriptStruct* ChunkFragmentType : ChunkFragmentList)
268   Вызывает check(ChunkFragmentType)
269   Вызывает ChunkFragmentsTemplate.Emplace(ChunkFragmentType)
272 Записывает в EntityListOffsetWithinChunk значение 0
274 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
276   Если (IsUnnamedArchetype())
278     Вызывает DebugNames.Add(FName(FString::Printf(TEXT("0x%X"), GetTypeHash(CompositionBitSet))))
280   Вызывает SetDebugColor(DebugColor)
```

<a id="sym-1458442"></a>

## FMassArchetypeData::InitializeWithSimilar

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 284 · function

```
void FMassArchetypeData::InitializeWithSimilar(const FMassEntityManager & EntityManager,const FMassArchetypeData & BaseArchetype,FMassElementBitSet && InCompositionBitSet,const UE::Mass::FArchetypeGroups & InGroups,const uint32 ArchetypeDataVersion,UE::Mass::FSparseElementsStorage & InSparseElementsStorage)
```

AST · строки 284–318

```
288 Вызывает checkf(IsInitialized() == false, TEXT("Trying to InitializeWithSimilar but this archetype has already been initialized"))
294 Записывает в CreatedArchetypeDataVersion значение ArchetypeDataVersion
295 Записывает в SparseElementsStorage значение &InSparseElementsStorage
297 Записывает в CompositionBitSet значение MoveTemp(InCompositionBitSet)
298 Если (CompositionBitSet.Get<FMassFragmentBitSet>() != BaseArchetype.CompositionBitSet.Get<FMassFragmentBitSet>())
300   Вызывает ConfigureFragments(EntityManager)
302 Иначе
304   Записывает в FragmentConfigs значение BaseArchetype.FragmentConfigs
305   Записывает в FragmentIndexMap значение BaseArchetype.FragmentIndexMap
306   Записывает в TotalBytesPerEntity значение BaseArchetype.TotalBytesPerEntity
307   Записывает в NumEntitiesPerChunk значение BaseArchetype.NumEntitiesPerChunk
309 Записывает в ChunkFragmentsTemplate значение BaseArchetype.ChunkFragmentsTemplate
311 Записывает в Groups значение InGroups
313 Записывает в EntityListOffsetWithinChunk значение 0
315 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
316   Вызывает SetDebugColor(DebugColor)
```

<a id="sym-1458443"></a>

## FMassArchetypeData::ConfigureFragments

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 320 · function

```
void FMassArchetypeData::ConfigureFragments(const FMassEntityManager & EntityManager)
```

AST · строки 320–368

```
322 Объявляет — TArray<const UScriptStruct*, TInlineAllocator<16>> SortedFragmentList;
323 Вызывает CompositionBitSet.Get<FMassFragmentBitSet>().ExportTypes(SortedFragmentList)
325 Вызывает SortedFragmentList.Sort(FScriptStructSortOperator())
328 Объявляет — SIZE_T FragmentSizeTallyBytes = 0;
331 Объявляет — SIZE_T AlignmentPadding = 0;
334 Обновляет FragmentSizeTallyBytes операцией += с sizeof(FMassEntityHandle)
337 Вызывает FragmentConfigs.AddDefaulted(SortedFragmentList.Num())
338 Вызывает FragmentIndexMap.Reserve(SortedFragmentList.Num())
340 Цикл — for (int32 FragmentIndex = 0; FragmentIndex < SortedFragmentList.Num(); ++FragmentIndex)
342   Объявляет — const UScriptStruct* FragmentType = SortedFragmentList[FragmentIndex];
343   Вызывает check(FragmentType)
344   Записывает в FragmentConfigs[FragmentIndex].FragmentType значение FragmentType
346   Обновляет AlignmentPadding операцией += с SIZE_T(FragmentType->GetMinAlignment())
347   Обновляет FragmentSizeTallyBytes операцией += с SIZE_T(FragmentType->GetStructureSize())
349   Вызывает FragmentIndexMap.Add(FragmentType, FragmentIndex)
352 Вызывает checkf(FragmentSizeTallyBytes < TNumericLimits<uint32>::Max(), TEXT("Single entity's size exceeds 2^32. This is not supported."))
353 Записывает в TotalBytesPerEntity значение static_cast<uint32>(FragmentSizeTallyBytes)
354 Объявляет — const SIZE_T ChunkAvailableSize = GetChunkAllocSize() - AlignmentPadding;
355 Вызывает checkf(TotalBytesPerEntity <= ChunkAvailableSize, TEXT("Single entity's size is larger than max chunk size - no entities will be created."))
357 Записывает в NumEntitiesPerChunk значение static_cast<int32>(ChunkAvailableSize / TotalBytesPerEntity)
360 Объявляет — int32 CurrentOffset = NumEntitiesPerChunk * sizeof(FMassEntityHandle);
361 Перебор — for (FMassArchetypeFragmentConfig& FragmentData : FragmentConfigs)
363   Записывает в CurrentOffset значение Align(CurrentOffset, FragmentData.FragmentType->GetMinAlignment())
364   Записывает в FragmentData.ArrayOffsetWithinChunk значение CurrentOffset
365   Объявляет — const int32 SizeOfThisFragmentArray = NumEntitiesPerChunk * FragmentData.FragmentType->GetStructureSize();
366   Обновляет CurrentOffset операцией += с SizeOfThisFragmentArray
```

<a id="sym-1458444"></a>

## FMassArchetypeData::AddEntity

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 370 · function

```
void FMassArchetypeData::AddEntity(FMassEntityHandle Entity,const FMassArchetypeSharedFragmentValues & SharedFragmentValues)
```

AST · строки 370–384

```
372 Объявляет — const int32 AbsoluteIndex = AddEntityInternal(Entity, SharedFragmentValues);
375 Объявляет — const int32 ChunkIndex = AbsoluteIndex / NumEntitiesPerChunk;
376 Объявляет — const int32 IndexWithinChunk = AbsoluteIndex - (NumEntitiesPerChunk * ChunkIndex);
378 Объявляет — FMassArchetypeChunk& Chunk = Chunks[ChunkIndex];
379 Перебор — for (const FMassArchetypeFragmentConfig& FragmentConfig : FragmentConfigs)
381   Объявляет — void* FragmentPtr = FragmentConfig.GetFragmentData(Chunk.GetRawMemory(), IndexWithinChunk);
382   Вызывает FragmentConfig.FragmentType->InitializeStruct(FragmentPtr)
```

<a id="sym-1458445"></a>

## FMassArchetypeData::AddEntityInternal

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 386 · function

```
int32 FMassArchetypeData::AddEntityInternal(FMassEntityHandle Entity,const FMassArchetypeSharedFragmentValues & SharedFragmentValues)
```

AST · строки 386–405

```
388 Вызывает checkf(SharedFragmentValues.IsSorted(), TEXT("Expecting shared fragment values to be previously sorted"))
389 Вызывает checkfSlow(SharedFragmentValues.DoesMatchComposition(CompositionBitSet) , TEXT("Expecting values for every specified shared fragment in the archetype and only those"))
392 Операция — ++ArchetypeVersion
394 Объявляет — int32 IndexWithinChunk = 0;
395 Объявляет — int32 AbsoluteIndex = 0;
397 Объявляет — FMassArchetypeChunk& DestinationChunk = GetOrAddChunk(SharedFragmentValues, AbsoluteIndex, IndexWithinChunk);
398 Вызывает DestinationChunk.AddInstance()
401 Вызывает EntityMap.Add(Entity.Index, AbsoluteIndex)
402 Записывает в DestinationChunk.GetEntityArrayElementRef(EntityListOffsetWithinChunk, IndexWithinChunk) значение Entity
404 Возвращает AbsoluteIndex
```

<a id="sym-1458446"></a>

## FMassArchetypeData::AddSparseElementToEntity

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 407 · function

```
FStructView FMassArchetypeData::AddSparseElementToEntity(FMassEntityHandle EntityHandle,TNotNull<const UScriptStruct * > ElementType)
```

AST · строки 407–424

```
409 Вызывает checkf(UE::Mass::IsSparse(ElementType), TEXT("%s is not a sparse element"), *ElementType->GetName())
411 Объявляет — FMassEntityInChunkDataHandle EntityInChunkHandle = MakeEntityHandle(EntityHandle.Index);
412 Объявляет — UE::Mass::FChunkSparseElements& SparseElements = Chunks[EntityInChunkHandle.ChunkIndex].GetSparseElements(NumEntitiesPerChunk);
414 Обновляет bSparseElementsBitSetDirty операцией |= с SparseElements.Add(EntityInChunkHandle, ElementType)
417 Если (UE::Mass::IsA<FMassTag>(ElementType))
419   Возвращает {}
422 Вызывает CA_ASSUME(SparseElementsStorage)
423 Возвращает SparseElementsStorage->AddElementToEntity(EntityHandle, ElementType)
```

<a id="sym-1458447"></a>

## FMassArchetypeData::RemoveSparseElementFromEntity

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 426 · function

```
void FMassArchetypeData::RemoveSparseElementFromEntity(FMassEntityHandle EntityHandle,TNotNull<const UScriptStruct * > ElementType)
```

AST · строки 426–440

```
428 Объявляет — FMassEntityInChunkDataHandle EntityInChunkHandle = MakeEntityHandle(EntityHandle.Index);
429 Объявляет — UE::Mass::FChunkSparseElements& SparseElements = Chunks[EntityInChunkHandle.ChunkIndex].GetSparseElementsUnsafe();
431 Если (SparseElements.IsEmpty() == false)
433   Если (UE::Mass::IsA<FMassTag>(ElementType) == false)
435     Вызывает CA_ASSUME(SparseElementsStorage)
436     Вызывает SparseElementsStorage->RemoveElementFromEntity(EntityHandle, ElementType)
438   Обновляет bSparseElementsBitSetDirty операцией |= с SparseElements.Remove(EntityInChunkHandle, ElementType)
```

<a id="sym-1458448"></a>

## FMassArchetypeData::RemoveSparseElementFromEntity

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 442 · function

```
void FMassArchetypeData::RemoveSparseElementFromEntity(FMassEntityHandle EntityHandle,const FMassElementBitSet & SparseElementsBitSet)
```

AST · строки 442–460

```
444 Объявляет — FMassEntityInChunkDataHandle EntityInChunkHandle = MakeEntityHandle(EntityHandle.Index);
445 Объявляет — UE::Mass::FChunkSparseElements& SparseElements = Chunks[EntityInChunkHandle.ChunkIndex].GetSparseElementsUnsafe();
447 Если (SparseElements.IsEmpty() == false)
449   Цикл — for (FMassElementBitSet::FIndexIterator It = SparseElementsBitSet.GetIndexIterator(); It; ++It)
451     Объявляет — const UScriptStruct* ElementType = FMassElementBitSet::GetTypeAtIndex(*It);
452     Если (UE::Mass::IsA<FMassTag>(ElementType) == false)
454       Вызывает CA_ASSUME(SparseElementsStorage)
455       Вызывает SparseElementsStorage->RemoveElementFromEntity(EntityHandle, ElementType)
457     Обновляет bSparseElementsBitSetDirty операцией |= с SparseElements.Remove(EntityInChunkHandle, ElementType)
```

<a id="sym-1458449"></a>

## FMassArchetypeData::GetMutableSparseElementDataForEntity

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 462 · function

```
FStructView FMassArchetypeData::GetMutableSparseElementDataForEntity(TNotNull<const UScriptStruct * > ElementType,const FMassEntityHandle EntityHandle) const
```

AST · строки 462–467

```
464 Вызывает check(UE::Mass::IsA<FMassTag>(ElementType) == false)
465 Вызывает CA_ASSUME(SparseElementsStorage)
466 Возвращает SparseElementsStorage->GetMutableElementDataForEntity(EntityHandle, ElementType)
```

<a id="sym-1458450"></a>

## FMassArchetypeData::GetSparseElementDataForEntity

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 469 · function

```
FConstStructView FMassArchetypeData::GetSparseElementDataForEntity(TNotNull<const UScriptStruct * > ElementType,const FMassEntityHandle EntityHandle) const
```

AST · строки 469–474

```
471 Вызывает check(UE::Mass::IsA<FMassTag>(ElementType) == false)
472 Вызывает CA_ASSUME(SparseElementsStorage)
473 Возвращает SparseElementsStorage->GetElementDataForEntity(EntityHandle, ElementType)
```

<a id="sym-1458451"></a>

## FMassArchetypeData::GetSparseElementsBitSetForEntity

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 476 · function

```
FMassElementBitSet FMassArchetypeData::GetSparseElementsBitSetForEntity(const FMassEntityHandle EntityHandle) const
```

AST · строки 476–483

```
478 Объявляет — FMassEntityInChunkDataHandle EntityInChunkHandle = MakeEntityHandle(EntityHandle.Index);
479 Вызывает checkSlow(Chunks.IsValidIndex(EntityInChunkHandle.ChunkIndex))
480 Возвращает Chunks[EntityInChunkHandle.ChunkIndex].HasSparseElements() ? Chunks[EntityInChunkHandle.ChunkIndex].GetSparseElementsUnsafe().GetElementsForEntity(EntityInChunkHandle) : FMassElementBitSet()
```

<a id="sym-1458452"></a>

## FMassArchetypeData::GetOrAddChunk

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 485 · function

```
FMassArchetypeChunk & FMassArchetypeData::GetOrAddChunk(const FMassArchetypeSharedFragmentValues & SharedFragmentValues,int32 & OutAbsoluteIndex,int32 & OutIndexWithinChunk)
```

Границы Ctags · строки 485–539

```
487 Вызывает UE_MT_SCOPED_WRITE_ACCESS(ChunkIterationDetector)
489 Записывает в OutAbsoluteIndex значение 0
490 Записывает в OutIndexWithinChunk значение 0
492 Объявляет — int32 ChunkIndex = 0;
493 Объявляет — int32 EmptyChunkIndex = INDEX_NONE;
494 Объявляет — int32 EmptyAbsoluteIndex = INDEX_NONE;
496 Объявляет — FMassArchetypeChunk* DestinationChunk = nullptr;
499 Перебор — for (FMassArchetypeChunk& Chunk : Chunks)
501   Если (Chunk.GetNumInstances() == 0)
504     Если (EmptyChunkIndex == INDEX_NONE)
506       Записывает в EmptyChunkIndex значение ChunkIndex
507       Записывает в EmptyAbsoluteIndex значение OutAbsoluteIndex
510   Иначе
510     Если (Chunk.GetNumInstances() < NumEntitiesPerChunk && Chunk.GetSharedFragmentValues().IsEquivalent(SharedFragmentValues))
512       Записывает в OutIndexWithinChunk значение Chunk.GetNumInstances()
513       Обновляет OutAbsoluteIndex операцией += с OutIndexWithinChunk
515       Записывает в DestinationChunk значение &Chunk
516       Выходит из ближайшего цикла или switch — break;
518   Обновляет OutAbsoluteIndex операцией += с NumEntitiesPerChunk
519   Операция — ++ChunkIndex
522 Если (DestinationChunk == nullptr)
525   Если (EmptyChunkIndex != INDEX_NONE)
527     Записывает в DestinationChunk значение &Chunks[EmptyChunkIndex]
528     Вызывает DestinationChunk->Recycle(ChunkFragmentsTemplate, SharedFragmentValues)
529     Записывает в OutAbsoluteIndex значение EmptyAbsoluteIndex
531   Иначе
533     Записывает в DestinationChunk значение &Chunks.Emplace_GetRef(GetChunkAllocSize(), ChunkFragmentsTemplate, SharedFragmentValues)
537 Вызывает check(DestinationChunk)
538 Возвращает *DestinationChunk
```

<a id="sym-1458453"></a>

## FMassArchetypeData::RemoveEntity

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 541 · function

```
void FMassArchetypeData::RemoveEntity(FMassEntityHandle Entity)
```

AST · строки 541–566

```
543 Объявляет — const int32 AbsoluteIndex = EntityMap.FindAndRemoveChecked(Entity.Index);
546 Объявляет — const int32 ChunkIndex = AbsoluteIndex / NumEntitiesPerChunk;
547 Объявляет — const int32 IndexWithinChunk = AbsoluteIndex - (NumEntitiesPerChunk * ChunkIndex);
548 Объявляет — FMassArchetypeChunk& Chunk = Chunks[ChunkIndex];
550 Перебор — for (const FMassArchetypeFragmentConfig& FragmentConfig : FragmentConfigs)
553   Объявляет — void* DyingFragmentPtr = FragmentConfig.GetFragmentData(Chunk.GetRawMemory(), IndexWithinChunk);
554   Вызывает FragmentConfig.FragmentType->DestroyStruct(DyingFragmentPtr)
557 Если (Chunk.HasSparseElements())
559   Объявляет — UE::Mass::FChunkSparseElements& SparseElements = Chunk.GetSparseElementsUnsafe();
560   Объявляет — const FMassElementBitSet& ElementsBitSet = SparseElements.GetElementsForEntityUnsafe(IndexWithinChunk);
561   Вызывает SparseElementsStorage->RemoveEntity(Entity, ElementsBitSet)
562   Обновляет bSparseElementsBitSetDirty операцией |= с SparseElements.UpdateElementsPresenceOnEntityRemoval(IndexWithinChunk)
565 Вызывает RemoveEntityInternal(AbsoluteIndex)
```

<a id="sym-1458454"></a>

## FMassArchetypeData::RemoveEntityInternal

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 568 · function

```
void FMassArchetypeData::RemoveEntityInternal(const int32 AbsoluteIndex)
```

AST · строки 568–612

```
570 Операция — ++EntityOrderVersion
571 Операция — ++ArchetypeVersion
573 Объявляет — const int32 ChunkIndex = AbsoluteIndex / NumEntitiesPerChunk;
574 Объявляет — const int32 IndexWithinChunk = AbsoluteIndex - (NumEntitiesPerChunk * ChunkIndex);
576 Объявляет — FMassArchetypeChunk& Chunk = Chunks[ChunkIndex];
578 Объявляет — const int32 IndexToSwapFrom = Chunk.GetNumInstances() - 1;
581 Если (IndexToSwapFrom != IndexWithinChunk)
583   Перебор — for (const FMassArchetypeFragmentConfig& FragmentConfig : FragmentConfigs)
585     Объявляет — void* DyingFragmentPtr = FragmentConfig.GetFragmentData(Chunk.GetRawMemory(), IndexWithinChunk);
586     Объявляет — void* MovingFragmentPtr = FragmentConfig.GetFragmentData(Chunk.GetRawMemory(), IndexToSwapFrom);
589     Вызывает FMemory::Memcpy(DyingFragmentPtr, MovingFragmentPtr, FragmentConfig.FragmentType->GetStructureSize())
592   Если (Chunk.HasSparseElements())
594     Объявляет — UE::Mass::FChunkSparseElements& ChunkSparseElements = Chunk.GetSparseElementsUnsafe();
595     Записывает в ChunkSparseElements.GetElementsForEntityUnsafe(IndexWithinChunk) значение MoveTemp(ChunkSparseElements.GetElementsForEntityUnsafe(IndexToSwapFrom))
599   Объявляет — const FMassEntityHandle EntityBeingSwapped = Chunk.GetEntityArrayElementRef(EntityListOffsetWithinChunk, IndexToSwapFrom);
600   Записывает в Chunk.GetEntityArrayElementRef(EntityListOffsetWithinChunk, IndexWithinChunk) значение EntityBeingSwapped
601   Записывает в EntityMap.FindChecked(EntityBeingSwapped.Index) значение AbsoluteIndex
604 Вызывает Chunk.RemoveInstance()
608 Цикл с условием — while ((Chunks.Num() > 0) && (Chunks.Last().GetNumInstances() == 0))
610   Вызывает Chunks.RemoveAt(Chunks.Num() - 1, EAllowShrinking::No)
```

<a id="sym-1458455"></a>

## FMassArchetypeData::BatchDestroyEntityChunks

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 614 · function

```
void FMassArchetypeData::BatchDestroyEntityChunks(FMassArchetypeEntityCollection::FConstEntityRangeArrayView EntityRangeContainer,TArray<FMassEntityHandle> & OutEntitiesRemoved)
```

AST · строки 614–668

```
616 Объявляет — const int32 InitialOutEntitiesCount = OutEntitiesRemoved.Num();
620 Объявляет — FMassArchetypeEntityCollection::FEntityRangeArray SortedRangeCollection(EntityRangeContainer);
621 Вызывает SortedRangeCollection.Sort([](const FMassArchetypeEntityCollection::FArchetypeEntityRange& A, const FMassArchetypeEntityCollection::FArchetypeEntityRange& B) { return A.ChunkIndex < B.ChunkIndex || (A.ChunkIndex == B.ChunkIndex && A.SubchunkStart > B.SubchunkStart); })
626 Перебор — for (const FMassArchetypeEntityCollection::FArchetypeEntityRange EntityRange : SortedRangeCollection)
628   Объявляет — FMassArchetypeChunk& Chunk = Chunks[EntityRange.ChunkIndex];
629   Объявляет — const int32 RangeLength = CalculateRangeLength(EntityRange, Chunk);
632   Объявляет — FMassEntityHandle* DyingEntityPtr = &Chunk.GetEntityArrayElementRef(EntityListOffsetWithinChunk, EntityRange.SubchunkStart);
633   Вызывает OutEntitiesRemoved.Append(DyingEntityPtr, RangeLength)
635   Если (Chunk.HasSparseElements())
637     Цикл — for (int32 RelativeIndex = 0; RelativeIndex < RangeLength; ++RelativeIndex)
639       Объявляет — UE::Mass::FChunkSparseElements& SparseElements = Chunk.GetSparseElementsUnsafe();
640       Объявляет — FMassElementBitSet& ElementsBitSet = SparseElements.GetElementsForEntityUnsafe(EntityRange.SubchunkStart + RelativeIndex);
641       Вызывает SparseElementsStorage->RemoveEntity(DyingEntityPtr[RelativeIndex], ElementsBitSet)
642       Обновляет bSparseElementsBitSetDirty операцией |= с SparseElements.UpdateElementsPresenceOnEntityRemoval(EntityRange.SubchunkStart + RelativeIndex)
643       Вызывает ElementsBitSet.Reset()
647   Перебор — for (const FMassArchetypeFragmentConfig& FragmentConfig : FragmentConfigs)
650     Объявляет — void* DyingFragmentPtr = FragmentConfig.GetFragmentData(Chunk.GetRawMemory(), EntityRange.SubchunkStart);
651     Вызывает FragmentConfig.FragmentType->DestroyStruct(DyingFragmentPtr, RangeLength)
654   Вызывает BatchRemoveEntitiesInternal(EntityRange.ChunkIndex, EntityRange.SubchunkStart, RangeLength)
657 Цикл — for (int i = InitialOutEntitiesCount; i < OutEntitiesRemoved.Num(); ++i)
659   Вызывает EntityMap.FindAndRemoveChecked(OutEntitiesRemoved[i].Index)
664 Цикл с условием — while ((Chunks.Num() > 0) && (Chunks.Last().GetNumInstances() == 0))
666   Вызывает Chunks.RemoveAt(Chunks.Num() - 1, EAllowShrinking::No)
```

<a id="sym-1458456"></a>

## FMassArchetypeData::BatchDestroyEntityChunks::__anon6fbe85260102

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 622 · function

```
FMassArchetypeData::BatchDestroyEntityChunks::__anon6fbe85260102(const FMassArchetypeEntityCollection::FArchetypeEntityRange& A, const FMassArchetypeEntityCollection::FArchetypeEntityRange& B)
```

Лямбда AST · строки 622–624

```
621 Захват лямбды — []
623 Возвращает A.ChunkIndex < B.ChunkIndex || (A.ChunkIndex == B.ChunkIndex && A.SubchunkStart > B.SubchunkStart)
```

<a id="sym-1458457"></a>

## FMassArchetypeData::HasSparseElementForEntity

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 670 · function

```
bool FMassArchetypeData::HasSparseElementForEntity(TNotNull<const UScriptStruct * > ElementType,const FMassEntityHandle EntityHandle) const
```

AST · строки 670–674

```
672 Объявляет — const FMassEntityInChunkDataHandle EntityInChunkHandle = MakeEntityHandle(EntityHandle.Index);
673 Возвращает HasSparseElementForEntity(ElementType, EntityInChunkHandle)
```

<a id="sym-1458458"></a>

## FMassArchetypeData::HasSparseElementForEntity

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 676 · function

```
bool FMassArchetypeData::HasSparseElementForEntity(TNotNull<const UScriptStruct * > ElementType,const FMassEntityInChunkDataHandle & EntityInChunkHandle) const
```

AST · строки 676–683

```
678 Вызывает checkf(Chunks.IsValidIndex(EntityInChunkHandle.ChunkIndex), TEXT("%hs: Invalid chunk index (%d out of %d)") , __FUNCTION__, EntityInChunkHandle.ChunkIndex, Chunks.Num())
681 Возвращает Chunks[EntityInChunkHandle.ChunkIndex].HasSparseElements() && Chunks[EntityInChunkHandle.ChunkIndex].GetSparseElementsUnsafe().Contains(EntityInChunkHandle, ElementType)
```

<a id="sym-1458459"></a>

## FMassArchetypeData::GetMutableFragmentDataForEntityChecked

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 685 · function

```
void * FMassArchetypeData::GetMutableFragmentDataForEntityChecked(TNotNull<const UScriptStruct * > FragmentType,const FMassEntityHandle EntityHandle)
```

AST · строки 685–690

```
687 Объявляет — void* ReturnPtr = GetMutableFragmentDataForEntity(FragmentType, EntityHandle);
688 Вызывает checkf(ReturnPtr, TEXT("Entity %s has neither a regular nor a sparse fragment of type %s"), *EntityHandle.DebugGetDescription(), *FragmentType->GetName())
689 Возвращает ReturnPtr
```

<a id="sym-1458460"></a>

## FMassArchetypeData::GetFragmentDataForEntityChecked

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 692 · function

```
const void * FMassArchetypeData::GetFragmentDataForEntityChecked(TNotNull<const UScriptStruct * > FragmentType,const FMassEntityHandle EntityHandle) const
```

AST · строки 692–697

```
696 Возвращает const_cast<FMassArchetypeData*>(this)->GetMutableFragmentDataForEntityChecked(FragmentType, EntityHandle)
```

<a id="sym-1458461"></a>

## FMassArchetypeData::GetMutableFragmentDataForEntity

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 699 · function

```
void * FMassArchetypeData::GetMutableFragmentDataForEntity(TNotNull<const UScriptStruct * > FragmentType,const FMassEntityHandle EntityHandle)
```

AST · строки 699–714

```
701 Вызывает checkf(UE::Mass::IsA<FMassFragment>(FragmentType), TEXT("%s is not a fragment type"), *FragmentType->GetName())
703 Если (const int32* FragmentIndex = FragmentIndexMap.Find(FragmentType))
705   Объявляет — FMassRawEntityInChunkData InternalIndex = MakeEntityHandle(EntityHandle.Index);
707   Возвращает GetFragmentData(*FragmentIndex, InternalIndex)
713 Возвращает UE::Mass::IsSparse(FragmentType) ? GetMutableSparseElementDataForEntity(FragmentType, EntityHandle).GetMemory() : nullptr
```

<a id="sym-1458462"></a>

## FMassArchetypeData::GetFragmentDataForEntity

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 716 · function

```
const void * FMassArchetypeData::GetFragmentDataForEntity(TNotNull<const UScriptStruct * > FragmentType,const FMassEntityHandle EntityHandle) const
```

AST · строки 716–721

```
720 Возвращает const_cast<FMassArchetypeData*>(this)->GetMutableFragmentDataForEntity(FragmentType, EntityHandle)
```

<a id="sym-1458463"></a>

## FMassArchetypeData::DoesEntityMatchSparseComposition

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 723 · function

```
bool FMassArchetypeData::DoesEntityMatchSparseComposition(const FMassEntityInChunkDataHandle & EntityInChunkHandle,const FMassElementBitSet & RequiredAllSparseElements,const FMassElementBitSet & RequiredAnySparseElements,const FMassElementBitSet & RequiredNoneSparseElements) const
```

AST · строки 723–739

```
726 Вызывает checkf(Chunks.IsValidIndex(EntityInChunkHandle.ChunkIndex), TEXT("%hs: Invalid chunk index (%d out of %d)") , __FUNCTION__, EntityInChunkHandle.ChunkIndex, Chunks.Num())
729 Если (Chunks[EntityInChunkHandle.ChunkIndex].HasSparseElements())
731   Объявляет — const FMassElementBitSet& ElementsCollection = Chunks[EntityInChunkHandle.ChunkIndex].GetSparseElementsUnsafe().GetElementsForEntity(EntityInChunkHandle);
732   Возвращает (RequiredAllSparseElements.IsEmpty() || ElementsCollection.HasAll(RequiredAllSparseElements)) && (RequiredAnySparseElements.IsEmpty() || ElementsCollection.HasAny(RequiredAnySparseElements)) && ElementsCollection.HasNone(RequiredNoneSparseElements)
738 Возвращает RequiredAllSparseElements.IsEmpty() && RequiredAnySparseElements.IsEmpty()
```

<a id="sym-1458464"></a>

## FMassArchetypeData::SetSharedFragmentsData

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 741 · function

```
void FMassArchetypeData::SetSharedFragmentsData(const FMassEntityHandle Entity,const FMassEntityInChunkDataHandle EntityInChunkHandle,FMassArchetypeSharedFragmentValues && SharedFragmentValues)
```

AST · строки 741–773

```
743 Объявляет — int32 NewAbsoluteIndex = 0;
744 Объявляет — int32 NewIndexWithinChunk = 0;
745 Объявляет — FMassArchetypeChunk& NewChunk = GetOrAddChunk(SharedFragmentValues, NewAbsoluteIndex, NewIndexWithinChunk);
746 Объявляет — FMassArchetypeChunk& OldChunk = Chunks[EntityInChunkHandle.ChunkIndex];
748 Если (ensureMsgf(&NewChunk != &OldChunk, TEXT("Found target chunk is the same as the source chunk. Probably " "caused by setting shared fragment values resulted in no change, meaning the target values equal the source values")))
751   Вызывает NewChunk.AddInstance()
754   Записывает в EntityMap[Entity.Index] значение NewAbsoluteIndex
755   Записывает в NewChunk.GetEntityArrayElementRef(EntityListOffsetWithinChunk, NewIndexWithinChunk) значение Entity
758   Вызывает MoveFragmentsToNewLocationInternal({ NewChunk.GetRawMemory(), NewIndexWithinChunk }, { EntityInChunkHandle.ChunkRawMemory, EntityInChunkHandle.IndexWithinChunk }, 1)
760   Если (OldChunk.HasSparseElements())
762     Объявляет — UE::Mass::FChunkSparseElements& OldSparseElements = OldChunk.GetSparseElementsUnsafe();
763     Объявляет — UE::Mass::FChunkSparseElements& NewSparseElements = NewChunk.GetSparseElements(NumEntitiesPerChunk);
767     Вызывает NewSparseElements.MoveElementsFrom(OldSparseElements, EntityInChunkHandle.IndexWithinChunk, NewIndexWithinChunk, 1)
771   Вызывает RemoveEntityInternal(EntityInChunkHandle.GetAbsoluteIndex(NumEntitiesPerChunk))
```

<a id="sym-1458465"></a>

## FMassArchetypeData::MoveEntityToAnotherArchetype

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 775 · function

```
void FMassArchetypeData::MoveEntityToAnotherArchetype(const FMassEntityHandle Entity,FMassArchetypeData & NewArchetype,const FMassArchetypeSharedFragmentValues * SharedFragmentValuesOverride)
```

AST с фрагментами · строки 775–795

```
777 Вызывает check(&NewArchetype != this)
779 Объявляет — const int32 AbsoluteIndex = EntityMap.FindAndRemoveChecked(Entity.Index);
780 Объявляет — const int32 ChunkIndex = AbsoluteIndex / NumEntitiesPerChunk;
781 Объявляет — const int32 IndexWithinChunk = AbsoluteIndex - (NumEntitiesPerChunk * ChunkIndex);
782 Объявляет — FMassArchetypeChunk& Chunk = Chunks[ChunkIndex];
784 Объявляет — const int32 NewAbsoluteIndex = NewArchetype.AddEntityInternal(Entity, SharedFragmentValuesOverride ? *SharedFragmentValuesOverride : Chunk.GetSharedFragmentValues());
785 Объявляет — const int32 NewChunkIndex = NewAbsoluteIndex / NewArchetype.NumEntitiesPerChunk;
786 Объявляет — const int32 NewIndexWithinChunk = NewAbsoluteIndex - (NewArchetype.NumEntitiesPerChunk * NewChunkIndex);
787 Объявляет — FMassArchetypeChunk& NewChunk = NewArchetype.Chunks[NewChunkIndex];
789 Вызывает UE_TRACE_MASS_ARCHETYPE_CREATED(NewArchetype)
790 Вызывает UE_TRACE_MASS_ENTITY_MOVED(Entity, NewArchetype)
792 Вызывает MoveFragmentsToAnotherArchetypeInternal(NewArchetype, NewChunk, NewIndexWithinChunk, Chunk, IndexWithinChunk, /*Count=*/1)
794 Вызывает RemoveEntityInternal(AbsoluteIndex)
```

<a id="sym-1458466"></a>

## FMassArchetypeData::ExecuteFunction

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 797 · function

```
void FMassArchetypeData::ExecuteFunction(FMassExecutionContext & RunContext,const FMassExecuteFunction & Function,const FMassQueryRequirementIndicesMapping & RequirementMapping,FMassArchetypeEntityCollection::FConstEntityRangeArrayView EntityRangeContainer,const FMassChunkConditionFunction & ChunkCondition)
```

AST · строки 797–839

```
799 Если (GetNumEntities() == 0)
801   Завершает вызов без значения
805 Вызывает RunContext.SetCurrentArchetype(*this)
806 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
807   Вызывает RunContext.DebugSetColor(DebugColor)
810 Объявляет — uint32 PrevSharedFragmentValuesHash = TNumericLimits<uint32>::Max();
811 Цикл — for (FMassArchetypeChunkIterator ChunkIterator(EntityRangeContainer); ChunkIterator; ++ChunkIterator)
813   Объявляет — FMassArchetypeChunk& Chunk = Chunks[ChunkIterator->ChunkIndex];
815   Объявляет — const int32 SubchunkLength = ChunkIterator->Length > 0 ? ChunkIterator->Length : (Chunk.GetNumInstances() - ChunkIterator->SubchunkStart);
816   Если (SubchunkLength)
818     Объявляет — const uint32 SharedFragmentValuesHash = GetTypeHash(Chunk.GetSharedFragmentValues());
819     Если (PrevSharedFragmentValuesHash != SharedFragmentValuesHash)
821       Записывает в PrevSharedFragmentValuesHash значение SharedFragmentValuesHash
822       Вызывает BindConstSharedFragmentRequirements(RunContext, Chunk.GetSharedFragmentValues(), RequirementMapping.ConstSharedFragments)
823       Вызывает BindSharedFragmentRequirements(RunContext, Chunk.GetMutableSharedFragmentValues(), RequirementMapping.SharedFragments)
826     Вызывает checkf((ChunkIterator->SubchunkStart + SubchunkLength) <= Chunk.GetNumInstances() && SubchunkLength > 0, TEXT("Invalid subchunk, it is going over the number of instances in the chunk or it is empty."))
828     Вызывает BindChunkFragmentRequirements(RunContext, RequirementMapping.ChunkFragments, Chunk)
829     Вызывает RunContext.BindLinkedEntity()
831     Если (RunContext.SetCurrentChunk(ChunkIterator->ChunkIndex, Chunk) && (!ChunkCondition || ChunkCondition(RunContext)))
834       Вызывает BindEntityRequirements(RunContext, RequirementMapping.EntityFragments, Chunk, ChunkIterator->SubchunkStart, SubchunkLength)
835       Вызывает Function(RunContext)
```

<a id="sym-1458467"></a>

## FMassArchetypeData::ExecuteFunction

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 841 · function

```
void FMassArchetypeData::ExecuteFunction(FMassExecutionContext & RunContext,const FMassExecuteFunction & Function,const FMassQueryRequirementIndicesMapping & RequirementMapping,const FMassChunkConditionFunction & ChunkCondition,UE::Mass::FExecutionLimiter * ExecutionLimiter)
```

AST · строки 841–900

```
843 Если (GetNumEntities() == 0)
845   Завершает вызов без значения
848 Вызывает RunContext.SetCurrentArchetype(*this)
849 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
850   Вызывает RunContext.DebugSetColor(DebugColor)
853 Объявляет — int32 ChunkIndex = 0;
854 Объявляет — int32 EntityCountRemaining = TNumericLimits<int32>::Max();
855 Объявляет — int32 MaxChunkIndex = Chunks.Num();
857 Если (ExecutionLimiter)
859   Записывает в ChunkIndex значение FMath::Max(ExecutionLimiter->ChunkIndex, 0)
860   Записывает в EntityCountRemaining значение ExecutionLimiter->EntityCountRemaining
861   Записывает в MaxChunkIndex значение FMath::Min(MaxChunkIndex, ExecutionLimiter->MaxChunkIndex)
864 Объявляет — uint32 PrevSharedFragmentValuesHash = TNumericLimits<uint32>::Max();
865 Цикл — for (; ChunkIndex < MaxChunkIndex && EntityCountRemaining > 0; ChunkIndex++)
867   Объявляет — FMassArchetypeChunk& Chunk = Chunks[ChunkIndex];
868   Объявляет — const int32 EntityCount = Chunk.GetNumInstances();
870   Если (EntityCount)
872     Объявляет — const uint32 SharedFragmentValuesHash = GetTypeHash(Chunk.GetSharedFragmentValues());
873     Если (PrevSharedFragmentValuesHash != SharedFragmentValuesHash)
875       Записывает в PrevSharedFragmentValuesHash значение SharedFragmentValuesHash
876       Вызывает BindConstSharedFragmentRequirements(RunContext, Chunk.GetSharedFragmentValues(), RequirementMapping.ConstSharedFragments)
877       Вызывает BindSharedFragmentRequirements(RunContext, Chunk.GetMutableSharedFragmentValues(), RequirementMapping.SharedFragments)
880     Вызывает BindChunkFragmentRequirements(RunContext, RequirementMapping.ChunkFragments, Chunk)
881     Вызывает RunContext.BindLinkedEntity()
883     Если (RunContext.SetCurrentChunk(ChunkIndex, Chunk) && (!ChunkCondition || ChunkCondition(RunContext)))
886       Вызывает BindEntityRequirements(RunContext, RequirementMapping.EntityFragments, Chunk, 0, Chunk.GetNumInstances())
887       Вызывает Function(RunContext)
889       Обновляет EntityCountRemaining операцией -= с EntityCount
894 Если (ExecutionLimiter)
897   Записывает в ExecutionLimiter->ChunkIndex значение ++ChunkIndex
898   Записывает в ExecutionLimiter->EntityCountRemaining значение EntityCountRemaining
```

<a id="sym-1458468"></a>

## FMassArchetypeData::ExecutionFunctionForChunk

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 902 · function

```
void FMassArchetypeData::ExecutionFunctionForChunk(FMassExecutionContext & RunContext,const FMassExecuteFunction & Function,const FMassQueryRequirementIndicesMapping & RequirementMapping,const FMassArchetypeEntityCollection::FArchetypeEntityRange & EntityRange,const FMassChunkConditionFunction & ChunkCondition)
```

AST · строки 902–927

```
904 Объявляет — FMassArchetypeChunk& Chunk = Chunks[EntityRange.ChunkIndex];
905 Объявляет — const int32 RangeLength = CalculateRangeLength(EntityRange, Chunk);
907 Если (RangeLength > 0)
909   Вызывает BindConstSharedFragmentRequirements(RunContext, Chunk.GetSharedFragmentValues(), RequirementMapping.ConstSharedFragments)
910   Вызывает BindSharedFragmentRequirements(RunContext, Chunk.GetMutableSharedFragmentValues(), RequirementMapping.SharedFragments)
912   Вызывает RunContext.SetCurrentArchetype(*this)
913   Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
914     Вызывает RunContext.DebugSetColor(DebugColor)
917   Вызывает BindChunkFragmentRequirements(RunContext, RequirementMapping.ChunkFragments, Chunk)
918   Вызывает RunContext.BindLinkedEntity()
920   Если (RunContext.SetCurrentChunk(EntityRange.ChunkIndex, Chunk) && (!ChunkCondition || ChunkCondition(RunContext)))
923     Вызывает BindEntityRequirements(RunContext, RequirementMapping.EntityFragments, Chunk, EntityRange.SubchunkStart, RangeLength)
924     Вызывает Function(RunContext)
```

<a id="sym-1458469"></a>

## FMassArchetypeData::CompactEntities

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 929 · function

```
int32 FMassArchetypeData::CompactEntities(const double TimeAllowed)
```

AST · строки 929–1023

```
931 Объявляет — int32 TotalEntitiesMoved = 0;
932 Объявляет — const double TimeAllowedEnd = FPlatformTime::Seconds() + TimeAllowed;
934 Объявляет — TMap<uint32, TArray<FMassArchetypeChunk*>> SortedChunksBySharedValues;
935 Перебор — for (FMassArchetypeChunk& Chunk : Chunks)
938   Объявляет — const int32 NumInstances = Chunk.GetNumInstances();
939   Если (NumInstances > 0 && NumInstances < NumEntitiesPerChunk)
941     Объявляет — const uint32 SharedFragmentHash = GetTypeHash(Chunk.GetSharedFragmentValues());
942     Объявляет — TArray<FMassArchetypeChunk*>& SortedChunks = SortedChunksBySharedValues.FindOrAddByHash(SharedFragmentHash, SharedFragmentHash, TArray<FMassArchetypeChunk*>());
943     Вызывает SortedChunks.Add(&Chunk)
947 Перебор — for (TPair<uint32, TArray<FMassArchetypeChunk*>>& Pair : SortedChunksBySharedValues)
949   Объявляет — TArray<FMassArchetypeChunk*>& SortedChunks = Pair.Value;
952   Если (SortedChunks.Num() <= 1)
954     Переходит к следующей итерации — continue;
957   Вызывает SortedChunks.Sort([](const FMassArchetypeChunk& LHS, const FMassArchetypeChunk& RHS) { return LHS.GetNumInstances() < RHS.GetNumInstances(); })
962   Объявляет — int32 ChunkToFillSortedIdx = 0;
963   Объявляет — int32 ChunkToEmptySortedIdx = SortedChunks.Num() - 1;
964   Цикл с условием — while (ChunkToFillSortedIdx < ChunkToEmptySortedIdx && FPlatformTime::Seconds() < TimeAllowedEnd)
966     Цикл с условием — while (ChunkToFillSortedIdx < SortedChunks.Num() && SortedChunks[ChunkToFillSortedIdx]->GetNumInstances() == NumEntitiesPerChunk)
968       Операция — ChunkToFillSortedIdx++
970     Цикл с условием — while (ChunkToEmptySortedIdx >= 0 && SortedChunks[ChunkToEmptySortedIdx]->GetNumInstances() == 0)
972       Операция — ChunkToEmptySortedIdx--
974     Если (ChunkToFillSortedIdx >= ChunkToEmptySortedIdx)
976       Выходит из ближайшего цикла или switch — break;
979     Объявляет — FMassArchetypeChunk* ChunkToFill = SortedChunks[ChunkToFillSortedIdx];
980     Объявляет — FMassArchetypeChunk* ChunkToEmpty = SortedChunks[ChunkToEmptySortedIdx];
981     Объявляет — const int32 NumberOfEntitiesToMove = FMath::Min(NumEntitiesPerChunk - ChunkToFill->GetNumInstances(), ChunkToEmpty->GetNumInstances());
982     Объявляет — const int32 FromIndex = ChunkToEmpty->GetNumInstances() - NumberOfEntitiesToMove;
983     Объявляет — const int32 ToIndex = ChunkToFill->GetNumInstances();
984     Вызывает check(NumberOfEntitiesToMove > 0)
986     Вызывает MoveFragmentsToNewLocationInternal({ChunkToFill->GetRawMemory(), ToIndex}, {ChunkToEmpty->GetRawMemory(), FromIndex} , NumberOfEntitiesToMove)
989     Если (ChunkToEmpty->HasSparseElements())
991       Объявляет — UE::Mass::FChunkSparseElements& OldSparseElements = ChunkToEmpty->GetSparseElementsUnsafe();
992       Объявляет — UE::Mass::FChunkSparseElements& NewSparseElements = ChunkToFill->GetSparseElements(NumEntitiesPerChunk);
993       Объявляет — const bool bElementsPresentDirty = NewSparseElements.MoveElementsFrom(OldSparseElements, FromIndex, ToIndex, NumberOfEntitiesToMove);
994       Обновляет bSparseElementsBitSetDirty операцией |= с bElementsPresentDirty
997     Объявляет — FMassEntityHandle* FromEntity = &ChunkToEmpty->GetEntityArrayElementRef(EntityListOffsetWithinChunk, FromIndex);
998     Объявляет — FMassEntityHandle* ToEntity = &ChunkToFill->GetEntityArrayElementRef(EntityListOffsetWithinChunk, ToIndex);
999     Вызывает FMemory::Memcpy(ToEntity, FromEntity, NumberOfEntitiesToMove * sizeof(FMassEntityHandle))
1000     Вызывает ChunkToFill->AddMultipleInstances(NumberOfEntitiesToMove)
1001     Вызывает ChunkToEmpty->RemoveMultipleInstances(NumberOfEntitiesToMove)
1003     Объявляет — const int32 ChunkToFillIdx = UE_PTRDIFF_TO_INT32(ChunkToFill - &Chunks[0]);
1004     Вызывает check(ChunkToFillIdx >= 0 && ChunkToFillIdx < Chunks.Num())
1005     Объявляет — const int32 AbsoluteIndex = ChunkToFillIdx * NumEntitiesPerChunk + ToIndex;
1007     Цикл — for (int32 i = 0; i < NumberOfEntitiesToMove; i++, ++ToEntity)
1009       Записывает в EntityMap.FindChecked(ToEntity->Index) значение AbsoluteIndex + i
1012     Обновляет TotalEntitiesMoved операцией += с NumberOfEntitiesToMove
1016 Если (TotalEntitiesMoved > 0)
1018   Операция — ++EntityOrderVersion
1019   Операция — ++ArchetypeVersion
1022 Возвращает TotalEntitiesMoved
```

<a id="sym-1458470"></a>

## FMassArchetypeData::CompactEntities::__anon6fbe85260202

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 958 · function

```
FMassArchetypeData::CompactEntities::__anon6fbe85260202(const FMassArchetypeChunk& LHS, const FMassArchetypeChunk& RHS)
```

Лямбда AST · строки 958–960

```
957 Захват лямбды — []
959 Возвращает LHS.GetNumInstances() < RHS.GetNumInstances()
```

<a id="sym-1458471"></a>

## FMassArchetypeData::GetRequirementsFragmentMapping

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1025 · function

```
void FMassArchetypeData::GetRequirementsFragmentMapping(TConstArrayView<FMassFragmentRequirementDescription> Requirements,FMassFragmentIndicesMapping & OutFragmentIndices) const
```

AST · строки 1025–1037

```
1027 Вызывает OutFragmentIndices.Reset(Requirements.Num())
1028 Перебор — for (const FMassFragmentRequirementDescription& Requirement : Requirements)
1030   Если (Requirement.RequiresBinding())
1032     Объявляет — const int32* FragmentIndex = FragmentIndexMap.Find(Requirement.StructType);
1033     Вызывает check(FragmentIndex != nullptr || Requirement.IsOptional())
1034     Вызывает OutFragmentIndices.Add(FragmentIndex ? *FragmentIndex : INDEX_NONE)
```

<a id="sym-1458472"></a>

## FMassArchetypeData::GetRequirementsChunkFragmentMapping

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1040 · function

```
void FMassArchetypeData::GetRequirementsChunkFragmentMapping(TConstArrayView<FMassFragmentRequirementDescription> ChunkRequirements,FMassFragmentIndicesMapping & OutFragmentIndices) const
```

AST · строки 1040–1063

```
1042 Объявляет — int32 LastFoundFragmentIndex = -1;
1043 Вызывает OutFragmentIndices.Reset(ChunkRequirements.Num())
1044 Перебор — for (const FMassFragmentRequirementDescription& Requirement : ChunkRequirements)
1046   Если (Requirement.RequiresBinding())
1048     Объявляет — int32 FragmentIndex = INDEX_NONE;
1049     Цикл — for (int32 i = LastFoundFragmentIndex + 1; i < ChunkFragmentsTemplate.Num(); ++i)
1051       Если (ChunkFragmentsTemplate[i].GetScriptStruct()->IsChildOf(Requirement.StructType))
1053         Записывает в FragmentIndex значение i
1054         Выходит из ближайшего цикла или switch — break;
1058     Вызывает check(FragmentIndex != INDEX_NONE || Requirement.IsOptional())
1059     Вызывает OutFragmentIndices.Add(FragmentIndex)
1060     Записывает в LastFoundFragmentIndex значение FragmentIndex
```

<a id="sym-1458473"></a>

## FMassArchetypeData::GetRequirementsConstSharedFragmentMapping

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1065 · function

```
void FMassArchetypeData::GetRequirementsConstSharedFragmentMapping(TConstArrayView<FMassFragmentRequirementDescription> Requirements,FMassFragmentIndicesMapping & OutFragmentIndices) const
```

AST · строки 1065–1084

```
1067 Если (Chunks.Num() == 0)
1069   Завершает вызов без значения
1072 Объявляет — const FMassArchetypeSharedFragmentValues& SharedFragmentValues = Chunks[0].GetSharedFragmentValues();
1074 Вызывает OutFragmentIndices.Reset(Requirements.Num())
1075 Перебор — for (const FMassFragmentRequirementDescription& Requirement : Requirements)
1077   Если (Requirement.RequiresBinding())
1079     Объявляет — const int32 FragmentIndex = SharedFragmentValues.GetConstSharedFragments().IndexOfByPredicate(FStructTypeEqualOperator(Requirement.StructType));
1080     Вызывает check(FragmentIndex != INDEX_NONE || Requirement.IsOptional())
1081     Вызывает OutFragmentIndices.Add(FragmentIndex)
```

<a id="sym-1458474"></a>

## FMassArchetypeData::GetRequirementsSharedFragmentMapping

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1086 · function

```
void FMassArchetypeData::GetRequirementsSharedFragmentMapping(TConstArrayView<FMassFragmentRequirementDescription> Requirements,FMassFragmentIndicesMapping & OutFragmentIndices) const
```

AST · строки 1086–1106

```
1088 Если (Chunks.Num() == 0)
1090   Завершает вызов без значения
1094 Объявляет — const FMassArchetypeSharedFragmentValues& SharedFragmentValues = Chunks[0].GetSharedFragmentValues();
1096 Вызывает OutFragmentIndices.Reset(Requirements.Num())
1097 Перебор — for (const FMassFragmentRequirementDescription& Requirement : Requirements)
1099   Если (Requirement.RequiresBinding())
1101     Объявляет — const int32 FragmentIndex = SharedFragmentValues.GetSharedFragments().IndexOfByPredicate(FStructTypeEqualOperator(Requirement.StructType));
1102     Вызывает check(FragmentIndex != INDEX_NONE || Requirement.IsOptional())
1103     Вызывает OutFragmentIndices.Add(FragmentIndex)
```

<a id="sym-1458475"></a>

## FMassArchetypeData::BindEntityRequirements

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1108 · function

```
void FMassArchetypeData::BindEntityRequirements(FMassExecutionContext & RunContext,const FMassFragmentIndicesMapping & EntityFragmentsMapping,FMassArchetypeChunk & Chunk,const int32 SubchunkStart,const int32 SubchunkLength)
```

AST · строки 1108–1154

```
1111 Объявляет — const int32 NumEntities = SubchunkLength >= 0 ? FMath::Min(SubchunkLength, Chunk.GetNumInstances() - SubchunkStart) : Chunk.GetNumInstances();
1112 Вызывает check(SubchunkStart >= 0 && SubchunkStart < Chunk.GetNumInstances())
1114 Если (EntityFragmentsMapping.Num() > 0)
1116   Вызывает check(RunContext.GetMutableRequirements().Num() == EntityFragmentsMapping.Num())
1118   Цикл — for (int i = 0; i < EntityFragmentsMapping.Num(); ++i)
1120     Объявляет — FMassExecutionContext::FFragmentView& Requirement = RunContext.FragmentViews[i];
1121     Объявляет — const int32 FragmentIndex = EntityFragmentsMapping[i];
1123     Вызывает check(FragmentIndex != INDEX_NONE || Requirement.Requirement.IsOptional())
1124     Если (FragmentIndex != INDEX_NONE)
1126       Записывает в Requirement.FragmentView значение TArrayView<FMassFragment>((FMassFragment*)GetFragmentData(FragmentIndex, Chunk.GetRawMemory(), SubchunkStart), NumEntities)
1128     Иначе
1131       Записывает в Requirement.FragmentView значение TArrayView<FMassFragment>()
1135 Иначе
1138   Перебор — for (FMassExecutionContext::FFragmentView& Requirement : RunContext.GetMutableRequirements())
1140     Объявляет — const int32* FragmentIndex = FragmentIndexMap.Find(Requirement.Requirement.StructType);
1141     Вызывает check(FragmentIndex != nullptr || Requirement.Requirement.IsOptional())
1142     Если (FragmentIndex)
1144       Записывает в Requirement.FragmentView значение TArrayView<FMassFragment>((FMassFragment*)GetFragmentData(*FragmentIndex, Chunk.GetRawMemory(), SubchunkStart), NumEntities)
1146     Иначе
1148       Записывает в Requirement.FragmentView значение TArrayView<FMassFragment>()
1153 Записывает в RunContext.EntityListView значение TArrayView<FMassEntityHandle>(&Chunk.GetEntityArrayElementRef(EntityListOffsetWithinChunk, SubchunkStart), NumEntities)
```

<a id="sym-1458476"></a>

## FMassArchetypeData::BindChunkFragmentRequirements

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1156 · function

```
void FMassArchetypeData::BindChunkFragmentRequirements(FMassExecutionContext & RunContext,const FMassFragmentIndicesMapping & ChunkFragmentsMapping,FMassArchetypeChunk & Chunk)
```

AST · строки 1156–1180

```
1158 Если (ChunkFragmentsMapping.Num() > 0)
1160   Вызывает check(RunContext.GetMutableChunkRequirements().Num() == ChunkFragmentsMapping.Num())
1162   Цикл — for (int i = 0; i < ChunkFragmentsMapping.Num(); ++i)
1164     Объявляет — FMassExecutionContext::FChunkFragmentView& ChunkRequirement = RunContext.ChunkFragmentViews[i];
1165     Объявляет — const int32 ChunkFragmentIndex = ChunkFragmentsMapping[i];
1167     Вызывает check(ChunkFragmentIndex != INDEX_NONE || ChunkRequirement.Requirement.IsOptional())
1168     Записывает в ChunkRequirement.FragmentView значение ChunkFragmentIndex != INDEX_NONE ? Chunk.GetMutableChunkFragmentViewChecked(ChunkFragmentIndex) : FStructView()
1171 Иначе
1173   Перебор — for (FMassExecutionContext::FChunkFragmentView& ChunkRequirement : RunContext.GetMutableChunkRequirements())
1175     Объявляет — FInstancedStruct* ChunkFragmentInstance = Chunk.FindMutableChunkFragment(ChunkRequirement.Requirement.StructType);
1176     Вызывает check(ChunkFragmentInstance != nullptr || ChunkRequirement.Requirement.IsOptional())
1177     Записывает в ChunkRequirement.FragmentView значение ChunkFragmentInstance ? FStructView(*ChunkFragmentInstance) : FStructView()
```

<a id="sym-1458477"></a>

## FMassArchetypeData::BindConstSharedFragmentRequirements

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1182 · function

```
void FMassArchetypeData::BindConstSharedFragmentRequirements(FMassExecutionContext & RunContext,const FMassArchetypeSharedFragmentValues & SharedFragmentValues,const FMassFragmentIndicesMapping & FragmentsMapping)
```

AST · строки 1182–1206

```
1184 Если (FragmentsMapping.Num() > 0)
1186   Вызывает check(RunContext.GetMutableConstSharedRequirements().Num() == FragmentsMapping.Num())
1188   Цикл — for (int i = 0; i < FragmentsMapping.Num(); ++i)
1190     Объявляет — FMassExecutionContext::FConstSharedFragmentView& Requirement = RunContext.ConstSharedFragmentViews[i];
1191     Объявляет — const int32 FragmentIndex = FragmentsMapping[i];
1193     Вызывает check(FragmentIndex != INDEX_NONE || Requirement.Requirement.IsOptional())
1194     Записывает в Requirement.FragmentView значение FragmentIndex != INDEX_NONE ? FConstStructView(SharedFragmentValues.GetConstSharedFragments()[FragmentIndex]) : FConstStructView()
1197 Иначе
1199   Перебор — for (FMassExecutionContext::FConstSharedFragmentView& Requirement : RunContext.GetMutableConstSharedRequirements())
1201     Объявляет — const FConstSharedStruct* SharedFragment = SharedFragmentValues.GetConstSharedFragments().FindByPredicate(FStructTypeEqualOperator(Requirement.Requirement.StructType) );
1202     Вызывает check(SharedFragment != nullptr || Requirement.Requirement.IsOptional())
1203     Записывает в Requirement.FragmentView значение SharedFragment ? FConstStructView(*SharedFragment) : FConstStructView()
```

<a id="sym-1458478"></a>

## FMassArchetypeData::BindSharedFragmentRequirements

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1208 · function

```
void FMassArchetypeData::BindSharedFragmentRequirements(FMassExecutionContext & RunContext,FMassArchetypeSharedFragmentValues & SharedFragmentValues,const FMassFragmentIndicesMapping & FragmentsMapping)
```

AST · строки 1208–1232

```
1210 Если (FragmentsMapping.Num() > 0)
1212   Вызывает check(RunContext.GetMutableSharedRequirements().Num() == FragmentsMapping.Num())
1214   Цикл — for (int i = 0; i < FragmentsMapping.Num(); ++i)
1216     Объявляет — FMassExecutionContext::FSharedFragmentView& Requirement = RunContext.SharedFragmentViews[i];
1217     Объявляет — const int32 FragmentIndex = FragmentsMapping[i];
1219     Вызывает check(FragmentIndex != INDEX_NONE || Requirement.Requirement.IsOptional())
1220     Записывает в Requirement.FragmentView значение FragmentIndex != INDEX_NONE ? FStructView(SharedFragmentValues.GetMutableSharedFragments()[FragmentIndex]) : FStructView()
1223 Иначе
1225   Перебор — for (FMassExecutionContext::FSharedFragmentView& Requirement : RunContext.GetMutableSharedRequirements())
1227     Объявляет — FSharedStruct* SharedFragment = SharedFragmentValues.GetMutableSharedFragments().FindByPredicate(FStructTypeEqualOperator(Requirement.Requirement.StructType));
1228     Вызывает check(SharedFragment != nullptr || Requirement.Requirement.IsOptional())
1229     Записывает в Requirement.FragmentView значение SharedFragment ? FStructView(*SharedFragment) : FStructView()
```

<a id="sym-1458479"></a>

## FMassArchetypeData::GetNonEmptyChunkCount

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1234 · function

```
int32 FMassArchetypeData::GetNonEmptyChunkCount() const
```

AST · строки 1234–1245

```
1236 Объявляет — int32 NumAllocatedChunks = 0;
1237 Перебор — for (const FMassArchetypeChunk& Chunk : Chunks)
1239   Если (Chunk.GetRawMemory() != nullptr)
1241     Операция — ++NumAllocatedChunks
1244 Возвращает NumAllocatedChunks
```

<a id="sym-1458480"></a>

## FMassArchetypeData::GetAllocatedSize

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1247 · function

```
SIZE_T FMassArchetypeData::GetAllocatedSize() const
```

AST · строки 1247–1265

```
1249 Объявляет — const int32 NumAllocatedChunkBuffers = GetNonEmptyChunkCount();
1251 Объявляет — SIZE_T PerChunkOwnedSize = 0;
1252 Перебор — for (const FMassArchetypeChunk& Chunk : Chunks)
1254   Обновляет PerChunkOwnedSize операцией += с Chunk.GetAllocatedSize()
1257 Возвращает sizeof(FMassArchetypeData) + ChunkFragmentsTemplate.GetAllocatedSize() + FragmentConfigs.GetAllocatedSize() + Chunks.GetAllocatedSize() + (NumAllocatedChunkBuffers * GetChunkAllocSize()) + PerChunkOwnedSize + EntityMap.GetAllocatedSize() + FragmentIndexMap.GetAllocatedSize()
```

<a id="sym-1458481"></a>

## FMassArchetypeData::GetSparseElementsBookkeepingAllocatedSize

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1267 · function

```
SIZE_T FMassArchetypeData::GetSparseElementsBookkeepingAllocatedSize() const
```

AST · строки 1267–1275

```
1269 Объявляет — SIZE_T TotalSize = 0;
1270 Перебор — for (const FMassArchetypeChunk& Chunk : Chunks)
1272   Обновляет TotalSize операцией += с Chunk.GetSparseElementsUnsafe().GetAllocatedSize()
1274 Возвращает TotalSize
```

<a id="sym-1458482"></a>

## FMassArchetypeData::ExportEntityHandles

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1277 · function

```
void FMassArchetypeData::ExportEntityHandles(const TConstArrayView<FMassArchetypeEntityCollection::FArchetypeEntityRange> Ranges,TArray<FMassEntityHandle> & InOutHandles) const
```

AST · строки 1277–1298

```
1279 Объявляет — int32 TotalEntities = 0;
1280 Перебор — for (const FMassArchetypeEntityCollection::FArchetypeEntityRange& Range : Ranges)
1282   Вызывает check(Chunks.IsValidIndex(Range.ChunkIndex))
1283   Обновляет TotalEntities операцией += с (Range.Length > 0) ? Range.Length : (Chunks[Range.ChunkIndex].GetNumInstances() - Range.SubchunkStart)
1286 Объявляет — int32 StartIndex = InOutHandles.Num();
1287 Вызывает InOutHandles.AddUninitialized(TotalEntities)
1289 Перебор — for (const FMassArchetypeEntityCollection::FArchetypeEntityRange& Range : Ranges)
1291   Объявляет — const FMassArchetypeChunk& Chunk = Chunks[Range.ChunkIndex];
1292   Объявляет — const FMassEntityHandle* EntitiesArray = Chunk.GetEntityArray(EntityListOffsetWithinChunk);
1293   Объявляет — const int32 RangeLength = CalculateRangeLength(Range, Chunk);
1294   Вызывает FMemory::Memcpy(&InOutHandles[StartIndex], &EntitiesArray[Range.SubchunkStart], RangeLength * sizeof(FMassEntityHandle))
1296   Обновляет StartIndex операцией += с RangeLength
```

<a id="sym-1458483"></a>

## FMassArchetypeData::ExportEntityHandles

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1300 · function

```
void FMassArchetypeData::ExportEntityHandles(TArray<FMassEntityHandle> & InOutHandles) const
```

AST · строки 1300–1306

```
1302 Перебор — for (const FMassArchetypeChunk& Chunk : Chunks)
1304   Вызывает InOutHandles.Append(Chunk.GetEntityArray(EntityListOffsetWithinChunk), Chunk.GetNumInstances())
```

<a id="sym-1458484"></a>

## FMassArchetypeData::ListEntitiesForEachChunk

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1308 · function

```
void FMassArchetypeData::ListEntitiesForEachChunk(TFunctionRef<void (TConstArrayView<FMassEntityHandle>)> Function) const
```

AST · строки 1308–1317

```
1310 Перебор — for (const FMassArchetypeChunk& Chunk : Chunks)
1312   Если (int32 ChuckInstanceCount = Chunk.GetNumInstances(); ChuckInstanceCount > 0)
1314     Вызывает Function(TConstArrayView<FMassEntityHandle>(Chunk.GetEntityArray(EntityListOffsetWithinChunk), ChuckInstanceCount))
```

<a id="sym-1458485"></a>

## FMassArchetypeData::DebugGetDescription

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1319 · function

```
FString FMassArchetypeData::DebugGetDescription() const
```

AST · строки 1319–1337

```
1321 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
1322   Объявляет — FStringOutputDevice OutDescription;
1324   Если (!DebugNames.IsEmpty())
1326     Обновляет OutDescription операцией += с TEXT("Name: ")
1327     Обновляет OutDescription операцией += с GetCombinedDebugNamesAsString()
1328     Обновляет OutDescription операцией += с TEXT("\n")
1330   Обновляет OutDescription операцией += с TEXT("\nElements: ")
1331   Вызывает CompositionBitSet.DebugGetStringDesc(OutDescription)
1333   Возвращает static_cast<FString>(OutDescription)
1334   Ветка препроцессора — #else
1335     Возвращает {}
```

<a id="sym-1458486"></a>

## FMassArchetypeData::DebugGetEntityMemoryNumbers

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1340 · function

```
void FMassArchetypeData::DebugGetEntityMemoryNumbers(SIZE_T & OutActiveChunksMemorySize,SIZE_T & OutActiveEntitiesMemorySize) const
```

AST · строки 1340–1344

```
1342 Записывает в OutActiveChunksMemorySize значение GetChunkAllocSize() * GetNonEmptyChunkCount()
1343 Записывает в OutActiveEntitiesMemorySize значение TotalBytesPerEntity * EntityMap.Num()
```

<a id="sym-1458487"></a>

## FMassArchetypeData::GetCombinedDebugNamesAsString

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1346 · function

```
FString FMassArchetypeData::GetCombinedDebugNamesAsString() const
```

AST · строки 1346–1358

```
1348 Объявляет — TStringBuilder<256> StringBuilder;
1349 Цикл — for (int i = 0; i < DebugNames.Num(); i++)
1351   Если (i > 0)
1353     Вызывает StringBuilder.Append(TEXT(", "))
1355   Вызывает StringBuilder.Append(DebugNames[i].ToString())
1357 Возвращает StringBuilder.ToString()
```

<a id="sym-1458488"></a>

## FMassArchetypeData::DebugPrintArchetype

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1360 · function

```
void FMassArchetypeData::DebugPrintArchetype(FOutputDevice & Ar)
```

AST · строки 1360–1435

```
1362 Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("Name: %s"), *GetCombinedDebugNamesAsString())
1364 Объявляет — FStringOutputDevice ElementsDescription;
1365 Вызывает CompositionBitSet.DebugGetStringDesc(ElementsDescription)
1366 Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("Elements: %s"), *ElementsDescription)
1367 Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("\tChunks: %d x %llu KB = %llu KB total"), Chunks.Num(), GetChunkAllocSize() / 1024, (GetChunkAllocSize()*Chunks.Num()) / 1024)
1369 Объявляет — int ChunkWithFragmentsCount = 0;
1370 Перебор — for (FMassArchetypeChunk& Chunk : Chunks)
1372   Обновляет ChunkWithFragmentsCount операцией += с Chunk.DebugGetChunkFragmentCount() > 0 ? 1 : 0
1374 Если (ChunkWithFragmentsCount)
1376   Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("\tChunks with fragments: %d"), ChunkWithFragmentsCount)
1379 Объявляет — const int32 CurrentEntityCapacity = Chunks.Num() * NumEntitiesPerChunk;
1380 Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("\tEntity Count    : %d"), EntityMap.Num())
1381 Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("\tEntity Capacity : %d"), CurrentEntityCapacity)
1382 Если (Chunks.Num() > 1)
1384   Объявляет — const float Scaler = 100.0f / static_cast<float>(CurrentEntityCapacity);
1386   Объявляет — int EntitiesPerChunkMin = CurrentEntityCapacity;
1387   Объявляет — int EntitiesPerChunkMax = 0;
1388   Цикл — for (int ChunkIndex = 0; ChunkIndex < Chunks.Num() - 1; ++ChunkIndex)
1390     Объявляет — const int Population = Chunks[ChunkIndex].GetNumInstances();
1391     Записывает в EntitiesPerChunkMin значение FMath::Min(Population, EntitiesPerChunkMin)
1392     Записывает в EntitiesPerChunkMax значение FMath::Max(Population, EntitiesPerChunkMax)
1394   Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("\tEntity Occupancy: %.1f%% (min: %.1f%%, max: %.1f%%)"), Scaler * static_cast<float>(EntityMap.Num()), Scaler * static_cast<float>(EntitiesPerChunkMin), Scaler * static_cast<float>(EntitiesPerChunkMax))
1399 Иначе
1401   Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("\tEntity Occupancy: %.1f%%"), CurrentEntityCapacity > 0 ? ((static_cast<float>(EntityMap.Num()) * 100.0f) / static_cast<float>(CurrentEntityCapacity)) : 0.f)
1404 Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("\tBytes / Entity  : %u"), TotalBytesPerEntity)
1405 Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("\tEntities / Chunk: %d"), NumEntitiesPerChunk)
1407 Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("\tOffset 0x%04X: Entity[] (%llu bytes each)"), EntityListOffsetWithinChunk, sizeof(FMassEntityHandle))
1408 Объявляет — int32 NextExpectedOffset = EntityListOffsetWithinChunk + sizeof(FMassEntityHandle) * NumEntitiesPerChunk;
1409 Объявляет — int32 TotalPaddingBytes = 0;
1410 Объявляет — int32 TotalBytesOfValidData = sizeof(FMassEntityHandle) * NumEntitiesPerChunk;
1411 Перебор — for (const FMassArchetypeFragmentConfig& FragmentConfig : FragmentConfigs)
1413   Объявляет — const int32 PaddingBeforeFragment = FragmentConfig.ArrayOffsetWithinChunk - NextExpectedOffset;
1414   Если (PaddingBeforeFragment > 0)
1416     Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("\tOffset 0x%04X: <Padding> (%d bytes)"), NextExpectedOffset, PaddingBeforeFragment)
1417     Обновляет TotalPaddingBytes операцией += с PaddingBeforeFragment
1419   Обновляет TotalBytesOfValidData операцией += с FragmentConfig.FragmentType->GetStructureSize() * NumEntitiesPerChunk
1420   Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("\tOffset 0x%04X: %s[] (%d bytes each)"), FragmentConfig.ArrayOffsetWithinChunk, *FragmentConfig.FragmentType->GetName(), FragmentConfig.FragmentType->GetStructureSize())
1421   Записывает в NextExpectedOffset значение FragmentConfig.ArrayOffsetWithinChunk + FragmentConfig.FragmentType->GetStructureSize() * NumEntitiesPerChunk
1424 Объявляет — const SIZE_T UnusablePaddingOffset = TotalBytesPerEntity * NumEntitiesPerChunk;
1425 Объявляет — const SIZE_T UnusablePaddingAmount = GetChunkAllocSize() - UnusablePaddingOffset;
1426 Если (UnusablePaddingAmount > 0)
1428   Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("\tOffset 0x%04llX: WastePadding[] (%llu bytes total)"), UnusablePaddingOffset, UnusablePaddingAmount)
1431 Если (TotalPaddingBytes > 0)
1433   Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("\tTotal alignment padding between fragments: %d bytes"), TotalPaddingBytes)
```

<a id="sym-1458489"></a>

## FMassArchetypeData::DebugPrintEntity

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1437 · function

```
void FMassArchetypeData::DebugPrintEntity(FMassEntityHandle Entity,FOutputDevice & Ar,const TCHAR * InPrefix) const
```

AST · строки 1437–1451

```
1439 Перебор — for (const FMassArchetypeFragmentConfig& FragmentConfig : FragmentConfigs)
1441   Объявляет — const void* Data = GetFragmentDataForEntityChecked(FragmentConfig.FragmentType, Entity);
1443   Объявляет — FString FragmentName = FragmentConfig.FragmentType->GetName();
1444   Вызывает FragmentName.RemoveFromStart(InPrefix)
1446   Объявляет — FString ValueStr;
1447   Вызывает FragmentConfig.FragmentType->ExportText(ValueStr, Data, /*Default*/nullptr, /*OwnerObject*/nullptr, EPropertyPortFlags::PPF_IncludeTransient, /*ExportRootScope*/nullptr)
1449   Вызывает Ar.Logf(TEXT("%s: %s"), *FragmentName, *ValueStr)
```

<a id="sym-1458490"></a>

## FMassArchetypeData::DebugGetChunk

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1453 · function

```
const FMassArchetypeChunk & FMassArchetypeData::DebugGetChunk(const int32 Index) const
```

Границы Ctags · строки 1453–1457

```
1455 Объявляет — static FMassArchetypeChunk DummyChunk(0, {}, {});
1456 Возвращает Chunks.IsValidIndex(Index) ? Chunks[Index] : DummyChunk
```

<a id="sym-1458491"></a>

## FMassArchetypeData::SetDebugColor

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1460 · function

```
void FMassArchetypeData::SetDebugColor(const FColor InDebugColor)
```

AST · строки 1460–1481

```
1462 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
1463   Если (InDebugColor == FColor{0})
1466     Объявляет — const uint32 CompositionHash = GetTypeHash(CompositionBitSet);
1467     Объявляет — const uint8* Bytes = reinterpret_cast<const uint8*>(&CompositionHash);
1469     Объявляет — const FLinearColor AdjustedColor = FLinearColor::MakeFromHSV8( static_cast<uint8>((Bytes[0] >> 1) + (Bytes[1] >> 1)), static_cast<uint8>((Bytes[2] >> 1) + 128), static_cast<uint8>((Bytes[3] >> 1) + 128) );
1474     Записывает в DebugColor значение AdjustedColor.ToFColorSRGB()
1476   Иначе
1478     Записывает в DebugColor значение InDebugColor
```

<a id="sym-1458492"></a>

## FMassArchetypeData::REMOVEME_GetArrayViewForFragmentInChunk

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1483 · function

```
void FMassArchetypeData::REMOVEME_GetArrayViewForFragmentInChunk(int32 ChunkIndex,const UScriptStruct * FragmentType,void * & OutChunkBase,int32 & OutNumEntities)
```

AST · строки 1483–1490

```
1485 Объявляет — const FMassArchetypeChunk& Chunk = Chunks[ChunkIndex];
1486 Объявляет — const int32 FragmentIndex = FragmentIndexMap.FindChecked(FragmentType);
1488 Записывает в OutChunkBase значение FragmentConfigs[FragmentIndex].GetFragmentData(Chunk.GetRawMemory(), 0)
1489 Записывает в OutNumEntities значение Chunk.GetNumInstances()
```

<a id="sym-1458493"></a>

## FMassArchetypeData::BatchAddEntities

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1495 · function

```
void FMassArchetypeData::BatchAddEntities(TConstArrayView<FMassEntityHandle> Entities,const FMassArchetypeSharedFragmentValues & SharedFragmentValues,TArray<FMassArchetypeEntityCollection::FArchetypeEntityRange> & OutNewRanges)
```

AST · строки 1495–1523

```
1497 Вызывает SCOPE_CYCLE_COUNTER(STAT_Mass_ArchetypeBatchAdd)
1499 Вызывает checkfSlow(SharedFragmentValues.DoesMatchComposition(CompositionBitSet) , TEXT("%hs parameter SharedFragmentValues doesn't match archetype's composition"), __FUNCTION__)
1502 Операция — ++ArchetypeVersion
1504 Объявляет — FMassArchetypeEntityCollection::FArchetypeEntityRange ResultSubchunk;
1505 Записывает в ResultSubchunk.ChunkIndex значение 0
1506 Объявляет — int32 NumberMoved = 0;
1507 Тело цикла — do
1509   Записывает в ResultSubchunk значение PrepareNextEntitiesSpanInternal(MakeArrayView(Entities.GetData() + NumberMoved, Entities.Num() - NumberMoved), SharedFragmentValues, ResultSubchunk.ChunkIndex)
1510   Вызывает check(Chunks.IsValidIndex(ResultSubchunk.ChunkIndex) && Chunks[ResultSubchunk.ChunkIndex].IsValidSubChunk(ResultSubchunk.SubchunkStart, ResultSubchunk.Length))
1512   Перебор — for (const FMassArchetypeFragmentConfig& FragmentConfig : FragmentConfigs)
1514     Объявляет — void* FragmentPtr = FragmentConfig.GetFragmentData(Chunks[ResultSubchunk.ChunkIndex].GetRawMemory(), ResultSubchunk.SubchunkStart);
1515     Вызывает FragmentConfig.FragmentType->InitializeStruct(FragmentPtr, ResultSubchunk.Length)
1518   Обновляет NumberMoved операцией += с ResultSubchunk.Length
1520   Вызывает OutNewRanges.Add(ResultSubchunk)
1507 Условие продолжения — (NumberMoved < Entities.Num())
```

<a id="sym-1458494"></a>

## FMassArchetypeData::BatchMoveEntitiesToAnotherArchetype

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1525 · function

```
void FMassArchetypeData::BatchMoveEntitiesToAnotherArchetype(const FMassArchetypeEntityCollection & EntityCollection,FMassArchetypeData & NewArchetype,TArray<FMassEntityHandle> & OutEntitiesBeingMoved,TArray<FMassArchetypeEntityCollection::FArchetypeEntityRange> * OutNewRanges,const FMassArchetypeSharedFragmentValues * SharedFragmentValuesToAdd,const FMassSharedFragmentBitSet * SharedFragmentToRemoveBitSet,const FMassConstSharedFragmentBitSet * ConstSharedFragmentToRemoveBitSet)
```

AST с фрагментами · строки 1525–1643

```
1530 Вызывает check(&NewArchetype != this)
1533 Объявляет — const bool bChangeSharedFragments = SharedFragmentValuesToAdd || SharedFragmentToRemoveBitSet || ConstSharedFragmentToRemoveBitSet;
1534 Объявляет — FMassElementBitSet NewSharedElementComposition;
1535 Если (bChangeSharedFragments)
1537   Записывает в NewSharedElementComposition значение CompositionBitSet.GetSharedFragments()
1538   Если (SharedFragmentToRemoveBitSet)
1540     Обновляет NewSharedElementComposition операцией -= с *SharedFragmentToRemoveBitSet
1542   Если (ConstSharedFragmentToRemoveBitSet)
1544     Обновляет NewSharedElementComposition операцией -= с *ConstSharedFragmentToRemoveBitSet
1546   Если (SharedFragmentValuesToAdd)
1548     Обновляет NewSharedElementComposition операцией += с SharedFragmentValuesToAdd->GetBitSet()
1551   Объявляет — const bool bIsValidArchetype = DoContainEquivalentSharedFragments(NewArchetype.GetCompositionBitSet(), NewSharedElementComposition);
1552   Вызывает testableCheckfReturn(bIsValidArchetype, return, TEXT("%hs combined new shared fragment composition doesn't match the  target archetype's composition"), __FUNCTION__)
1555 Объявляет — TArray<FMassArchetypeEntityCollection::FArchetypeEntityRange> Subchunks(EntityCollection.GetRanges());
1557 Объявляет — const int32 InitialOutEntitiesCount = OutEntitiesBeingMoved.Num();
1559 Перебор — for (const FMassArchetypeEntityCollection::FArchetypeEntityRange EntityRange : Subchunks)
1561   Если (!ensureMsgf(EntityRange.IsSet() && EntityRange.Length >= 0, TEXT("We only expect to get valid EntityRanges at this point.")))
1563     Переходит к следующей итерации — continue;
1566   Объявляет — FMassArchetypeChunk& Chunk = Chunks[EntityRange.ChunkIndex];
1567   Объявляет — const int32 RangeLength = CalculateRangeLength(EntityRange, Chunk);
1574   Объявляет — FMassEntityHandle* DyingEntityPtr = &Chunk.GetEntityArrayElementRef(EntityListOffsetWithinChunk, EntityRange.SubchunkStart);
1575   Вызывает OutEntitiesBeingMoved.Append(DyingEntityPtr, RangeLength)
1577   Объявляет — FMassArchetypeEntityCollection::FArchetypeEntityRange ResultSubChunk;
1578   Записывает в ResultSubChunk.ChunkIndex значение 0
1579   Записывает в ResultSubChunk.Length значение 0
1580   Объявляет — int32 NumberMoved = 0;
1582   Тело цикла — do
1584     Объявляет — const int32 IndexWithinChunk = EntityRange.SubchunkStart + NumberMoved;
1586     Если (bChangeSharedFragments == false)
1588       Записывает в ResultSubChunk значение NewArchetype.PrepareNextEntitiesSpanInternal(MakeArrayView(DyingEntityPtr + NumberMoved, RangeLength - NumberMoved) , Chunk.GetSharedFragmentValues(), ResultSubChunk.ChunkIndex)
1591     Иначе
1594       Объявляет — FMassArchetypeSharedFragmentValues NewSharedValues = FMassArchetypeSharedFragmentValues::CreateCombined(Chunk.GetSharedFragmentValues(), NewSharedElementComposition, SharedFragmentValuesToAdd);
1596       Записывает в ResultSubChunk значение NewArchetype.PrepareNextEntitiesSpanInternal(MakeArrayView(DyingEntityPtr + NumberMoved, RangeLength - NumberMoved) , NewSharedValues, ResultSubChunk.ChunkIndex)
1600     Объявляет — FMassArchetypeChunk& NewChunk = NewArchetype.Chunks[ResultSubChunk.ChunkIndex];
1601     Вызывает MoveFragmentsToAnotherArchetypeInternal(NewArchetype, NewChunk, ResultSubChunk.SubchunkStart, Chunk, IndexWithinChunk, ResultSubChunk.Length)
1603     Обновляет NumberMoved операцией += с ResultSubChunk.Length
1605     Если (OutNewRanges)
1608       Если (OutNewRanges->Num() && OutNewRanges->Last().IsAdjacentAfter(ResultSubChunk))
1610         Обновляет OutNewRanges->Last().Length операцией += с ResultSubChunk.Length
1612       Иначе
1614         Вызывает OutNewRanges->Add(ResultSubChunk)
1582   Условие продолжения — (NumberMoved < RangeLength)
1622 Вызывает UE_TRACE_MASS_ARCHETYPE_CREATED(NewArchetype)
1623 Вызывает UE_TRACE_MASS_ENTITIES_MOVED(TConstArrayView<FMassEntityHandle>(OutEntitiesBeingMoved).Mid(InitialOutEntitiesCount), NewArchetype) // Sorting the subchunks info so that subchunks of a given chunk are processed "from the back". Otherwise removing // a subchunk from the front of the chunk would inevitably invalidate following subchunks' information. // Note that we do this after already having added the entities to the new archetype to preserve the order of entities // as given by the input data. Subchunks.Sort([](const FMassArchetypeEntityCollection::FArchetypeEntityRange& A, const FMassArchetypeEntityCollection::FArchetypeEntityRange& B) { return A.ChunkIndex < B.ChunkIndex || (A.ChunkIndex == B.ChunkIndex && A.SubchunkStart > B.SubchunkStart); })
1634 Перебор — for (const FMassArchetypeEntityCollection::FArchetypeEntityRange& Subchunk : Subchunks)
1636   Вызывает BatchRemoveEntitiesInternal(Subchunk.ChunkIndex, Subchunk.SubchunkStart, Subchunk.Length)
1639 Цикл — for (int i = InitialOutEntitiesCount; i < OutEntitiesBeingMoved.Num(); ++i)
1641   Вызывает EntityMap.FindAndRemoveChecked(OutEntitiesBeingMoved[i].Index)
```

<a id="sym-1458495"></a>

## FMassArchetypeData::BatchMoveEntitiesToAnotherArchetype::__anon6fbe85260302

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1630 · function

```
FMassArchetypeData::BatchMoveEntitiesToAnotherArchetype::__anon6fbe85260302(const FMassArchetypeEntityCollection::FArchetypeEntityRange& A, const FMassArchetypeEntityCollection::FArchetypeEntityRange& B)
```

Лямбда AST · строки 1630–1632

```
1629 Захват лямбды — []
1631 Возвращает A.ChunkIndex < B.ChunkIndex || (A.ChunkIndex == B.ChunkIndex && A.SubchunkStart > B.SubchunkStart)
```

<a id="sym-1458496"></a>

## FMassArchetypeData::PrepareNextEntitiesSpanInternal

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1645 · function

```
FMassArchetypeEntityCollection::FArchetypeEntityRange FMassArchetypeData::PrepareNextEntitiesSpanInternal(TConstArrayView<FMassEntityHandle> Entities,const FMassArchetypeSharedFragmentValues & SharedFragmentValues,int32 StartingChunk)
```

AST · строки 1645–1705

```
1648 Вызывает checkf(SharedFragmentValues.IsSorted(), TEXT("Expecting shared fragment values to be previously sorted"))
1649 Вызывает checkfSlow(SharedFragmentValues.DoesMatchComposition(CompositionBitSet) , TEXT("Expecting values for every specified shared fragment in the archetype and only those"))
1652 Объявляет — int32 StartIndexWithinChunk = INDEX_NONE;
1653 Объявляет — int32 AbsoluteStartIndex = 0;
1655 Объявляет — FMassArchetypeChunk* DestinationChunk = nullptr;
1657 Объявляет — int32 ChunkIndex = StartingChunk;
1659 Цикл — for (; ChunkIndex < Chunks.Num(); ++ChunkIndex)
1661   Объявляет — FMassArchetypeChunk& Chunk = Chunks[ChunkIndex];
1662   Если (Chunk.GetNumInstances() < NumEntitiesPerChunk && Chunk.GetSharedFragmentValues().IsEquivalent(SharedFragmentValues))
1664     Записывает в StartIndexWithinChunk значение Chunk.GetNumInstances()
1665     Записывает в AbsoluteStartIndex значение ChunkIndex * NumEntitiesPerChunk + StartIndexWithinChunk
1667     Записывает в DestinationChunk значение &Chunk
1669     Если (StartIndexWithinChunk == 0)
1671       Вызывает Chunk.Recycle(ChunkFragmentsTemplate, SharedFragmentValues)
1673     Выходит из ближайшего цикла или switch — break;
1678 Если (DestinationChunk == nullptr)
1680   Записывает в ChunkIndex значение Chunks.Num()
1681   Записывает в AbsoluteStartIndex значение Chunks.Num() * NumEntitiesPerChunk
1682   Записывает в StartIndexWithinChunk значение 0
1684   Записывает в DestinationChunk значение &Chunks.Emplace_GetRef(GetChunkAllocSize(), ChunkFragmentsTemplate, SharedFragmentValues)
1687 Вызывает check(DestinationChunk)
1690 Объявляет — const int32 NumToAdd = FMath::Min(NumEntitiesPerChunk - StartIndexWithinChunk, Entities.Num());
1691 Вызывает check(NumToAdd)
1692 Вызывает DestinationChunk->AddMultipleInstances(NumToAdd)
1695 Объявляет — int32 AbsoluteIndex = AbsoluteStartIndex;
1696 Цикл — for (int32 i = 0; i < NumToAdd; ++i)
1698   Вызывает EntityMap.Add(Entities[i].Index, AbsoluteIndex++)
1701 Объявляет — FMassEntityHandle* FirstAddedEntity = &DestinationChunk->GetEntityArrayElementRef(EntityListOffsetWithinChunk, StartIndexWithinChunk);
1702 Вызывает FMemory::Memcpy(FirstAddedEntity, Entities.GetData(), sizeof(FMassEntityHandle) * NumToAdd)
1704 Возвращает FMassArchetypeEntityCollection::FArchetypeEntityRange(ChunkIndex, StartIndexWithinChunk, NumToAdd)
```

<a id="sym-1458497"></a>

## FMassArchetypeData::BatchRemoveEntitiesInternal

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1707 · function

```
void FMassArchetypeData::BatchRemoveEntitiesInternal(const int32 ChunkIndex,const int32 StartIndexWithinChunk,const int32 NumberToRemove)
```

AST · строки 1707–1757

```
1709 Если (UNLIKELY(NumberToRemove <= 0))
1711   Завершает вызов без значения
1714 Операция — ++EntityOrderVersion
1715 Операция — ++ArchetypeVersion
1717 Объявляет — FMassArchetypeChunk& Chunk = Chunks[ChunkIndex];
1719 Объявляет — const int32 NumberToMove = FMath::Min(Chunk.GetNumInstances() - (StartIndexWithinChunk + NumberToRemove), NumberToRemove);
1720 Вызывает checkf(NumberToMove >= 0, TEXT("Trying to move a negative number of elements indicates a problem with sub-chunk indicators, it's possibly out of date."))
1722 Если (NumberToMove > 0)
1724   Объявляет — FMassEntityHandle* DyingEntityPtr = &Chunk.GetEntityArrayElementRef(EntityListOffsetWithinChunk, StartIndexWithinChunk);
1726   Объявляет — const int32 SwapStartIndex = Chunk.GetNumInstances() - NumberToMove;
1727   Вызывает checkf((StartIndexWithinChunk + NumberToMove - 1) < SwapStartIndex, TEXT("Remove and Move ranges overlap"))
1729   Вызывает MoveFragmentsToNewLocationInternal({ Chunk.GetRawMemory(), StartIndexWithinChunk }, { Chunk.GetRawMemory(), SwapStartIndex }, NumberToMove)
1731   Если (Chunk.HasSparseElements())
1733     Объявляет — UE::Mass::FChunkSparseElements& SparseElements = Chunk.GetSparseElementsUnsafe();
1734     Объявляет — const bool bElementsPresentDirty = SparseElements.MoveElementsFrom(SparseElements, SwapStartIndex, StartIndexWithinChunk, NumberToMove);
1735     Обновляет bSparseElementsBitSetDirty операцией |= с bElementsPresentDirty
1739   Объявляет — const FMassEntityHandle* MovingEntityPtr = &Chunk.GetEntityArrayElementRef(EntityListOffsetWithinChunk, SwapStartIndex);
1740   Объявляет — int32 AbsoluteIndex = ChunkIndex * NumEntitiesPerChunk + StartIndexWithinChunk;
1742   Цикл — for (int i = 0; i < NumberToMove; ++i)
1744     Записывает в DyingEntityPtr[i] значение MovingEntityPtr[i]
1745     Записывает в EntityMap.FindChecked(MovingEntityPtr[i].Index) значение AbsoluteIndex++
1749 Вызывает Chunk.RemoveMultipleInstances(NumberToRemove)
1753 Цикл с условием — while ((Chunks.Num() > 0) && (Chunks.Last().GetNumInstances() == 0))
1755   Вызывает Chunks.RemoveAt(Chunks.Num() - 1, EAllowShrinking::No)
```

<a id="sym-1458498"></a>

## FMassArchetypeData::MoveFragmentsToAnotherArchetypeInternal

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1759 · function

```
void FMassArchetypeData::MoveFragmentsToAnotherArchetypeInternal(FMassArchetypeData & TargetArchetype,FMassArchetypeChunk & TargetChunk,const int32 NewIndexWithinChunk,FMassArchetypeChunk & SourceChunk,const int32 OriginalIndexWithinChunk,const int32 ElementsNum)
```

AST · строки 1759–1811

```
1762 Объявляет — FTransientChunkLocation Target(TargetChunk.GetRawMemory(), NewIndexWithinChunk);
1763 Объявляет — FTransientChunkLocation Source(SourceChunk.GetRawMemory(), OriginalIndexWithinChunk);
1765 Операция — ++TargetArchetype.ArchetypeVersion
1769 Перебор — for (const FMassArchetypeFragmentConfig& TargetFragmentConfig : TargetArchetype.FragmentConfigs)
1771   Объявляет — const int32* OldFragmentIndex = FragmentIndexMap.Find(TargetFragmentConfig.FragmentType);
1772   Объявляет — void* Dst = TargetFragmentConfig.GetFragmentData(Target.RawChunkMemory, Target.IndexWithinChunk);
1775   Если (OldFragmentIndex)
1777     Объявляет — const void* Src = FragmentConfigs[*OldFragmentIndex].GetFragmentData(Source.RawChunkMemory, Source.IndexWithinChunk);
1778     Вызывает FMemory::Memcpy(Dst, Src, TargetFragmentConfig.FragmentType->GetStructureSize() * ElementsNum)
1780   Иначе
1785     Вызывает TargetFragmentConfig.FragmentType->InitializeStruct(Dst, ElementsNum)
1790 Перебор — for (const FMassArchetypeFragmentConfig& FragmentConfig : FragmentConfigs)
1793   Объявляет — const int32* NewFragmentIndex = TargetArchetype.FragmentIndexMap.Find(FragmentConfig.FragmentType);
1794   Если (NewFragmentIndex == nullptr)
1796     Объявляет — void* DyingFragmentPtr = FragmentConfig.GetFragmentData(Source.RawChunkMemory, Source.IndexWithinChunk);
1797     Вызывает FragmentConfig.FragmentType->DestroyStruct(DyingFragmentPtr, ElementsNum)
1802 Если (SourceChunk.HasSparseElements())
1804   Объявляет — UE::Mass::FChunkSparseElements& SourceSparseElements = SourceChunk.GetSparseElements(NumEntitiesPerChunk);
1806   Объявляет — UE::Mass::FChunkSparseElements& TargetElements = TargetChunk.GetSparseElements(TargetArchetype.NumEntitiesPerChunk);
1807   Объявляет — const bool bElementsPresentDirty = TargetElements.MoveElementsFrom(SourceSparseElements, OriginalIndexWithinChunk, NewIndexWithinChunk, ElementsNum);
1808   Обновляет bSparseElementsBitSetDirty операцией |= с bElementsPresentDirty
1809   Обновляет TargetArchetype.bSparseElementsBitSetDirty операцией |= с bElementsPresentDirty
```

<a id="sym-1458499"></a>

## FMassArchetypeData::MoveFragmentsToNewLocationInternal

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1813 · function

```
void FMassArchetypeData::MoveFragmentsToNewLocationInternal(FMassArchetypeData::FTransientChunkLocation Target,const FMassArchetypeData::FTransientChunkLocation Source,const int32 NumberToMove)
```

AST · строки 1813–1822

```
1815 Перебор — for (const FMassArchetypeFragmentConfig& FragmentConfig : FragmentConfigs)
1817   Объявляет — void* TargetPtr = FragmentConfig.GetFragmentData(Target.RawChunkMemory, Target.IndexWithinChunk);
1818   Объявляет — const void* SourcePtr = FragmentConfig.GetFragmentData(Source.RawChunkMemory, Source.IndexWithinChunk);
1820   Вызывает FMemory::Memcpy(TargetPtr, SourcePtr, FragmentConfig.FragmentType->GetStructureSize() * NumberToMove)
```

<a id="sym-1458500"></a>

## FMassArchetypeData::BatchSetFragmentValues

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1824 · function

```
void FMassArchetypeData::BatchSetFragmentValues(TConstArrayView<FMassArchetypeEntityCollection::FArchetypeEntityRange> EntityCollection,const FMassGenericPayloadViewSlice & Payload)
```

AST · строки 1824–1866

```
1826 Объявляет — int32 EntitiesHandled = 0;
1828 Перебор — for (const FMassArchetypeEntityCollection::FArchetypeEntityRange EntityRange : EntityCollection)
1830   Объявляет — FMassArchetypeChunk& Chunk = Chunks[EntityRange.ChunkIndex];
1831   Объявляет — const int32 RangeLength = CalculateRangeLength(EntityRange, Chunk);
1833   Цикл — for (int i = 0; i < Payload.Num(); ++i)
1835     Объявляет — FStructArrayView FragmentPayload = Payload[i];
1836     Вызывает check(FragmentPayload.Num() - EntitiesHandled >= RangeLength)
1838     Объявляет — const UScriptStruct* FragmentType = FragmentPayload.GetScriptStruct();
1839     Вызывает check(FragmentType)
1841     Если (UE::Mass::IsSparse(FragmentType) == false)
1843       Объявляет — const int32 FragmentIndex = FragmentIndexMap.FindChecked(FragmentType);
1844       Объявляет — void* Dst = FragmentConfigs[FragmentIndex].GetFragmentData(Chunk.GetRawMemory(), EntityRange.SubchunkStart);
1845       Объявляет — void* Src = FragmentPayload.GetDataAt(EntitiesHandled);
1850       Вызывает FragmentType->MoveAssignScriptStruct(Dst, Src, RangeLength)
1852     Иначе
1854       Объявляет — UE::Mass::FChunkSparseElements& SparseElements = Chunk.GetSparseElements(NumEntitiesPerChunk);
1855       Обновляет bSparseElementsBitSetDirty операцией |= с SparseElements.BatchAdd(FragmentType, EntityRange.SubchunkStart, RangeLength)
1857       Объявляет — const FMassEntityHandle* EntitiesArray = Chunk.GetEntityArray(EntityListOffsetWithinChunk);
1858       Объявляет — TArrayView<const FMassEntityHandle> EntityHandlesView(&EntitiesArray[EntityRange.SubchunkStart], RangeLength);
1859       Объявляет — FStructArrayView FragmentPayloadSlice(*FragmentType, FragmentPayload.GetDataAt(EntitiesHandled), EntityHandlesView.Num());
1860       Вызывает SparseElementsStorage->BatchAddElementInstancesToEntities(EntityHandlesView, FragmentPayloadSlice)
1864   Обновляет EntitiesHandled операцией += с RangeLength
```

<a id="sym-1458501"></a>

## FMassArchetypeData::BatchAddSparseElementToEntities

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1868 · function

```
void FMassArchetypeData::BatchAddSparseElementToEntities(const FMassArchetypeEntityCollection & EntityCollection,TNotNull<const UScriptStruct * > ElementType)
```

AST · строки 1868–1890

```
1870 Вызывает checkf(UE::Mass::IsSparse(ElementType), TEXT("%s is not a sparse element type"), *ElementType->GetName())
1872 Объявляет — const bool bIsTag = UE::Mass::IsA<FMassTag>(ElementType);
1874 Объявляет — TArray<FMassArchetypeEntityCollection::FArchetypeEntityRange> Subchunks(EntityCollection.GetRanges());
1875 Перебор — for (const FMassArchetypeEntityCollection::FArchetypeEntityRange EntityRange : Subchunks)
1877   Объявляет — FMassArchetypeChunk& Chunk = Chunks[EntityRange.ChunkIndex];
1878   Объявляет — const int32 RangeLength = CalculateRangeLength(EntityRange, Chunk);
1880   Объявляет — UE::Mass::FChunkSparseElements& SparseElements = Chunk.GetSparseElements(NumEntitiesPerChunk);
1881   Обновляет bSparseElementsBitSetDirty операцией |= с SparseElements.BatchAdd(ElementType, EntityRange.SubchunkStart, RangeLength)
1883   Если (!bIsTag)
1885     Объявляет — const FMassEntityHandle* EntitiesArray = Chunk.GetEntityArray(EntityListOffsetWithinChunk);
1886     Объявляет — TArrayView<const FMassEntityHandle> EntityHandlesView(&EntitiesArray[EntityRange.SubchunkStart], RangeLength);
1887     Вызывает SparseElementsStorage->BatchAddElementToEntities(EntityHandlesView, ElementType)
```

<a id="sym-1458502"></a>

## FMassArchetypeData::BatchRemoveSparseElementFromEntities

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1892 · function

```
void FMassArchetypeData::BatchRemoveSparseElementFromEntities(const FMassArchetypeEntityCollection & EntityCollection,TNotNull<const UScriptStruct * > ElementType)
```

AST · строки 1892–1918

```
1894 Вызывает checkf(UE::Mass::IsSparse(ElementType), TEXT("%s is not a sparse element type"), *ElementType->GetName())
1896 Объявляет — const bool bIsTag = UE::Mass::IsA<FMassTag>(ElementType);
1898 Объявляет — TArray<FMassArchetypeEntityCollection::FArchetypeEntityRange> Subchunks(EntityCollection.GetRanges());
1899 Перебор — for (const FMassArchetypeEntityCollection::FArchetypeEntityRange EntityRange : Subchunks)
1901   Объявляет — FMassArchetypeChunk& Chunk = Chunks[EntityRange.ChunkIndex];
1902   Объявляет — const int32 RangeLength = CalculateRangeLength(EntityRange, Chunk);
1904   Объявляет — UE::Mass::FChunkSparseElements& SparseElements = Chunk.GetSparseElementsUnsafe();
1905   Если (SparseElements.IsEmpty() == false)
1907     Объявляет — const bool bElementsPresentDirty = SparseElements.BatchRemove(ElementType, EntityRange.SubchunkStart, RangeLength);
1908     Обновляет bSparseElementsBitSetDirty операцией |= с bElementsPresentDirty
1910     Если (!bIsTag)
1912       Объявляет — const FMassEntityHandle* EntitiesArray = Chunk.GetEntityArray(EntityListOffsetWithinChunk);
1913       Объявляет — TArrayView<const FMassEntityHandle> EntityHandlesView(&EntitiesArray[EntityRange.SubchunkStart], RangeLength);
1914       Вызывает SparseElementsStorage->BatchRemoveElementFromEntities(EntityHandlesView, ElementType)
```

<a id="sym-1458503"></a>

## FMassArchetypeData::IsEquivalent

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1920 · function

```
bool FMassArchetypeData::IsEquivalent(const FMassElementBitSet & OtherCompositionBitSet,const UE::Mass::FArchetypeGroups & OtherGroups) const
```

AST · строки 1920–1923

```
1922 Возвращает CompositionBitSet.IsEquivalent(OtherCompositionBitSet) && Groups == OtherGroups
```

<a id="sym-1458504"></a>

## FMassArchetypeHelper::DoesArchetypeMatchRequirements

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1928 · function

```
bool FMassArchetypeHelper::DoesArchetypeMatchRequirements(const FMassArchetypeData & Archetype,const FMassFragmentRequirements & Requirements)
```

AST · строки 1928–1931

```
1930 Возвращает DoesArchetypeMatchRequirements(Archetype.GetCompositionBitSet(), Requirements)
```

<a id="sym-1458505"></a>

## FMassArchetypeHelper::DoesArchetypeMatchRequirements

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1932 · function

```
bool FMassArchetypeHelper::DoesArchetypeMatchRequirements(const FMassArchetypeCompositionDescriptor & ArchetypeComposition,const FMassFragmentRequirements & Requirements)
```

Возвращает результат Requirements.DoesArchetypeMatchRequirements с аргументами ArchetypeComposition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1932–1935

```
1934 Возвращает Requirements.DoesArchetypeMatchRequirements(ArchetypeComposition)
```

<a id="sym-1458506"></a>

## FMassArchetypeHelper::DoesArchetypeMatchRequirements

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1937 · function

```
bool FMassArchetypeHelper::DoesArchetypeMatchRequirements(const FMassElementBitSet & ArchetypeCompositionBitSet,const FMassFragmentRequirements & Requirements)
```

AST · строки 1937–1940

```
1939 Возвращает DoesArchetypeMatchRequirements(FMassArchetypeCompositionDescriptor(ArchetypeCompositionBitSet), Requirements)
```

<a id="sym-1458507"></a>

## FMassArchetypeHelper::DoesArchetypeMatchRequirements

Source/Runtime/MassEntity/Private/MassArchetypeData.cpp, строка 1943 · function

```
bool FMassArchetypeHelper::DoesArchetypeMatchRequirements(const FMassArchetypeData & Archetype,const FMassFragmentRequirements & Requirements,const bool bBailOutOnFirstFail,FOutputDevice * OutputDevice)
```

AST · строки 1943–1960

```
1946 Если (DoesArchetypeMatchRequirements(Archetype.GetCompositionBitSet(), Requirements))
1949   Возвращает true
1952 Если (OutputDevice)
1955   Вызывает OutputDevice->Logf(TEXT("%s") , *FMassDebugger::GetArchetypeRequirementCompatibilityDescription(Requirements, FMassArchetypeCompositionDescriptor(Archetype.GetCompositionBitSet())))
1959 Возвращает false
```

<a id="sym-1458508"></a>

## GetTypeHash

Source/Runtime/MassEntity/Private/MassArchetypeTypes.cpp, строка 13 · function

```
uint32 GetTypeHash(const FMassArchetypeHandle & Instance)
```

AST · строки 13–16

```
15 Возвращает GetTypeHash(Instance.DataPtr.Get())
```

<a id="sym-1458509"></a>

## FMassArchetypeHandle::GetCompositionBitSetChecked

Source/Runtime/MassEntity/Private/MassArchetypeTypes.cpp, строка 18 · function

```
const FMassElementBitSet & FMassArchetypeHandle::GetCompositionBitSetChecked() const
```

Границы Ctags · строки 18–22

```
20 Вызывает check(DataPtr)
21 Возвращает DataPtr.Get()->GetCompositionBitSet()
```

<a id="sym-1458510"></a>

## FMassArchetypeVersionedHandle::FMassArchetypeVersionedHandle

Source/Runtime/MassEntity/Private/MassArchetypeTypes.cpp, строка 27 · function

```
FMassArchetypeVersionedHandle::FMassArchetypeVersionedHandle(const FMassArchetypeHandle & InHandle)
```

AST · строки 27–31

```
28 Инициализирует — : ArchetypeHandle(InHandle) , HandleVersion(ArchetypeHandle.IsValid() ? ArchetypeHandle.DataPtr->GetEntityOrderVersion() : 0)
30 Пустое тело функции.
```

<a id="sym-1458511"></a>

## FMassArchetypeVersionedHandle::FMassArchetypeVersionedHandle

Source/Runtime/MassEntity/Private/MassArchetypeTypes.cpp, строка 33 · function

```
FMassArchetypeVersionedHandle::FMassArchetypeVersionedHandle(FMassArchetypeHandle && InHandle)
```

AST · строки 33–37

```
34 Инициализирует — : ArchetypeHandle(Forward<FMassArchetypeHandle>(InHandle)) , HandleVersion(ArchetypeHandle.IsValid() ? ArchetypeHandle.DataPtr->GetEntityOrderVersion() : 0)
36 Пустое тело функции.
```

<a id="sym-1458512"></a>

## FMassArchetypeVersionedHandle::IsUpToDate

Source/Runtime/MassEntity/Private/MassArchetypeTypes.cpp, строка 39 · function

```
bool FMassArchetypeVersionedHandle::IsUpToDate() const
```

AST · строки 39–42

```
41 Возвращает ArchetypeHandle.IsValid() && (ArchetypeHandle.DataPtr->GetEntityOrderVersion() == HandleVersion)
```

<a id="sym-1458513"></a>

## FMassArchetypeEntityCollection::CreateRangeForEntity

Source/Runtime/MassEntity/Private/MassArchetypeTypes.cpp, строка 47 · function

```
FMassArchetypeEntityCollection::FArchetypeEntityRange FMassArchetypeEntityCollection::CreateRangeForEntity(const FMassArchetypeHandle & InArchetype,const FMassEntityHandle EntityHandle)
```

Границы Ctags · строки 47–63

```
49 Если (const FMassArchetypeData* ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandle(InArchetype))
51   Объявляет — const int32* TrueIndexPtr = ArchetypeData->GetInternalIndexForEntity(EntityHandle.Index);
52   Вызывает check(TrueIndexPtr)
53   Объявляет — const int32 TrueIndex = *TrueIndexPtr;
54   Вызывает checkf(TrueIndex >= 0, TEXT("Negative values are unexpected here"))
56   Объявляет — const int32 NumEntitiesPerChunk = ArchetypeData->GetNumEntitiesPerChunk();
57   Объявляет — const int32 ChunkIndex = TrueIndex / NumEntitiesPerChunk;
58   Объявляет — const int32 SubchunkStart = TrueIndex - (NumEntitiesPerChunk * ChunkIndex);
59   Возвращает FArchetypeEntityRange(ChunkIndex, SubchunkStart, 1)
62 Возвращает FArchetypeEntityRange(0, EntityHandle.Index, 1)
```

<a id="sym-1458514"></a>

## FMassArchetypeEntityCollection::FMassArchetypeEntityCollection

Source/Runtime/MassEntity/Private/MassArchetypeTypes.cpp, строка 65 · function

```
FMassArchetypeEntityCollection::FMassArchetypeEntityCollection(const FMassArchetypeHandle & InArchetype,TConstArrayView<FMassEntityHandle> InEntities,EDuplicatesHandling DuplicatesHandling)
```

AST · строки 65–153

```
66 Инициализирует — : Archetype(InArchetype)
68 Если (InEntities.Num() <= 0)
70   Завершает вызов без значения
72 Если (InEntities.Num() == 1)
74   Вызывает Ranges.Add(CreateRangeForEntity(InArchetype, InEntities[0]))
75   Завершает вызов без значения
78 Объявляет — const FMassArchetypeData* ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandle(InArchetype);
81 Объявляет — TArray<int32> TrueIndices;
82 Вызывает TrueIndices.AddUninitialized(InEntities.Num())
83 Объявляет — int32 NumValidEntities = 0;
84 Если (ArchetypeData)
86   Перебор — for (const FMassEntityHandle& Entity : InEntities)
88     Если (Entity.IsValid())
90       Если (const int32* TrueIndex = ArchetypeData->GetInternalIndexForEntity(Entity.Index))
92         Записывает в TrueIndices[NumValidEntities++] значение *TrueIndex
97 Иначе
102   Перебор — for (const FMassEntityHandle& Entity : InEntities)
104     Если (Entity.IsValid())
106       Записывает в TrueIndices[NumValidEntities++] значение Entity.Index
111 Вызывает TrueIndices.SetNum(NumValidEntities, EAllowShrinking::No)
112 Вызывает TrueIndices.Sort()
114 Ветка препроцессора — #if DO_GUARD_SLOW
115   Если (DuplicatesHandling == NoDuplicates)
118     Объявляет — int32 PrevIndex = TrueIndices[0];
119     Цикл — for (int j = 1; j < TrueIndices.Num(); ++j)
121       Вызывает checkf(TrueIndices[j] != PrevIndex, TEXT("InEntities contains duplicate while DuplicatesHandling is set to NoDuplicates"))
122       Если (TrueIndices[j] == PrevIndex)
125         Записывает в DuplicatesHandling значение FoldDuplicates
126         Выходит из ближайшего цикла или switch — break;
128       Записывает в PrevIndex значение TrueIndices[j]
133 Если (DuplicatesHandling == FoldDuplicates)
135   Объявляет — int32 PrevIndex = TrueIndices[0];
136   Цикл — for (int j = 1; j < TrueIndices.Num(); ++j)
138     Если (TrueIndices[j] == PrevIndex)
140       Объявляет — const int32 Num = TrueIndices.Num();
141       Объявляет — int Skip = 0;
142       Цикл с условием — while ((j + ++Skip) < Num && TrueIndices[j + Skip] == PrevIndex)
142         Операция — ;
144       Вызывает TrueIndices.RemoveAt(j, Skip, EAllowShrinking::No)
145       Операция — --j
146       Переходит к следующей итерации — continue;
148     Записывает в PrevIndex значение TrueIndices[j]
152 Вызывает BuildEntityRanges(MakeStridedView<const int32>(TrueIndices))
```

<a id="sym-1458515"></a>

## FMassArchetypeEntityCollection::FMassArchetypeEntityCollection

Source/Runtime/MassEntity/Private/MassArchetypeTypes.cpp, строка 155 · function

```
FMassArchetypeEntityCollection::FMassArchetypeEntityCollection(const FMassArchetypeHandle & InArchetype,const FMassEntityHandle EntityHandle)
```

AST · строки 155–159

```
156 Инициализирует — : Ranges({CreateRangeForEntity(InArchetype, EntityHandle)}) , Archetype(InArchetype)
158 Пустое тело функции.
```

<a id="sym-1458516"></a>

## FMassArchetypeEntityCollection::FMassArchetypeEntityCollection

Source/Runtime/MassEntity/Private/MassArchetypeTypes.cpp, строка 161 · function

```
FMassArchetypeEntityCollection::FMassArchetypeEntityCollection(FMassArchetypeHandle && InArchetype,const FMassEntityHandle EntityHandle)
```

AST · строки 161–165

```
162 Инициализирует — : Ranges({CreateRangeForEntity(InArchetype, EntityHandle)}) , Archetype(MoveTemp(InArchetype))
164 Пустое тело функции.
```

<a id="sym-1458517"></a>

## FMassArchetypeEntityCollection::BuildEntityRanges

Source/Runtime/MassEntity/Private/MassArchetypeTypes.cpp, строка 167 · function

```
void FMassArchetypeEntityCollection::BuildEntityRanges(TStridedView<const int32> TrueIndices)
```

AST · строки 167–200

```
169 Вызывает checkf(Ranges.Num() == 0, TEXT("Calling %s is valid only for initial configuration"), ANSI_TO_TCHAR(__FUNCTION__))
171 Объявляет — const FMassArchetypeData* ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandle(Archetype);
172 Объявляет — const int32 NumEntitiesPerChunk = ArchetypeData ? ArchetypeData->GetNumEntitiesPerChunk() : MAX_int32;
176 Объявляет — int32 ChunkEnd = INDEX_NONE;
177 Объявляет — FArchetypeEntityRange DummyChunk;
178 Объявляет — FArchetypeEntityRange* SubChunkPtr = &DummyChunk;
179 Объявляет — int32 SubchunkLen = 0;
180 Объявляет — int32 PrevAbsoluteIndex = INDEX_NONE;
181 Перебор — for (const int32 Index : TrueIndices)
184   Если (Index >= ChunkEnd || Index != (PrevAbsoluteIndex + 1))
186     Записывает в SubChunkPtr->Length значение SubchunkLen
188     Объявляет — const int32 ChunkIndex = Index / NumEntitiesPerChunk;
189     Записывает в ChunkEnd значение (ChunkIndex + 1) * NumEntitiesPerChunk
190     Записывает в SubchunkLen значение 0
192     Объявляет — const int32 SubchunkStart = Index - (NumEntitiesPerChunk * ChunkIndex);
193     Записывает в SubChunkPtr значение &Ranges.Add_GetRef(FArchetypeEntityRange(ChunkIndex, SubchunkStart))
195   Операция — ++SubchunkLen
196   Записывает в PrevAbsoluteIndex значение Index
199 Записывает в SubChunkPtr->Length значение SubchunkLen
```

<a id="sym-1458518"></a>

## FMassArchetypeEntityCollection::FMassArchetypeEntityCollection

Source/Runtime/MassEntity/Private/MassArchetypeTypes.cpp, строка 202 · function

```
FMassArchetypeEntityCollection::FMassArchetypeEntityCollection(const FMassArchetypeHandle & InArchetypeHandle,const EInitializationType Initialization)
```

AST · строки 202–210

```
203 Инициализирует — : Archetype(InArchetypeHandle)
205 Если (Initialization == EInitializationType::GatherAll)
207   Вызывает check(InArchetypeHandle.IsValid())
208   Вызывает GatherChunksFromArchetype()
```

<a id="sym-1458519"></a>

## FMassArchetypeEntityCollection::FMassArchetypeEntityCollection

Source/Runtime/MassEntity/Private/MassArchetypeTypes.cpp, строка 212 · function

```
FMassArchetypeEntityCollection::FMassArchetypeEntityCollection(TSharedPtr<FMassArchetypeData> & InArchetype,const EInitializationType Initialization)
```

AST · строки 212–220

```
213 Инициализирует — : Archetype(FMassArchetypeHelper::ArchetypeHandleFromData(InArchetype))
215 Если (Initialization == EInitializationType::GatherAll)
217   Вызывает check(InArchetype.IsValid())
218   Вызывает GatherChunksFromArchetype()
```

<a id="sym-1458520"></a>

## FMassArchetypeEntityCollection::GatherChunksFromArchetype

Source/Runtime/MassEntity/Private/MassArchetypeTypes.cpp, строка 222 · function

```
void FMassArchetypeEntityCollection::GatherChunksFromArchetype()
```

AST · строки 222–233

```
224 Если (const FMassArchetypeData* ArchetypePtr = FMassArchetypeHelper::ArchetypeDataFromHandle(Archetype))
226   Объявляет — const int32 ChunkCount = ArchetypePtr->GetChunkCount();
227   Вызывает Ranges.Reset(ChunkCount)
228   Цикл — for (int32 i = 0; i < ChunkCount; ++i)
230     Вызывает Ranges.Add(FArchetypeEntityRange(i))
```

<a id="sym-1458521"></a>

## FMassArchetypeEntityCollection::IsSame

Source/Runtime/MassEntity/Private/MassArchetypeTypes.cpp, строка 235 · function

```
bool FMassArchetypeEntityCollection::IsSame(const FMassArchetypeEntityCollection & Other) const
```

AST · строки 235–250

```
237 Если (Archetype != Other.Archetype || Ranges.Num() != Other.Ranges.Num())
239   Возвращает false
242 Цикл — for (int i = 0; i < Ranges.Num(); ++i)
244   Если (Ranges[i] != Other.Ranges[i])
246     Возвращает false
249 Возвращает true
```

<a id="sym-1458522"></a>

## FMassArchetypeEntityCollection::ExportEntityHandles

Source/Runtime/MassEntity/Private/MassArchetypeTypes.cpp, строка 252 · function

```
bool FMassArchetypeEntityCollection::ExportEntityHandles(TArray<FMassEntityHandle> & InOutHandles) const
```

AST с фрагментами · строки 252–270

```
254 Если (Ranges.IsEmpty())
256   Возвращает false
259 Объявляет — const int32 InOutHandlesStartingNum = InOutHandles.Num();
260 Объявляет — const FMassArchetypeData* ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandle(Archetype);
261 Если (testableEnsureMsgf(ArchetypeData, TEXT("This operation is supported only for collections containing created entities (i.e. not 'reserved'")))
263   Фрагмент с неоднозначным синтаксисом — testableCheckfReturn(IsUpToDate(), return false, TEXT(
263   Операция — "The entity collection is out of date. Unable to reliably generate handle list."
265   Вызывает ArchetypeData->ExportEntityHandles(Ranges, InOutHandles)
266   Вызывает ensureMsgf(InOutHandlesStartingNum != InOutHandles.Num(), TEXT("Exporting non-empty ranges resulted in no entity handles"))
269 Возвращает InOutHandlesStartingNum != InOutHandles.Num()
```

<a id="sym-1458523"></a>

## FMassArchetypeEntityCollection::DoesContainOverlappingRanges

Source/Runtime/MassEntity/Private/MassArchetypeTypes.cpp, строка 272 · function

```
bool FMassArchetypeEntityCollection::DoesContainOverlappingRanges(FConstEntityRangeArrayView Ranges)
```

AST · строки 272–282

```
274 Цикл — for (int RangeIndex = 1; RangeIndex < Ranges.Num(); ++RangeIndex)
276   Если (Ranges[RangeIndex-1].IsOverlapping(Ranges[RangeIndex]))
278     Возвращает true
281 Возвращает false
```

<a id="sym-1458524"></a>

## FMassArchetypeEntityCollection::DebugCountEntities

Source/Runtime/MassEntity/Private/MassArchetypeTypes.cpp, строка 285 · function

```
int32 FMassArchetypeEntityCollection::DebugCountEntities() const
```

AST · строки 285–306

```
287 Объявляет — int32 EntitiesCount = 0;
289 Если (const FMassArchetypeData* ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandle(Archetype))
291   Перебор — for (const FArchetypeEntityRange& Range : Ranges)
293     Обновляет EntitiesCount операцией += с ArchetypeData->CalculateRangeLength(Range)
296 Иначе
298   Перебор — for (const FArchetypeEntityRange& Range : Ranges)
300     Вызывает ensureAlwaysMsgf(Range.Length > 0, TEXT("Empty range length in archetype-less collection is unexpected. There's no way to determine what it means"))
301     Обновляет EntitiesCount операцией += с Range.Length
305 Возвращает EntitiesCount
```

<a id="sym-1458525"></a>

## FMassArchetypeEntityCollectionWithPayload::CreateEntityRangesWithPayload

Source/Runtime/MassEntity/Private/MassArchetypeTypes.cpp, строка 312 · function

```
void FMassArchetypeEntityCollectionWithPayload::CreateEntityRangesWithPayload(const FMassEntityManager & EntityManager,const TConstArrayView<FMassEntityHandle> Entities,const FMassArchetypeEntityCollection::EDuplicatesHandling DuplicatesHandling,FMassGenericPayloadView Payload,TArray<FMassArchetypeEntityCollectionWithPayload> & OutEntityCollections)
```

AST · строки 312–476

```
316 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("Mass_CreateEntityRangesWithPayload")
318 Вызывает check(Payload.Num() > 0)
319 Перебор — for (const FStructArrayView& Element : Payload.Content)
321   Вызывает check(Entities.Num() == Element.Num())
324 Операция — struct FEntityInArchetype { int32 ArchetypeIndex = INDEX_NONE; int32 TrueIndex = INDEX_NONE; bool operator==(const FEntityInArchetype& Other) const { return ArchetypeIndex == Other.ArchetypeIndex && TrueIndex == Other.TrueIndex; } /** @return whether A should come before B in an ordered collection */ static bool Compare(const FEntityInArchetype& A, const FEntityInArchetype& B) { // using "greater" to ensure INDEX_NONE archetypes end up at the end of the collection return A.ArchetypeIndex > B.ArchetypeIndex || (A.ArchetypeIndex == B.ArchetypeIndex && A.TrueIndex < B.TrueIndex); } }
342 Объявляет — TArray<FEntityInArchetype> EntityData;
343 Вызывает EntityData.AddUninitialized(Entities.Num())
345 Операция — struct FArchetypeInfo { // @todo using a handle here is temporary. Once ArchetypeHandle switches to using an index we'll use that instead FMassArchetypeHandle Archetype; int32 Count = 0; bool operator==(const FMassArchetypeHandle& InArchetype) const { return Archetype == InArchetype; } bool operator==(const FArchetypeInfo& Other) const { return Archetype == Other.Archetype; } }
360 Объявляет — TArray<FArchetypeInfo> Archetypes;
362 Цикл — for (int32 i = 0; i < Entities.Num(); ++i)
364   Объявляет — const FMassEntityHandle& Entity = Entities[i];
365   Если (EntityManager.IsEntityValid(Entity))
368     Объявляет — const FMassArchetypeHandle ArchetypeHandle = EntityManager.GetArchetypeForEntityUnsafe(Entity);
369     Объявляет — const FMassArchetypeData* ArchetypePtr = FMassArchetypeHelper::ArchetypeDataFromHandle(ArchetypeHandle);
372     Объявляет — int32 ArchetypeIndex = INDEX_NONE;
374     Если (Archetypes.Find(FArchetypeInfo{ ArchetypeHandle, 0 }, ArchetypeIndex) == false)
376       Записывает в ArchetypeIndex значение Archetypes.Add({ ArchetypeHandle, 0 })
378     Операция — ++Archetypes[ArchetypeIndex].Count
379     Записывает в EntityData[i] значение { ArchetypeIndex, ArchetypePtr ? ArchetypePtr->GetInternalIndexForEntityChecked(Entity.Index) : Entity.Index }
381   Иначе
387     Записывает в EntityData[i] значение FEntityInArchetype()
388     Вызывает UE_LOGF(LogMass, Warning, "%s: Invalid entity handle passed in. Ignoring it, but check your code to make sure you don't mix synchronous entity-mutating Mass API function calls with Mass commands" , __FUNCTION__)
397 Объявляет — bool bDuplicatesFound = false;
398 Вызывает UE::Mass::Utils::AbstractSort(Entities.Num(), [&EntityData, &bDuplicatesFound](const int32 LHS, const int32 RHS) { bDuplicatesFound = bDuplicatesFound || (EntityData[LHS] == EntityData[RHS]); return FEntityInArchetype::Compare(EntityData[LHS], EntityData[RHS]); } , [&EntityData, &Payload](const int32 A, const int32 B) { ::Swap(EntityData[A], EntityData[B]); Payload.Swap(A, B); })
408 Вызывает ensureMsgf(bDuplicatesFound == false || (DuplicatesHandling != FMassArchetypeEntityCollection::NoDuplicates) , TEXT("Caller declared lack of duplicates in the input data, but duplicates have been found"))
411 Ветка препроцессора — #if !UE_BUILD_SHIPPING
414   Если (!bDuplicatesFound && (DuplicatesHandling == FMassArchetypeEntityCollection::FoldDuplicates))
416     Цикл — for (int32 EntryIndex = 0; EntryIndex < EntityData.Num() - 1; ++EntryIndex)
418       Вызывает checkf(EntityData[EntryIndex] != EntityData[EntryIndex + 1], TEXT("Assumption regarding comparison between identical elements while sorting is wrong!"))
423 Если (bDuplicatesFound && (DuplicatesHandling == FMassArchetypeEntityCollection::FoldDuplicates))
430   Цикл — for (int32 EntryIndex = 0; EntryIndex < EntityData.Num() - 1; ++EntryIndex)
432     Объявляет — FEntityInArchetype& Entry = EntityData[EntryIndex];
433     Если (Entry.ArchetypeIndex == INDEX_NONE)
437       Выходит из ближайшего цикла или switch — break;
439     Иначе
439       Если (Entry != EntityData[EntryIndex + 1])
441         Переходит к следующей итерации — continue;
444     Объявляет — int32 DuplicateIndex = EntryIndex + 1;
445     Цикл с условием — while (DuplicateIndex + 1 < EntityData.Num() && Entry == EntityData[DuplicateIndex + 1])
447       Операция — ++DuplicateIndex
448     Операция — ;
450     Объявляет — const int32 NumDuplicates = DuplicateIndex - EntryIndex;
452     Вызывает EntityData.RemoveAt(EntryIndex + 1, NumDuplicates, EAllowShrinking::No)
453     Вызывает Payload.SwapElementsToEnd(EntryIndex + 1, NumDuplicates)
456     Обновляет Archetypes[Entry.ArchetypeIndex].Count операцией -= с NumDuplicates
460 Объявляет — int32 ProcessedEntitiesCount = 0;
462 Цикл — for (int32 ArchetypeIndex = Archetypes.Num() - 1; ArchetypeIndex >= 0; --ArchetypeIndex)
464   Объявляет — FArchetypeInfo& ArchetypeInfo = Archetypes[ArchetypeIndex];
465   Объявляет — TArrayView<FEntityInArchetype> EntityDataSubset = MakeArrayView(&EntityData[ProcessedEntitiesCount], ArchetypeInfo.Count);
466   Вызывает ensure(EntityDataSubset[0].ArchetypeIndex == ArchetypeIndex)
467   Вызывает ensure(EntityDataSubset.Last().ArchetypeIndex == ArchetypeIndex)
468   Объявляет — TStridedView<int32> TrueIndices = MakeStridedView(EntityDataSubset, &FEntityInArchetype::TrueIndex);
470   Объявляет — FMassGenericPayloadViewSlice PayloadSubView(Payload, ProcessedEntitiesCount, ArchetypeInfo.Count);
472   Вызывает OutEntityCollections.Add(FMassArchetypeEntityCollectionWithPayload(ArchetypeInfo.Archetype, TrueIndices, MoveTemp(PayloadSubView)))
474   Обновляет ProcessedEntitiesCount операцией += с ArchetypeInfo.Count
```

<a id="sym-1458526"></a>

## FMassArchetypeEntityCollectionWithPayload::CreateEntityRangesWithPayload::FEntityInArchetype::operator ==

Source/Runtime/MassEntity/Private/MassArchetypeTypes.cpp, строка 329 · function

```
bool FMassArchetypeEntityCollectionWithPayload::CreateEntityRangesWithPayload::FEntityInArchetype::operator ==(const FEntityInArchetype & Other) const
```

AST · строки 329–332

```
331 Возвращает ArchetypeIndex == Other.ArchetypeIndex && TrueIndex == Other.TrueIndex
```

<a id="sym-1458527"></a>

## FMassArchetypeEntityCollectionWithPayload::CreateEntityRangesWithPayload::FEntityInArchetype::Compare

Source/Runtime/MassEntity/Private/MassArchetypeTypes.cpp, строка 335 · function

```
bool FMassArchetypeEntityCollectionWithPayload::CreateEntityRangesWithPayload::FEntityInArchetype::Compare(const FEntityInArchetype & A,const FEntityInArchetype & B)
```

AST · строки 335–339

```
338 Возвращает A.ArchetypeIndex > B.ArchetypeIndex || (A.ArchetypeIndex == B.ArchetypeIndex && A.TrueIndex < B.TrueIndex)
```

<a id="sym-1458528"></a>

## FMassArchetypeEntityCollectionWithPayload::CreateEntityRangesWithPayload::FArchetypeInfo::operator ==

Source/Runtime/MassEntity/Private/MassArchetypeTypes.cpp, строка 351 · function

```
bool FMassArchetypeEntityCollectionWithPayload::CreateEntityRangesWithPayload::FArchetypeInfo::operator ==(const FMassArchetypeHandle & InArchetype) const
```

Результат определяет оператор == для левого операнда Archetype и правого операнда InArchetype.

AST · строки 351–354

```
353 Возвращает Archetype == InArchetype
```

<a id="sym-1458529"></a>

## FMassArchetypeEntityCollectionWithPayload::CreateEntityRangesWithPayload::FArchetypeInfo::operator ==

Source/Runtime/MassEntity/Private/MassArchetypeTypes.cpp, строка 355 · function

```
bool FMassArchetypeEntityCollectionWithPayload::CreateEntityRangesWithPayload::FArchetypeInfo::operator ==(const FArchetypeInfo & Other) const
```

Результат определяет оператор == для левого операнда Archetype и правого операнда Other.Archetype.

AST · строки 355–358

```
357 Возвращает Archetype == Other.Archetype
```

<a id="sym-1458530"></a>

## FMassArchetypeEntityCollectionWithPayload::CreateEntityRangesWithPayload::__anonafb132610102

Source/Runtime/MassEntity/Private/MassArchetypeTypes.cpp, строка 399 · function

```
FMassArchetypeEntityCollectionWithPayload::CreateEntityRangesWithPayload::__anonafb132610102(const int32 LHS, const int32 RHS)
```

Лямбда AST · строки 399–402

```
398 Захват лямбды — [&EntityData, &bDuplicatesFound]
400 Записывает в bDuplicatesFound значение bDuplicatesFound || (EntityData[LHS] == EntityData[RHS])
401 Возвращает FEntityInArchetype::Compare(EntityData[LHS], EntityData[RHS])
```

<a id="sym-1458531"></a>

## FMassArchetypeEntityCollectionWithPayload::CreateEntityRangesWithPayload::__anonafb132610202

Source/Runtime/MassEntity/Private/MassArchetypeTypes.cpp, строка 404 · function

```
FMassArchetypeEntityCollectionWithPayload::CreateEntityRangesWithPayload::__anonafb132610202(const int32 A, const int32 B)
```

Лямбда AST · строки 404–407

```
403 Захват лямбды — [&EntityData, &Payload]
405 Вызывает ::Swap(EntityData[A], EntityData[B])
406 Вызывает Payload.Swap(A, B)
```

<a id="sym-1458532"></a>

## FMassArchetypeEntityCollectionWithPayload::FMassArchetypeEntityCollectionWithPayload

Source/Runtime/MassEntity/Private/MassArchetypeTypes.cpp, строка 478 · function

```
FMassArchetypeEntityCollectionWithPayload::FMassArchetypeEntityCollectionWithPayload(const FMassArchetypeHandle & InArchetype,TStridedView<const int32> TrueIndices,FMassGenericPayloadViewSlice && InPayloadSlice)
```

AST · строки 478–483

```
479 Инициализирует — : Entities(InArchetype, FMassArchetypeEntityCollection::DoNothing) , PayloadSlice(InPayloadSlice)
482 Вызывает Entities.BuildEntityRanges(TrueIndices)
```

<a id="sym-1458533"></a>

## FMassEntityInChunkDataHandle::IsValid

Source/Runtime/MassEntity/Private/MassArchetypeTypes.cpp, строка 488 · function

```
bool FMassEntityInChunkDataHandle::IsValid(const FMassArchetypeData * ArchetypeData) const
```

AST · строки 488–492

```
490 Возвращает ArchetypeData != nullptr && ArchetypeData->IsValidHandle(*this)
```

<a id="sym-1458534"></a>

## FMassEntityInChunkDataHandle::IsValid

Source/Runtime/MassEntity/Private/MassArchetypeTypes.cpp, строка 494 · function

```
bool FMassEntityInChunkDataHandle::IsValid(const FMassArchetypeHandle & ArchetypeHandle) const
```

AST · строки 494–497

```
496 Возвращает IsValid(FMassArchetypeHelper::ArchetypeDataFromHandle(ArchetypeHandle))
```

<a id="sym-1458535"></a>

## UE::Mass::__anon0e22e24b0102

Source/Runtime/MassEntity/Private/MassBitSetRegistry.cpp, строка 11 · function

```
UE::Mass::__anon0e22e24b0102(const UStruct* Struct)
```

Лямбда AST · строки 11–13

```
10 Захват лямбды — []
12 Возвращает UE::Mass::IsA<FMassFragment>(Struct)
```

<a id="sym-1458536"></a>

## UE::Mass::FFragmentBitRegistry::TBitTypeRegistry

Source/Runtime/MassEntity/Private/MassBitSetRegistry.cpp, строка 8 · function

```
UE::Mass::FFragmentBitRegistry::TBitTypeRegistry()
```

AST · строки 8–15

```
9 Инициализирует — : StructTracker(FMassFragment::StaticStruct() , [](const UStruct* Struct) { return UE::Mass::IsA<FMassFragment>(Struct); })
14 Пустое тело функции.
```

<a id="sym-1458537"></a>

## UE::Mass::__anon0e22e24b0202

Source/Runtime/MassEntity/Private/MassBitSetRegistry.cpp, строка 21 · function

```
UE::Mass::__anon0e22e24b0202(const UStruct* Struct)
```

Лямбда AST · строки 21–23

```
20 Захват лямбды — []
22 Возвращает UE::Mass::IsA<FMassTag>(Struct)
```

<a id="sym-1458538"></a>

## UE::Mass::FTagBitRegistry::TBitTypeRegistry

Source/Runtime/MassEntity/Private/MassBitSetRegistry.cpp, строка 18 · function

```
UE::Mass::FTagBitRegistry::TBitTypeRegistry()
```

AST · строки 18–25

```
19 Инициализирует — : StructTracker(FMassTag::StaticStruct() , [](const UStruct* Struct) { return UE::Mass::IsA<FMassTag>(Struct); })
24 Пустое тело функции.
```

<a id="sym-1458539"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/MassEntity/Private/MassCommandBuffer.cpp, строка 12 · prototype

```
CSV_DEFINE_CATEGORY(MassEntities,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1458540"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/MassEntity/Private/MassCommandBuffer.cpp, строка 13 · prototype

```
CSV_DEFINE_CATEGORY(MassEntitiesCounters,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1458541"></a>

## UE::Mass::Command::GetCommandStatNames

Source/Runtime/MassEntity/Private/MassCommandBuffer.cpp, строка 46 · function

```
void UE::Mass::Command::GetCommandStatNames(FMassBatchedCommand & Command,FString * & OutName,FAnsiString * & OutANSIName)
```

AST · строки 46–65

```
48 Записывает в OutANSIName значение &DefaultANSIBatchedName
49 Записывает в OutName значение &DefaultBatchedName
50 Если (!bEnableDetailedStats)
52   Завершает вызов без значения
55 Объявляет — const FName CommandFName = Command.GetFName();
57 Объявляет — TPair<FString, FAnsiString>& Names = CommandBatchedFNames.FindOrAdd(CommandFName);
58 Записывает в OutName значение &Names.Get<FString>()
59 Записывает в OutANSIName значение &Names.Get<FAnsiString>()
60 Если (OutName->IsEmpty())
62   Записывает в *OutName значение CommandFName.ToString()
63   Записывает в *OutANSIName значение **OutName
```

<a id="sym-1458542"></a>

## FMassCommandBuffer::FMassCommandBuffer

Source/Runtime/MassEntity/Private/MassCommandBuffer.cpp, строка 77 · function

```
FMassCommandBuffer::FMassCommandBuffer()
```

AST · строки 77–80

```
78 Инициализирует — : OwnerThreadId(FPlatformTLS::GetCurrentThreadId())
79 Пустое тело функции.
```

<a id="sym-1458543"></a>

## FMassCommandBuffer::~FMassCommandBuffer

Source/Runtime/MassEntity/Private/MassCommandBuffer.cpp, строка 82 · function

```
FMassCommandBuffer::~FMassCommandBuffer()
```

AST · строки 82–87

```
84 Вызывает ensureMsgf(HasPendingCommands() == false, TEXT("Destroying FMassCommandBuffer while there are still unprocessed commands. These operations will never be performed now."))
86 Вызывает CleanUp()
```

<a id="sym-1458544"></a>

## FMassCommandBuffer::ForceUpdateCurrentThreadID

Source/Runtime/MassEntity/Private/MassCommandBuffer.cpp, строка 89 · function

```
void FMassCommandBuffer::ForceUpdateCurrentThreadID()
```

AST · строки 89–92

```
91 Записывает в OwnerThreadId значение FPlatformTLS::GetCurrentThreadId()
```

<a id="sym-1458545"></a>

## FMassCommandBuffer::Flush

Source/Runtime/MassEntity/Private/MassCommandBuffer.cpp, строка 94 · function

```
bool FMassCommandBuffer::Flush(FMassEntityManager & EntityManager)
```

AST с фрагментами · строки 94–226

```
96 Вызывает check(!bIsFlushing)
97 Объявляет — TGuardValue FlushingGuard(bIsFlushing, true);
100 Если (HasPendingCommands() == false)
102   Возвращает false
105 Вызывает UE_MT_SCOPED_WRITE_ACCESS(PendingBatchCommandsDetector)
106 Вызывает LLM_SCOPE_BYNAME(TEXT("Mass/FlushCommands"))
107 Вызывает SCOPE_CYCLE_COUNTER(STAT_Mass_FlushCommands)
110 Объявляет — constexpr int32 CommandTypeOrder[static_cast<uint8>(EMassCommandOperationType::MAX)] = { MAX_int32 - 1, // None 0, // Create 2, // Add 6, // Remove 3, // ChangeComposition 4, // Set 6, // Destroy };
129 Объявляет — constexpr int32 CommandTypeGroupToReleaseObserverLock = FMath::Min3( CommandTypeOrder[static_cast<uint8>(EMassCommandOperationType::Remove)] , CommandTypeOrder[static_cast<uint8>(EMassCommandOperationType::ChangeComposition)] , CommandTypeOrder[static_cast<uint8>(EMassCommandOperationType::Destroy)] );
135 Операция — struct FBatchedCommandsSortedIndex { FBatchedCommandsSortedIndex(const int32 InIndex, const int32 InGroupOrder) : Index(InIndex), GroupOrder(InGroupOrder) { } const int32 Index = -1; const int32 GroupOrder = MAX_int32; bool IsValid() const { return GroupOrder < MAX_int32; } bool operator<(const FBatchedCommandsSortedIndex& Other) const { return GroupOrder < Other.GroupOrder; } }
154 Объявляет — TArray<FBatchedCommandsSortedIndex> CommandsOrder;
155 Объявляет — const int32 OwnedCommandsCount = CommandInstances.Num();
157 Вызывает CommandsOrder.Reserve(OwnedCommandsCount)
158 Цикл — for (int32 i = 0; i < OwnedCommandsCount; ++i)
160   Объявляет — const TUniquePtr<FMassBatchedCommand>& Command = CommandInstances[i];
161   Вызывает CommandsOrder.Add(FBatchedCommandsSortedIndex(i, (Command && Command->HasWork())? CommandTypeOrder[static_cast<int32>(Command->GetOperationType())] : MAX_int32))
163 Цикл — for (int32 i = 0; i < AppendedCommandInstances.Num(); ++i)
165   Объявляет — const TUniquePtr<FMassBatchedCommand>& Command = AppendedCommandInstances[i];
166   Вызывает CommandsOrder.Add(FBatchedCommandsSortedIndex(i + OwnedCommandsCount, (Command && Command->HasWork()) ? CommandTypeOrder[static_cast<int32>(Command->GetOperationType())] : MAX_int32))
168 Вызывает CommandsOrder.StableSort()
170 Объявляет — TSharedPtr<FMassObserverManager::FObserverLock> ObserverLock;
171 Объявляет — TSharedPtr<FMassObserverManager::FCreationContext> CreationLock;
172 Если (UE::Mass::Command::bLockObserversDuringFlushing && CommandsOrder[0].GroupOrder < CommandTypeGroupToReleaseObserverLock)
175   Записывает в ObserverLock значение EntityManager.GetOrMakeObserversLock()
177   Если (CommandsOrder[0].GroupOrder == CommandTypeOrder[static_cast<uint8>(EMassCommandOperationType::Create)])
179     Записывает в CreationLock значение EntityManager.GetOrMakeCreationContext()
182 Объявляет — bool bObserversLock = ObserverLock.IsValid();
183 Объявляет — bool bCreationLock = CreationLock.IsValid();
185 Цикл — for (int32 k = 0; k < CommandsOrder.Num() && CommandsOrder[k].IsValid(); ++k)
187   Если (bCreationLock && CommandsOrder[k].GroupOrder > 0)
189     Записывает в bCreationLock значение false
190     Вызывает CreationLock.Reset()
192   Если (bObserversLock && CommandsOrder[k].GroupOrder >= CommandTypeGroupToReleaseObserverLock)
194     Записывает в bObserversLock значение false
195     Вызывает ObserverLock.Reset()
198   Объявляет — const int32 CommandIndex = CommandsOrder[k].Index;
199   Объявляет — TUniquePtr<FMassBatchedCommand>& Command = CommandIndex < OwnedCommandsCount ? CommandInstances[CommandIndex] : AppendedCommandInstances[CommandIndex - OwnedCommandsCount];
202   Вызывает check(Command)
204   Ветка препроцессора — #if CSV_PROFILER_STATS
205     Объявляет — using namespace UE::Mass::Command;
208     Объявляет — FAnsiString* ANSIName = nullptr;
209     Объявляет — FString* Name = nullptr;
210     Вызывает GetCommandStatNames(*Command, Name, ANSIName)
213     Объявляет — FScopedCsvStat ScopedCsvStat(**ANSIName, CSV_CATEGORY_INDEX(MassEntities));
214     Вызывает FCsvProfiler::RecordCustomStat(**Name, CSV_CATEGORY_INDEX(MassEntitiesCounters), Command->GetNumOperationsStat(), ECsvCustomStatOp::Accumulate)
217   Вызывает Command->Run(EntityManager)
218   Вызывает Command->Reset()
221 Вызывает AppendedCommandInstances.Reset()
223 Записывает в ActiveCommandsCounter значение 0
225 Возвращает true
```

<a id="sym-1458546"></a>

## FMassCommandBuffer::Flush::FBatchedCommandsSortedIndex::FBatchedCommandsSortedIndex

Source/Runtime/MassEntity/Private/MassCommandBuffer.cpp, строка 137 · function

```
FMassCommandBuffer::Flush::FBatchedCommandsSortedIndex::FBatchedCommandsSortedIndex(const int32 InIndex,const int32 InGroupOrder)
```

AST · строки 137–140

```
138 Инициализирует — : Index(InIndex), GroupOrder(InGroupOrder)
139 Пустое тело функции.
```

<a id="sym-1458547"></a>

## FMassCommandBuffer::Flush::FBatchedCommandsSortedIndex::IsValid

Source/Runtime/MassEntity/Private/MassCommandBuffer.cpp, строка 144 · function

```
bool FMassCommandBuffer::Flush::FBatchedCommandsSortedIndex::IsValid() const
```

Результат определяет оператор < для левого операнда GroupOrder и правого операнда MAX_int32.

AST · строки 144–147

```
146 Возвращает GroupOrder < MAX_int32
```

<a id="sym-1458548"></a>

## FMassCommandBuffer::Flush::FBatchedCommandsSortedIndex::operator <

Source/Runtime/MassEntity/Private/MassCommandBuffer.cpp, строка 148 · function

```
bool FMassCommandBuffer::Flush::FBatchedCommandsSortedIndex::operator <(const FBatchedCommandsSortedIndex & Other) const
```

Результат определяет оператор < для левого операнда GroupOrder и правого операнда Other.GroupOrder.

AST · строки 148–151

```
150 Возвращает GroupOrder < Other.GroupOrder
```

<a id="sym-1458549"></a>

## FMassCommandBuffer::CleanUp

Source/Runtime/MassEntity/Private/MassCommandBuffer.cpp, строка 228 · function

```
void FMassCommandBuffer::CleanUp()
```

AST · строки 228–234

```
230 Вызывает CommandInstances.Reset()
231 Вызывает AppendedCommandInstances.Reset()
233 Записывает в ActiveCommandsCounter значение 0
```

<a id="sym-1458550"></a>

## FMassCommandBuffer::MoveAppend

Source/Runtime/MassEntity/Private/MassCommandBuffer.cpp, строка 236 · function

```
void FMassCommandBuffer::MoveAppend(FMassCommandBuffer & Other)
```

AST · строки 236–251

```
238 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MassCommandBuffer_MoveAppend)
241 Вызывает UE_MT_SCOPED_READ_ACCESS(Other.PendingBatchCommandsDetector)
242 Если (Other.HasPendingCommands())
244   Объявляет — UE::TScopeLock Lock(AppendingCommandsCS);
245   Вызывает UE_MT_SCOPED_WRITE_ACCESS(PendingBatchCommandsDetector)
246   Вызывает AppendedCommandInstances.Append(MoveTemp(Other.CommandInstances))
247   Вызывает AppendedCommandInstances.Append(MoveTemp(Other.AppendedCommandInstances))
248   Обновляет ActiveCommandsCounter операцией += с Other.ActiveCommandsCounter
249   Записывает в Other.ActiveCommandsCounter значение 0
```

<a id="sym-1458551"></a>

## FMassCommandBuffer::GetAllocatedSize

Source/Runtime/MassEntity/Private/MassCommandBuffer.cpp, строка 253 · function

```
SIZE_T FMassCommandBuffer::GetAllocatedSize() const
```

AST · строки 253–268

```
255 Объявляет — SIZE_T TotalSize = 0;
256 Перебор — for (const TUniquePtr<FMassBatchedCommand>& Command : CommandInstances)
258   Обновляет TotalSize операцией += с Command ? Command->GetAllocatedSize() : 0
260 Перебор — for (const TUniquePtr<FMassBatchedCommand>& Command : AppendedCommandInstances)
262   Обновляет TotalSize операцией += с Command ? Command->GetAllocatedSize() : 0
265 Обновляет TotalSize операцией += с CommandInstances.GetAllocatedSize()
267 Возвращает TotalSize
```

<a id="sym-1458552"></a>

## UE::Mass::Debug::FNoDebuggerNotification::ConditionallyNotifyUser

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 64 · function

```
void UE::Mass::Debug::FNoDebuggerNotification::ConditionallyNotifyUser()
```

AST · строки 64–83

```
66 Объявляет — const bool bLocalDebuggerPresent = FPlatformMisc::IsDebuggerPresent();
67 Если (bDebuggerPresent != bLocalDebuggerPresent)
69   Записывает в bDebuggerPresent значение bLocalDebuggerPresent
70   Если (bLocalDebuggerPresent == false)
72     Если (bUserNotified == false)
74       Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("NoDebuggerAttached", "Breakpoint set but no debugger is attached."))
75       Записывает в bUserNotified значение true
78   Иначе
80     Записывает в bUserNotified значение false
```

<a id="sym-1458553"></a>

## UE::Mass::Debug::DebugGetFragmentAccessString

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 91 · function

```
FString UE::Mass::Debug::DebugGetFragmentAccessString(EMassFragmentAccess Access)
```

AST · строки 91–103

```
93 Выбор ветви — switch (Access)
95   Ветка EMassFragmentAccess::None
95     Возвращает TEXT("--")
96   Ветка EMassFragmentAccess::ReadOnly
96     Возвращает TEXT("RO")
97   Ветка EMassFragmentAccess::ReadWrite
97     Возвращает TEXT("RW")
98   Ветка default
99     Вызывает ensureMsgf(false, TEXT("Missing string conversion for EMassFragmentAccess=%d"), EnumToUnderlyingType(Access))
100     Выходит из ближайшего цикла или switch — break;
102 Возвращает TEXT("Missing string conversion")
```

<a id="sym-1458554"></a>

## UE::Mass::Debug::DebugOutputDescription

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 105 · function

```
void UE::Mass::Debug::DebugOutputDescription(TConstArrayView<UMassProcessor * > Processors,FOutputDevice & Ar)
```

AST · строки 105–122

```
107 Объявляет — const bool bAutoLineEnd = Ar.GetAutoEmitLineTerminator();
108 Вызывает Ar.SetAutoEmitLineTerminator(false)
109 Перебор — for (const UMassProcessor* Proc : Processors)
111   Если (Proc)
113     Вызывает Proc->DebugOutputDescription(Ar)
114     Вызывает Ar.Logf(TEXT("\n"))
116   Иначе
118     Вызывает Ar.Logf(TEXT("NULL\n"))
121 Вызывает Ar.SetAutoEmitLineTerminator(bAutoLineEnd)
```

<a id="sym-1458555"></a>

## UE::Mass::Debug::SetDebugEntityRange

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 130 · function

```
void UE::Mass::Debug::SetDebugEntityRange(const int32 InDebugEntityBegin,const int32 InDebugEntityEnd)
```

AST · строки 130–134

```
132 Записывает в DebugEntityBegin значение InDebugEntityBegin
133 Записывает в DebugEntityEnd значение InDebugEntityEnd
```

<a id="sym-1458556"></a>

## UE::Mass::Debug::__anon1eacbf6c0102

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 141 · function

```
UE::Mass::Debug::__anon1eacbf6c0102(const TArray<FString>& Args)
```

Лямбда AST · строки 141–163

```
140 Захват лямбды — []
142 Если (Args.Num() != 2)
144   Вызывает UE_LOGF(LogConsoleResponse, Display, "Error: Expecting 2 parameters")
145   Завершает вызов без значения
148 Объявляет — int32 FirstID = INDEX_NONE;
149 Объявляет — int32 LastID = INDEX_NONE;
150 Если (!LexTryParseString<int32>(FirstID, *Args[0]))
152   Вызывает UE_LOGF(LogConsoleResponse, Display, "Error: first parameter must be an integer")
153   Завершает вызов без значения
156 Если (!LexTryParseString<int32>(LastID, *Args[1]))
158   Вызывает UE_LOGF(LogConsoleResponse, Display, "Error: second parameter must be an integer")
159   Завершает вызов без значения
162 Вызывает SetDebugEntityRange(FirstID, LastID)
```

<a id="sym-1458557"></a>

## UE::Mass::Debug::__anon1eacbf6c0202

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 170 · function

```
UE::Mass::Debug::__anon1eacbf6c0202(const TArray<FString>& Args)
```

Лямбда AST · строки 170–172

```
169 Захват лямбды — []
171 Вызывает SetDebugEntityRange(INDEX_NONE, INDEX_NONE)
```

<a id="sym-1458558"></a>

## UE::Mass::Debug::HasDebugEntities

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 174 · function

```
bool UE::Mass::Debug::HasDebugEntities()
```

AST · строки 174–177

```
176 Возвращает DebugEntityBegin != INDEX_NONE && DebugEntityEnd != INDEX_NONE
```

<a id="sym-1458559"></a>

## UE::Mass::Debug::IsDebuggingSingleEntity

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 179 · function

```
bool UE::Mass::Debug::IsDebuggingSingleEntity()
```

AST · строки 179–182

```
181 Возвращает DebugEntityBegin != INDEX_NONE && DebugEntityBegin == DebugEntityEnd
```

<a id="sym-1458560"></a>

## UE::Mass::Debug::GetDebugEntitiesRange

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 184 · function

```
bool UE::Mass::Debug::GetDebugEntitiesRange(int32 & OutBegin,int32 & OutEnd)
```

AST · строки 184–189

```
186 Записывает в OutBegin значение DebugEntityBegin
187 Записывает в OutEnd значение DebugEntityEnd
188 Возвращает DebugEntityBegin != INDEX_NONE && DebugEntityEnd != INDEX_NONE && DebugEntityBegin <= DebugEntityEnd
```

<a id="sym-1458561"></a>

## UE::Mass::Debug::IsDebuggingEntity

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 191 · function

```
bool UE::Mass::Debug::IsDebuggingEntity(FMassEntityHandle Entity,FColor * OutEntityColor)
```

AST · строки 191–202

```
193 Объявляет — const int32 EntityIdx = Entity.Index;
194 Объявляет — const bool bIsDebuggingEntity = (DebugEntityBegin != INDEX_NONE && DebugEntityEnd != INDEX_NONE && DebugEntityBegin <= EntityIdx && EntityIdx <= DebugEntityEnd);
196 Если (bIsDebuggingEntity && OutEntityColor != nullptr)
198   Записывает в *OutEntityColor значение GetEntityDebugColor(Entity)
201 Возвращает bIsDebuggingEntity
```

<a id="sym-1458562"></a>

## UE::Mass::Debug::GetEntityDebugColor

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 204 · function

```
FColor UE::Mass::Debug::GetEntityDebugColor(FMassEntityHandle Entity)
```

AST · строки 204–208

```
206 Объявляет — const int32 EntityIdx = Entity.Index;
207 Возвращает EntityIdx != INDEX_NONE ? GColorList.GetFColorByIndex(EntityIdx % GColorList.GetColorsNum()) : FColor::Black
```

<a id="sym-1458563"></a>

## UE::Mass::Debug::GetDebugDrawWorld

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 210 · function

```
UWorld * UE::Mass::Debug::GetDebugDrawWorld(const FMassExecutionContext & Context)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_MASSENTITY_DEBUG
```

AST · строки 210–283

```
212 Объявляет — UWorld* World = Context.GetWorld();
213 Ветка препроцессора — #if WITH_EDITOR
214   Если (GIsEditor && World)
222     Операция — enum class EDrawStatus { Allow, Suppress, Redirect, }
229     Объявляет — const ENetMode NetMode = World->GetNetMode();
230     Объявляет — EServerPIEDebugDrawMode DrawMode = static_cast<EServerPIEDebugDrawMode>(FMath::Clamp(ServerPIEDebugDrawMode, 0, 2));
232     Объявляет — EDrawStatus DrawStatus;
233     Выбор ветви — switch (NetMode)
235       Ветка default
236       Ветка NM_Standalone
237         Записывает в DrawStatus значение EDrawStatus::Allow
238         Выходит из ближайшего цикла или switch — break;
240       Ветка NM_DedicatedServer
241         Записывает в DrawStatus значение (DrawMode == EServerPIEDebugDrawMode::Default) ? EDrawStatus::Suppress : EDrawStatus::Redirect
244         Выходит из ближайшего цикла или switch — break;
246       Ветка NM_ListenServer
247         Записывает в DrawStatus значение (DrawMode == EServerPIEDebugDrawMode::Default) ? EDrawStatus::Allow : EDrawStatus::Redirect
250         Выходит из ближайшего цикла или switch — break;
252       Ветка NM_Client
253         Записывает в DrawStatus значение (DrawMode == EServerPIEDebugDrawMode::ReplaceClient) ? EDrawStatus::Suppress : EDrawStatus::Allow
256         Выходит из ближайшего цикла или switch — break;
259     Выбор ветви — switch (DrawStatus)
261       Ветка EDrawStatus::Allow
262         Выходит из ближайшего цикла или switch — break;
264       Ветка EDrawStatus::Suppress
265         Записывает в World значение nullptr
266         Выходит из ближайшего цикла или switch — break;
268       Ветка EDrawStatus::Redirect
269         Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
271           Объявляет — UWorld* LocalWorld = WorldContext.World();
272           Если (LocalWorld && LocalWorld->GetNetMode() == NM_Client)
274             Записывает в World значение LocalWorld
275             Выходит из ближайшего цикла или switch — break;
278         Выходит из ближайшего цикла или switch — break;
282 Возвращает World
```

<a id="sym-1458564"></a>

## UE::Mass::Debug::__anon1eacbf6c0302

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 290 · function

```
UE::Mass::Debug::__anon1eacbf6c0302(const TArray<FString>& Params, UWorld* World, FOutputDevice& Ar)
```

Лямбда AST · строки 290–308

```
289 Захват лямбды — []
291 Вызывает check(World)
292 Если (UMassEntitySubsystem* EntityManager = World->GetSubsystem<UMassEntitySubsystem>())
294   Объявляет — int32 Index = INDEX_NONE;
295   Если (LexTryParseString<int32>(Index, *Params[0]))
297     Вызывает FMassDebugger::OutputEntityDescription(Ar, EntityManager->GetEntityManager(), Index)
299   Иначе
301     Вызывает Ar.Logf(ELogVerbosity::Error, TEXT("Entity index parameter must be an integer"))
304 Иначе
306   Вызывает Ar.Logf(ELogVerbosity::Error, TEXT("Failed to find MassEntitySubsystem for world %s"), *GetPathNameSafe(World))
```

<a id="sym-1458565"></a>

## UE::Mass::Debug::__anon1eacbf6c0402

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 315 · function

```
UE::Mass::Debug::__anon1eacbf6c0402(const TArray<FString>& Params, UWorld*, FOutputDevice& Ar)
```

Лямбда AST · строки 315–348

```
314 Захват лямбды — []
316 Объявляет — const TIndirectArray<FWorldContext>& WorldContexts = GEngine->GetWorldContexts();
317 Перебор — for (const FWorldContext& Context : WorldContexts)
319   Объявляет — UWorld* World = Context.World();
320   Если (World == nullptr || World->IsPreviewWorld())
322     Переходит к следующей итерации — continue;
325   Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("Dumping description of archetypes for world: %s (%s - %s)"), *GetPathNameSafe(World), LexToString(World->WorldType), *ToString(World->GetNetMode()))
330   Если (UMassEntitySubsystem* EntityManager = World->GetSubsystem<UMassEntitySubsystem>())
332     Объявляет — bool bIncludeEmpty = true;
333     Если (Params.Num())
335       Вызывает LexTryParseString(bIncludeEmpty, *Params[0])
337     Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("Include empty archetypes: %s"), bIncludeEmpty ? TEXT("TRUE") : TEXT("FALSE"))
338     Вызывает EntityManager->GetEntityManager().DebugGetArchetypesStringDetails(Ar, bIncludeEmpty)
340   Иначе
342     Вызывает Ar.Logf(ELogVerbosity::Error, TEXT("Failed to find MassEntitySubsystem for world: %s (%s - %s)"), *GetPathNameSafe(World), LexToString(World->WorldType), *ToString(World->GetNetMode()))
```

<a id="sym-1458566"></a>

## UE::Mass::Debug::__anon1eacbf6c0502

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 356 · function

```
UE::Mass::Debug::__anon1eacbf6c0502(UWorld* InWorld)
```

Лямбда AST · строки 356–362

```
355 Захват лямбды — []
357 Вызывает check(InWorld)
358 Если (UMassEntitySubsystem* System = InWorld->GetSubsystem<UMassEntitySubsystem>())
360   Вызывает System->GetMutableEntityManager().DebugForceArchetypeDataVersionBump()
```

<a id="sym-1458567"></a>

## UE::Mass::Debug::__anon1eacbf6c0602

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 369 · function

```
UE::Mass::Debug::__anon1eacbf6c0602(const TArray<FString>& Params, UWorld* World, FOutputDevice& Ar)
```

Лямбда AST · строки 369–377

```
368 Захват лямбды — []
370 Перебор — for (const TWeakObjectPtr<const UScriptStruct>& WeakStruct : FMassFragmentBitSet::DebugGetAllStructTypes())
372   Если (const UScriptStruct* StructType = WeakStruct.Get())
374     Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("%s, size: %d"), *StructType->GetName(), StructType->GetStructureSize())
```

<a id="sym-1458568"></a>

## UE::Mass::Debug::__anon1eacbf6c0702

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 384 · function

```
UE::Mass::Debug::__anon1eacbf6c0702(const TArray<FString>& Params, UWorld* World, FOutputDevice& Ar)
```

Лямбда AST · строки 384–392

```
383 Захват лямбды — []
385 Вызывает check(World)
386 Если (UMassEntitySubsystem* System = World->GetSubsystem<UMassEntitySubsystem>())
388   Объявляет — FResourceSizeEx CumulativeResourceSize;
389   Вызывает System->GetResourceSizeEx(CumulativeResourceSize)
390   Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("MassEntity system uses: %d bytes"), CumulativeResourceSize.GetDedicatedSystemMemoryBytes())
```

<a id="sym-1458569"></a>

## UE::Mass::Debug::__anon1eacbf6c0802

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 398 · function

```
UE::Mass::Debug::__anon1eacbf6c0802(FOutputDevice& OutputDevice)
```

Лямбда AST · строки 398–421

```
397 Захват лямбды — []
399 Объявляет — auto PrintKnownTypes = [&OutputDevice](TConstArrayView<TWeakObjectPtr<const UScriptStruct>> AllStructs) { int i = 0; for (TWeakObjectPtr<const UScriptStruct> Struct : AllStructs) { if (Struct.IsValid()) { OutputDevice.Logf(TEXT("\t%d. %s"), i++, *Struct->GetName()); } } };
410 Вызывает OutputDevice.Logf(TEXT("Known tags:"))
411 Вызывает PrintKnownTypes(FMassTagBitSet::DebugGetAllStructTypes())
413 Вызывает OutputDevice.Logf(TEXT("Known Fragments:"))
414 Вызывает PrintKnownTypes(FMassFragmentBitSet::DebugGetAllStructTypes())
416 Вызывает OutputDevice.Logf(TEXT("Known Shared Fragments:"))
417 Вызывает PrintKnownTypes(FMassSharedFragmentBitSet::DebugGetAllStructTypes())
419 Вызывает OutputDevice.Logf(TEXT("Known Chunk Fragments:"))
420 Вызывает PrintKnownTypes(FMassChunkFragmentBitSet::DebugGetAllStructTypes())
```

<a id="sym-1458570"></a>

## UE::Mass::Debug::__anon1eacbf6c0802::__anon1eacbf6c0902

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 399 · function

```
UE::Mass::Debug::__anon1eacbf6c0802::__anon1eacbf6c0902(TConstArrayView<TWeakObjectPtr<const UScriptStruct>> AllStructs)
```

Лямбда AST · строки 399–408

```
399 Захват лямбды — [&OutputDevice]
400 Объявляет — int i = 0;
401 Перебор — for (TWeakObjectPtr<const UScriptStruct> Struct : AllStructs)
403   Если (Struct.IsValid())
405     Вызывает OutputDevice.Logf(TEXT("\t%d. %s"), i++, *Struct->GetName())
```

<a id="sym-1458571"></a>

## UE::Mass::Debug::__anon1eacbf6c0a02

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 428 · function

```
UE::Mass::Debug::__anon1eacbf6c0a02(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 428–457

```
427 Захват лямбды — []
429 Если (Args.Num() != 1)
431   Вызывает UE_LOGF(LogConsoleResponse, Display, "Error: Expecting 1 parameter")
432   Завершает вызов без значения
435 Объявляет — int32 ID = INDEX_NONE;
436 Если (!LexTryParseString<int32>(ID, *Args[0]))
438   Вызывает UE_LOGF(LogConsoleResponse, Display, "Error: parameter must be an integer")
439   Завершает вызов без значения
442 Если (!World)
444   Вызывает UE_LOGF(LogConsoleResponse, Display, "Error: invalid world")
445   Завершает вызов без значения
448 Объявляет — FMassEntityManager& EntityManager = UE::Mass::Utils::GetEntityManagerChecked(*World);
449 Объявляет — FMassEntityHandle EntityToDestroy = EntityManager.CreateEntityIndexHandle(ID);
450 Если (!EntityToDestroy.IsSet())
452   Вызывает UE_LOGF(LogConsoleResponse, Display, "Error: cannot find entity for this index")
453   Завершает вызов без значения
456 Вызывает EntityManager.Defer().DestroyEntity(EntityToDestroy)
```

<a id="sym-1458572"></a>

## UE::Mass::Debug::__anon1eacbf6c0b02

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 465 · function

```
UE::Mass::Debug::__anon1eacbf6c0b02(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 465–489

```
464 Захват лямбды — []
466 Если (!World)
468   Вызывает UE_LOGF(LogConsoleResponse, Display, "Error: invalid world")
469   Завершает вызов без значения
472 Объявляет — int32 ID = INDEX_NONE;
473 Если (Args.Num() > 0)
475   Вызывает LexTryParseString<int32>(ID, *Args[0])
478 Вызывает SetDebugEntityRange(ID, ID)
480 Объявляет — FMassEntityManager& EntityManager = UE::Mass::Utils::GetEntityManagerChecked(*World);
481 Объявляет — FMassEntityHandle EntityToDebug = EntityManager.CreateEntityIndexHandle(ID);
482 Если (!EntityToDebug.IsSet() && ID != INDEX_NONE)
484   Вызывает UE_LOGF(LogConsoleResponse, Display, "Cannot find entity for this index, clearing current selection")
485   Завершает вызов без значения
488 Вызывает FMassDebugger::SelectEntity(EntityManager, EntityToDebug)
```

<a id="sym-1458573"></a>

## UE::Mass::Debug::FindElementTypeByName

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 492 · function

```
const UScriptStruct * UE::Mass::Debug::FindElementTypeByName(const FString & PartialFragmentName)
```

AST · строки 492–507

```
494 Объявляет — const UScriptStruct* Result = nullptr;
495 Ветка препроцессора — #if WITH_STRUCTUTILS_DEBUG
496   Записывает в Result значение FMassFragmentBitSet::DebugFindTypeByPartialName(PartialFragmentName)
497   Если (Result == nullptr)
499     Записывает в Result значение FMassSharedFragmentBitSet::DebugFindTypeByPartialName(PartialFragmentName)
501   Если (Result == nullptr)
503     Записывает в Result значение FMassConstSharedFragmentBitSet::DebugFindTypeByPartialName(PartialFragmentName)
506 Возвращает Result
```

<a id="sym-1458574"></a>

## UE::Mass::Debug::__anon1eacbf6c0c02

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 514 · function

```
UE::Mass::Debug::__anon1eacbf6c0c02(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 514–548

```
513 Захват лямбды — []
515 Если (!World)
517   Вызывает UE_LOGF(LogConsoleResponse, Display, "Error: invalid world")
518   Завершает вызов без значения
521 Если (Args.Num() == 0)
523   Вызывает UE_LOGF(LogConsoleResponse, Display, "No fragment types indicated")
525 Иначе
527   Объявляет — FMassEntityManager& EntityManager = Utils::GetEntityManagerChecked(*World);
528   Объявляет — FMassEntityHandle SelectedEntity = FMassDebugger::GetSelectedEntity(EntityManager);
529   Если (SelectedEntity.IsValid())
531     Перебор — for (const FString& PartialFragmentName : Args)
533       Если (const UScriptStruct* FragmentType = FindElementTypeByName(PartialFragmentName))
535         Вызывает FMassDebugger::SetFragmentWriteBreakpoint(EntityManager, FragmentType, SelectedEntity)
537       Иначе
539         Вызывает UE_LOGF(LogConsoleResponse, Display, "Warning: Unable to find element type %ls", *PartialFragmentName)
543   Иначе
545     Вызывает UE_LOGF(LogConsoleResponse, Display, "Warning: No entity selected, no break points set")
```

<a id="sym-1458575"></a>

## UE::Mass::Debug::__anon1eacbf6c0d02

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 557 · function

```
UE::Mass::Debug::__anon1eacbf6c0d02(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 557–588

```
556 Захват лямбды — []
558 Если (!World)
560   Вызывает UE_LOGF(LogConsoleResponse, Display, "Error: invalid world")
561   Завершает вызов без значения
564 Если (Args.Num() == 0)
566   Вызывает UE_LOGF(LogConsoleResponse, Display, "No fragment types indicated")
568 Иначе
570   Объявляет — FMassEntityManager& EntityManager = Utils::GetEntityManagerChecked(*World);
571   Объявляет — FMassEntityHandle SelectedEntity = FMassDebugger::GetSelectedEntity(EntityManager);
572   Объявляет — const bool bEntityValid = SelectedEntity.IsValid();
574   Перебор — for (const FString& PartialFragmentName : Args)
576     Если (const UScriptStruct* FragmentType = FindElementTypeByName(PartialFragmentName))
578       Операция — bEntityValid ? FMassDebugger::ClearFragmentWriteBreak(EntityManager, FragmentType, SelectedEntity) : FMassDebugger::ClearFragmentWriteBreak(EntityManager, FragmentType, FMassEntityHandle())
582     Иначе
584       Вызывает UE_LOGF(LogConsoleResponse, Display, "Warning: Unable to find element type %ls", *PartialFragmentName)
```

<a id="sym-1458576"></a>

## FMassDebugger::GetProcessorQueries

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 607 · function

```
TConstArrayView<FMassEntityQuery * > FMassDebugger::GetProcessorQueries(const UMassProcessor & Processor)
```

AST · строки 607–610

```
609 Возвращает Processor.OwnedQueries
```

<a id="sym-1458577"></a>

## FMassDebugger::GetUpToDateProcessorQueries

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 612 · function

```
TConstArrayView<FMassEntityQuery * > FMassDebugger::GetUpToDateProcessorQueries(const FMassEntityManager & EntityManager,UMassProcessor & Processor)
```

AST · строки 612–623

```
614 Перебор — for (FMassEntityQuery* Query : Processor.OwnedQueries)
616   Если (Query)
618     Вызывает Query->CacheArchetypes()
622 Возвращает Processor.OwnedQueries
```

<a id="sym-1458578"></a>

## FMassDebugger::GetQueryRequirements

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 625 · function

```
UE::Mass::Debug::FQueryRequirementsView FMassDebugger::GetQueryRequirements(const FMassEntityQuery & Query)
```

AST · строки 625–632

```
627 Объявляет — UE::Mass::Debug::FQueryRequirementsView View = { Query.FragmentRequirements, Query.ChunkFragmentRequirements, Query.ConstSharedFragmentRequirements, Query.SharedFragmentRequirements , Query.RequiredAllTags, Query.RequiredAnyTags, Query.RequiredNoneTags, Query.RequiredOptionalTags , Query.RequiredConstSubsystems, Query.RequiredMutableSubsystems };
631 Возвращает View
```

<a id="sym-1458579"></a>

## FMassDebugger::GetQueryExecutionRequirements

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 634 · function

```
void FMassDebugger::GetQueryExecutionRequirements(const FMassEntityQuery & Query,FMassExecutionRequirements & OutExecutionRequirements)
```

Передаёт управление Query.ExportRequirements с аргументами OutExecutionRequirements. Сам вызов записан как отдельная инструкция.

AST · строки 634–637

```
636 Вызывает Query.ExportRequirements(OutExecutionRequirements)
```

<a id="sym-1458580"></a>

## FMassDebugger::GetEntitiesMatchingQuery

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 639 · function

```
TArray<FMassEntityHandle> FMassDebugger::GetEntitiesMatchingQuery(const FMassEntityManager & EntityManager,const FMassEntityQuery & Query)
```

AST · строки 639–649

```
641 Объявляет — TArray<FMassEntityHandle> Entities;
642 Объявляет — TArray<FMassArchetypeHandle> Archetypes;
643 Вызывает EntityManager.GetMatchingArchetypes(Query, Archetypes, 0)
644 Перебор — for (FMassArchetypeHandle& ArchHandle : Archetypes)
646   Вызывает Entities.Append(GetEntitiesOfArchetype(ArchHandle))
648 Возвращает Entities
```

<a id="sym-1458581"></a>

## FMassDebugger::ForEachArchetype

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 651 · function

```
void FMassDebugger::ForEachArchetype(const FMassEntityManager & EntityManager,const UE::Mass::Debug::FArchetypeFunction & Function)
```

AST · строки 651–660

```
653 Перебор — for (auto& KVP : EntityManager.FragmentHashToArchetypeMap)
655   Перебор — for (const TSharedPtr<FMassArchetypeData>& Archetype : KVP.Value)
657     Вызывает Function(FMassArchetypeHelper::ArchetypeHandleFromData(Archetype))
```

<a id="sym-1458582"></a>

## FMassDebugger::GetAllArchetypes

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 662 · function

```
TArray<FMassArchetypeHandle> FMassDebugger::GetAllArchetypes(const FMassEntityManager & EntityManager)
```

AST · строки 662–675

```
664 Объявляет — TArray<FMassArchetypeHandle> Archetypes;
666 Перебор — for (auto& KVP : EntityManager.FragmentHashToArchetypeMap)
668   Перебор — for (const TSharedPtr<FMassArchetypeData>& Archetype : KVP.Value)
670     Вызывает Archetypes.Add(FMassArchetypeHelper::ArchetypeHandleFromData(Archetype))
674 Возвращает Archetypes
```

<a id="sym-1458583"></a>

## FMassDebugger::GetArchetypeComposition

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 677 · function

```
FMassArchetypeCompositionDescriptor FMassDebugger::GetArchetypeComposition(const FMassArchetypeHandle & ArchetypeHandle)
```

AST · строки 677–681

```
679 Объявляет — const FMassArchetypeData& ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(ArchetypeHandle);
680 Возвращает FMassArchetypeCompositionDescriptor(ArchetypeData.GetCompositionBitSet())
```

<a id="sym-1458584"></a>

## FMassDebugger::GetArchetypeSparseElementsBitset

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 683 · function

```
FMassElementBitSet FMassDebugger::GetArchetypeSparseElementsBitset(const FMassArchetypeHandle & ArchetypeHandle)
```

AST · строки 683–687

```
685 Объявляет — const FMassArchetypeData& ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(ArchetypeHandle);
686 Возвращает ArchetypeData.GetSparseElementsBitSet()
```

<a id="sym-1458585"></a>

## FMassDebugger::GetArchetypeTraceID

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 689 · function

```
uint64 FMassDebugger::GetArchetypeTraceID(const FMassArchetypeData & ArchetypeData)
```

AST · строки 689–692

```
691 Возвращает reinterpret_cast<uint64>(&ArchetypeData)
```

<a id="sym-1458586"></a>

## FMassDebugger::GetArchetypeTraceID

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 694 · function

```
uint64 FMassDebugger::GetArchetypeTraceID(const FMassArchetypeHandle & ArchetypeHandle)
```

AST · строки 694–698

```
696 Объявляет — const FMassArchetypeData& ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(ArchetypeHandle);
697 Возвращает GetArchetypeTraceID(ArchetypeData)
```

<a id="sym-1458587"></a>

## FMassDebugger::GetEntitiesViewOfArchetype

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 700 · function

```
TConstArrayView<FMassEntityHandle> FMassDebugger::GetEntitiesViewOfArchetype(const FMassArchetypeData & ArchetypeData,const FMassArchetypeChunk & Chunk)
```

AST · строки 700–705

```
702 Объявляет — FMassArchetypeChunk& MutableChunk = const_cast<FMassArchetypeChunk&>(Chunk);
703 Объявляет — TConstArrayView<FMassEntityHandle> View(&MutableChunk.GetEntityArrayElementRef(ArchetypeData.EntityListOffsetWithinChunk, 0), Chunk.GetNumInstances());
704 Возвращает View
```

<a id="sym-1458588"></a>

## FMassDebugger::GetArchetypeData

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 707 · function

```
const FMassArchetypeData * FMassDebugger::GetArchetypeData(const FMassArchetypeHandle & ArchetypeHandle)
```

AST · строки 707–711

```
709 Объявляет — FMassArchetypeData* ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandle(ArchetypeHandle);
710 Возвращает ArchetypeData
```

<a id="sym-1458589"></a>

## FMassDebugger::EnumerateChunks

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 713 · function

```
void FMassDebugger::EnumerateChunks(const FMassArchetypeData & Archetype,TFunctionRef<void (const FMassArchetypeChunk &)> Fn)
```

AST · строки 713–719

```
715 Перебор — for (const FMassArchetypeChunk& Chunk : Archetype.Chunks)
717   Вызывает Fn(Chunk)
```

<a id="sym-1458590"></a>

## FMassDebugger::GetArchetypeEntityStats

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 721 · function

```
void FMassDebugger::GetArchetypeEntityStats(const FMassArchetypeHandle & ArchetypeHandle,UE::Mass::Debug::FArchetypeStats & OutStats)
```

AST · строки 721–735

```
723 Объявляет — const FMassArchetypeData& ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(ArchetypeHandle);
724 Записывает в OutStats.EntitiesCount значение ArchetypeData.GetNumEntities()
725 Записывает в OutStats.EntitiesCountPerChunk значение ArchetypeData.GetNumEntitiesPerChunk()
726 Записывает в OutStats.ChunksCount значение ArchetypeData.GetChunkCount()
727 Записывает в OutStats.AllocatedSize значение ArchetypeData.GetAllocatedSize()
728 Записывает в OutStats.BytesPerEntity значение ArchetypeData.GetBytesPerEntity()
729 Записывает в OutStats.SparseElementsBookkeepingSize значение ArchetypeData.GetSparseElementsBookkeepingAllocatedSize()
731 Объявляет — SIZE_T ActiveChunksMemorySize = 0;
732 Объявляет — SIZE_T ActiveEntitiesMemorySize = 0;
733 Вызывает ArchetypeData.DebugGetEntityMemoryNumbers(ActiveChunksMemorySize, ActiveEntitiesMemorySize)
734 Записывает в OutStats.WastedEntityMemory значение ActiveChunksMemorySize - ActiveEntitiesMemorySize
```

<a id="sym-1458591"></a>

## FMassDebugger::GetArchetypeDebugNames

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 737 · function

```
const TConstArrayView<FName> FMassDebugger::GetArchetypeDebugNames(const FMassArchetypeHandle & ArchetypeHandle)
```

AST · строки 737–741

```
739 Объявляет — const FMassArchetypeData& ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(ArchetypeHandle);
740 Возвращает ArchetypeData.GetDebugNames()
```

<a id="sym-1458592"></a>

## FMassDebugger::GetEntitiesOfArchetype

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 743 · function

```
TArray<FMassEntityHandle> FMassDebugger::GetEntitiesOfArchetype(const FMassArchetypeHandle & ArchetypeHandle)
```

AST · строки 743–754

```
745 Объявляет — TArray<FMassEntityHandle> EntitiesOfArchetype;
746 Объявляет — FMassArchetypeData& ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(ArchetypeHandle);
747 Вызывает EntitiesOfArchetype.Reserve(ArchetypeData.GetNumEntities())
748 Перебор — for (FMassArchetypeChunk& Chunk : ArchetypeData.Chunks)
750   Объявляет — TArrayView<FMassEntityHandle> EntityListView = TArrayView<FMassEntityHandle>(&Chunk.GetEntityArrayElementRef(ArchetypeData.EntityListOffsetWithinChunk, 0), Chunk.GetNumInstances());
751   Вызывает EntitiesOfArchetype.Append(EntityListView)
753 Возвращает EntitiesOfArchetype
```

<a id="sym-1458593"></a>

## FMassDebugger::GetProcessingGraph

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 756 · function

```
TConstArrayView<UMassCompositeProcessor::FDependencyNode> FMassDebugger::GetProcessingGraph(const UMassCompositeProcessor & GraphOwner)
```

AST · строки 756–759

```
758 Возвращает GraphOwner.FlatProcessingGraph
```

<a id="sym-1458594"></a>

## FMassDebugger::GetHostedProcessors

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 761 · function

```
TConstArrayView<TObjectPtr<UMassProcessor>> FMassDebugger::GetHostedProcessors(const UMassCompositeProcessor & GraphOwner)
```

Возвращает результат GraphOwner.ChildPipeline.GetProcessors без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 761–764

```
763 Возвращает GraphOwner.ChildPipeline.GetProcessors()
```

<a id="sym-1458595"></a>

## FMassDebugger::GetRequirementsDescription

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 766 · function

```
FString FMassDebugger::GetRequirementsDescription(const FMassFragmentRequirements & Requirements)
```

AST · строки 766–784

```
768 Объявляет — TStringBuilder<256> StringBuilder;
769 Вызывает StringBuilder.Append(TEXT("<"))
771 Объявляет — bool bNeedsComma = false;
772 Перебор — for (const FMassFragmentRequirementDescription& Requirement : Requirements.FragmentRequirements)
774   Если (bNeedsComma)
776     Вызывает StringBuilder.Append(TEXT(","))
778   Вызывает StringBuilder.Append(*FMassDebugger::GetSingleRequirementDescription(Requirement))
779   Записывает в bNeedsComma значение true
782 Вызывает StringBuilder.Append(TEXT(">"))
783 Возвращает StringBuilder.ToString()
```

<a id="sym-1458596"></a>

## FMassDebugger::GetArchetypeRequirementCompatibilityDescription

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 786 · function

```
FString FMassDebugger::GetArchetypeRequirementCompatibilityDescription(const FMassFragmentRequirements & Requirements,const FMassArchetypeHandle & ArchetypeHandle)
```

AST · строки 786–795

```
788 Если (ArchetypeHandle.IsValid() == false)
790   Возвращает TEXT("Invalid")
793 Объявляет — const FMassArchetypeData& ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(ArchetypeHandle);
794 Возвращает FMassDebugger::GetArchetypeRequirementCompatibilityDescription(Requirements, ArchetypeData.GetCompositionBitSet())
```

<a id="sym-1458597"></a>

## FMassDebugger::GetArchetypeRequirementCompatibilityDescription

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 797 · function

```
FString FMassDebugger::GetArchetypeRequirementCompatibilityDescription(const FMassFragmentRequirements & Requirements,const FMassElementBitSet & ArchetypeCompositionBitSet)
```

AST · строки 797–911

```
799 Объявляет — FStringOutputDevice OutDescription;
801 Объявляет — FMassFragmentBitSet FragmentBitSet = ArchetypeCompositionBitSet.Get<FMassFragmentBitSet>();
802 Объявляет — FMassTagBitSet TagBitSet = ArchetypeCompositionBitSet.Get<FMassTagBitSet>();
803 Объявляет — FMassChunkFragmentBitSet ChunkFragmentBitSet = ArchetypeCompositionBitSet.Get<FMassChunkFragmentBitSet>();
804 Объявляет — FMassSharedFragmentBitSet SharedFragmentBitSet = ArchetypeCompositionBitSet.Get<FMassSharedFragmentBitSet>();
805 Объявляет — FMassConstSharedFragmentBitSet ConstSharedFragmentBitSet = ArchetypeCompositionBitSet.Get<FMassConstSharedFragmentBitSet>();
807 Если (Requirements.HasNegativeRequirements())
809   Если (FragmentBitSet.HasNone(Requirements.RequiredNoneFragments) == false)
812     Обновляет OutDescription операцией += с TEXT("\nHas fragments required absent: ")
813     Вызывает (Requirements.RequiredNoneFragments & FragmentBitSet).DebugGetStringDesc(OutDescription)
816   Если (TagBitSet.HasNone(Requirements.RequiredNoneTags) == false)
819     Обновляет OutDescription операцией += с TEXT("\nHas tags required absent: ")
820     Вызывает (Requirements.RequiredNoneTags & TagBitSet).DebugGetStringDesc(OutDescription)
823   Если (ChunkFragmentBitSet.HasNone(Requirements.RequiredNoneChunkFragments) == false)
826     Обновляет OutDescription операцией += с TEXT("\nHas chunk fragments required absent: ")
827     Вызывает (Requirements.RequiredNoneChunkFragments & ChunkFragmentBitSet).DebugGetStringDesc(OutDescription)
830   Если (SharedFragmentBitSet.HasNone(Requirements.RequiredNoneSharedFragments) == false)
833     Обновляет OutDescription операцией += с TEXT("\nHas shared fragments required absent: ")
834     Вызывает (Requirements.RequiredNoneSharedFragments & SharedFragmentBitSet).DebugGetStringDesc(OutDescription)
837   Если (ConstSharedFragmentBitSet.HasNone(Requirements.RequiredNoneConstSharedFragments) == false)
840     Обновляет OutDescription операцией += с TEXT("\nHas const shared fragments required absent: ")
841     Вызывает (Requirements.RequiredNoneConstSharedFragments & ConstSharedFragmentBitSet).DebugGetStringDesc(OutDescription)
846 Если (Requirements.HasPositiveRequirements())
848   Если (FragmentBitSet.HasAll(Requirements.RequiredAllFragments) == false)
851     Обновляет OutDescription операцией += с TEXT("\nMissing required fragments: ")
852     Вызывает (Requirements.RequiredAllFragments - FragmentBitSet).DebugGetStringDesc(OutDescription)
855   Если (Requirements.RequiredAnyFragments.IsEmpty() == false && FragmentBitSet.HasAny(Requirements.RequiredAnyFragments) == false)
858     Обновляет OutDescription операцией += с TEXT("\nMissing all \'any\' fragments: ")
859     Вызывает Requirements.RequiredAnyFragments.DebugGetStringDesc(OutDescription)
862   Если (TagBitSet.HasAll(Requirements.RequiredAllTags) == false)
865     Обновляет OutDescription операцией += с TEXT("\nMissing required tags: ")
866     Вызывает (Requirements.RequiredAllTags - TagBitSet).DebugGetStringDesc(OutDescription)
869   Если (Requirements.RequiredAnyTags.IsEmpty() == false && TagBitSet.HasAny(Requirements.RequiredAnyTags) == false)
872     Обновляет OutDescription операцией += с TEXT("\nMissing all \'any\' tags: ")
873     Вызывает Requirements.RequiredAnyTags.DebugGetStringDesc(OutDescription)
876   Если (ChunkFragmentBitSet.HasAll(Requirements.RequiredAllChunkFragments) == false)
879     Обновляет OutDescription операцией += с TEXT("\nMissing required chunk fragments: ")
880     Вызывает (Requirements.RequiredAllChunkFragments - ChunkFragmentBitSet).DebugGetStringDesc(OutDescription)
883   Если (SharedFragmentBitSet.HasAll(Requirements.RequiredAllSharedFragments) == false)
886     Обновляет OutDescription операцией += с TEXT("\nMissing required Shared fragments: ")
887     Вызывает (Requirements.RequiredAllSharedFragments - SharedFragmentBitSet).DebugGetStringDesc(OutDescription)
890   Если (ConstSharedFragmentBitSet.HasAll(Requirements.RequiredAllConstSharedFragments) == false)
893     Обновляет OutDescription операцией += с TEXT("\nMissing required Const Shared fragments: ")
894     Вызывает (Requirements.RequiredAllConstSharedFragments - ConstSharedFragmentBitSet).DebugGetStringDesc(OutDescription)
898 Иначе
898   Если (Requirements.HasOptionalRequirements() && (Requirements.DoesMatchAnyOptionals(ArchetypeCompositionBitSet) == false))
901     Обновляет OutDescription операцией += с TEXT("\nNone of the optionals were safisfied while not having other positive hard requirements: ")
903     Вызывает Requirements.RequiredOptionalTags.DebugGetStringDesc(OutDescription)
904     Вызывает Requirements.RequiredOptionalFragments.DebugGetStringDesc(OutDescription)
905     Вызывает Requirements.RequiredOptionalChunkFragments.DebugGetStringDesc(OutDescription)
906     Вызывает Requirements.RequiredOptionalSharedFragments.DebugGetStringDesc(OutDescription)
907     Вызывает Requirements.RequiredOptionalConstSharedFragments.DebugGetStringDesc(OutDescription)
910 Возвращает OutDescription.Len() > 0 ? static_cast<FString>(OutDescription) : TEXT("Match")
```

<a id="sym-1458598"></a>

## FMassDebugger::GetSingleRequirementDescription

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 913 · function

```
FString FMassDebugger::GetSingleRequirementDescription(const FMassFragmentRequirementDescription & Requirement)
```

AST · строки 913–917

```
915 Возвращает FString::Printf(TEXT("%s%s[%s]"), Requirement.IsOptional() ? TEXT("?") : (Requirement.Presence == EMassFragmentPresence::None ? TEXT("-") : TEXT("+")) , *GetNameSafe(Requirement.StructType), *UE::Mass::Debug::DebugGetFragmentAccessString(Requirement.AccessMode))
```

<a id="sym-1458599"></a>

## FMassDebugger::OutputArchetypeDescription

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 919 · function

```
void FMassDebugger::OutputArchetypeDescription(FOutputDevice & Ar,const FMassArchetypeHandle & ArchetypeHandle)
```

AST · строки 919–922

```
921 Вызывает Ar.Logf(TEXT("%s"), ArchetypeHandle.IsValid() ? *FMassArchetypeHelper::ArchetypeDataFromHandleChecked(ArchetypeHandle).DebugGetDescription() : TEXT("INVALID"))
```

<a id="sym-1458600"></a>

## FMassDebugger::OutputEntityDescription

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 924 · function

```
void FMassDebugger::OutputEntityDescription(FOutputDevice & Ar,const FMassEntityManager & EntityManager,const int32 EntityIndex,const TCHAR * InPrefix)
```

AST · строки 924–941

```
926 Если (EntityIndex >= EntityManager.DebugGetEntityStorageInterface().Num())
928   Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("Unable to list fragments values for out of range index in EntityManager owned by %s"), *GetPathNameSafe(EntityManager.GetOwner()))
929   Завершает вызов без значения
932 Если (!EntityManager.DebugGetEntityStorageInterface().IsValid(EntityIndex))
934   Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("Unable to list fragments values for invalid entity in EntityManager owned by %s"), *GetPathNameSafe(EntityManager.GetOwner()))
937 Объявляет — FMassEntityHandle Entity;
938 Записывает в Entity.Index значение EntityIndex
939 Записывает в Entity.SerialNumber значение EntityManager.DebugGetEntityStorageInterface().GetSerialNumber(EntityIndex)
940 Вызывает OutputEntityDescription(Ar, EntityManager, Entity, InPrefix)
```

<a id="sym-1458601"></a>

## FMassDebugger::OutputEntityDescription

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 943 · function

```
void FMassDebugger::OutputEntityDescription(FOutputDevice & Ar,const FMassEntityManager & EntityManager,const FMassEntityHandle Entity,const TCHAR * InPrefix)
```

AST · строки 943–961

```
945 Если (!EntityManager.IsEntityActive(Entity))
947   Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("Unable to list fragments values for invalid entity in EntityManager owned by %s"), *GetPathNameSafe(EntityManager.GetOwner()))
950 Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("Listing fragments values for Entity[%s] in EntityManager owned by %s"), *Entity.DebugGetDescription(), *GetPathNameSafe(EntityManager.GetOwner()))
952 Объявляет — FMassArchetypeData* Archetype = EntityManager.DebugGetEntityStorageInterface().GetArchetypeAsShared(Entity.Index).Get();
953 Если (Archetype == nullptr)
955   Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("Unable to list fragments values for invalid entity in EntityManager owned by %s"), *GetPathNameSafe(EntityManager.GetOwner()))
957 Иначе
959   Вызывает Archetype->DebugPrintEntity(Entity, Ar, InPrefix)
```

<a id="sym-1458602"></a>

## FMassDebugger::SelectEntity

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 963 · function

```
void FMassDebugger::SelectEntity(const FMassEntityManager & EntityManager,const FMassEntityHandle EntityHandle)
```

AST · строки 963–973

```
965 Если (EntityManager.IsEntityValid(EntityHandle))
967   Вызывает UE::Mass::Debug::SetDebugEntityRange(EntityHandle.Index, EntityHandle.Index)
969   Записывает в GetActiveEnvironmentChecked(EntityManager).SelectedEntity значение EntityHandle
971   Вызывает OnEntitySelectedDelegate.Broadcast(EntityManager, EntityHandle)
```

<a id="sym-1458603"></a>

## FMassDebugger::GetSelectedEntity

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 975 · function

```
FMassEntityHandle FMassDebugger::GetSelectedEntity(const FMassEntityManager & EntityManager)
```

AST · строки 975–978

```
977 Возвращает GetActiveEnvironmentChecked(EntityManager).SelectedEntity
```

<a id="sym-1458604"></a>

## FMassDebugger::HighlightEntity

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 980 · function

```
void FMassDebugger::HighlightEntity(const FMassEntityManager & EntityManager,const FMassEntityHandle EntityHandle)
```

AST · строки 980–986

```
982 Если (FEnvironment* ActiveEnvironment = GetActiveEnvironment(EntityManager))
984   Записывает в ActiveEnvironment->HighlightedEntity значение EntityHandle
```

<a id="sym-1458605"></a>

## FMassDebugger::GetHighlightedEntity

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 988 · function

```
FMassEntityHandle FMassDebugger::GetHighlightedEntity(const FMassEntityManager & EntityManager)
```

AST · строки 988–995

```
990 Если (FEnvironment* ActiveEnvironment = GetActiveEnvironment(EntityManager))
992   Возвращает ActiveEnvironment->HighlightedEntity
994 Возвращает FMassEntityHandle()
```

<a id="sym-1458606"></a>

## FMassDebugger::IsEntityManagerInitialized

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 997 · function

```
bool FMassDebugger::IsEntityManagerInitialized(const FMassEntityManager & EntityManager)
```

Результат определяет оператор == для левого операнда EntityManager.InitializationState и правого операнда FMassEntityManager::EInitializationState::Initialized.

AST · строки 997–1000

```
999 Возвращает EntityManager.InitializationState == FMassEntityManager::EInitializationState::Initialized
```

<a id="sym-1458607"></a>

## FMassDebugger::RegisterEntityManager

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1002 · function

```
int32 FMassDebugger::RegisterEntityManager(FMassEntityManager & EntityManager)
```

AST · строки 1002–1011

```
1004 Объявляет — int32 NewEnvironmentIndex = INDEX_NONE;
1006 Объявляет — UE::TScopeLock ScopeLock(EntityManagerRegistrationLock);
1007 Записывает в NewEnvironmentIndex значение ActiveEnvironments.Emplace(EntityManager)
1009 Вызывает OnEntityManagerInitialized.Broadcast(EntityManager)
1010 Возвращает NewEnvironmentIndex
```

<a id="sym-1458608"></a>

## FMassDebugger::UnregisterEntityManager

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1013 · function

```
void FMassDebugger::UnregisterEntityManager(FMassEntityManager & EntityManager)
```

AST · строки 1013–1036

```
1015 Если (EntityManager.DoesSharedInstanceExist())
1017   Объявляет — UE::TScopeLock ScopeLock(EntityManagerRegistrationLock);
1018   Объявляет — const int32 Index = ActiveEnvironments.IndexOfByPredicate([WeakManager = EntityManager.AsWeak()](const FEnvironment& Element) { return Element.EntityManager == WeakManager; });
1022   Если (Index != INDEX_NONE)
1024     Вызывает ActiveEnvironments.RemoveAt(Index, EAllowShrinking::No)
1027 Иначе
1029   Объявляет — UE::TScopeLock ScopeLock(EntityManagerRegistrationLock);
1030   Вызывает ActiveEnvironments.RemoveAll([](const FEnvironment& Item) { return Item.IsValid() == false; })
1035 Вызывает OnEntityManagerDeinitialized.Broadcast(EntityManager)
```

<a id="sym-1458609"></a>

## FMassDebugger::UnregisterEntityManager::__anon1eacbf6c0e02

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1019 · function

```
FMassDebugger::UnregisterEntityManager::__anon1eacbf6c0e02(const FEnvironment& Element)
```

Лямбда AST · строки 1019–1021

```
1018 Захват лямбды — [WeakManager = EntityManager.AsWeak()]
1020 Возвращает Element.EntityManager == WeakManager
```

<a id="sym-1458610"></a>

## FMassDebugger::UnregisterEntityManager::__anon1eacbf6c0f02

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1031 · function

```
FMassDebugger::UnregisterEntityManager::__anon1eacbf6c0f02(const FEnvironment& Item)
```

Лямбда AST · строки 1031–1033

```
1030 Захват лямбды — []
1032 Возвращает Item.IsValid() == false
```

<a id="sym-1458611"></a>

## FMassDebugger::RegisterProcessorDataProvider

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1038 · function

```
void FMassDebugger::RegisterProcessorDataProvider(FName ProviderName,const TSharedRef<FMassEntityManager> & EntityManager,const UE::Mass::Debug::FProcessorProviderFunction & ProviderFunction)
```

AST · строки 1038–1056

```
1040 Объявляет — int32 Index;
1042 Объявляет — UE::TScopeLock ScopeLock(EntityManagerRegistrationLock);
1043 Записывает в Index значение ActiveEnvironments.IndexOfByPredicate([WeakEntityManager = EntityManager->AsWeak()](const FEnvironment& Element) { return Element.EntityManager == WeakEntityManager; })
1048 Если (Index == INDEX_NONE)
1050   Записывает в Index значение RegisterEntityManager(*EntityManager)
1053 Вызывает ActiveEnvironments[Index].ProcessorProviders.FindOrAdd(ProviderName, ProviderFunction)
1055 Вызывает OnProcessorProviderRegistered.Broadcast(ActiveEnvironments[Index])
```

<a id="sym-1458612"></a>

## FMassDebugger::RegisterProcessorDataProvider::__anon1eacbf6c1002

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1044 · function

```
FMassDebugger::RegisterProcessorDataProvider::__anon1eacbf6c1002(const FEnvironment& Element)
```

Лямбда AST · строки 1044–1046

```
1043 Захват лямбды — [WeakEntityManager = EntityManager->AsWeak()]
1045 Возвращает Element.EntityManager == WeakEntityManager
```

<a id="sym-1458613"></a>

## FMassDebugger::FindEnvironmentForEntityManager

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1058 · function

```
FMassDebugger::FEnvironment * FMassDebugger::FindEnvironmentForEntityManager(const FMassEntityManager & EntityManager)
```

AST · строки 1058–1068

```
1060 Перебор — for (FMassDebugger::FEnvironment& Environment : ActiveEnvironments)
1062   Если (Environment.EntityManager.HasSameObject(&EntityManager))
1064     Возвращает &Environment
1067 Возвращает nullptr
```

<a id="sym-1458614"></a>

## FMassDebugger::DoesArchetypeMatchRequirements

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1070 · function

```
bool FMassDebugger::DoesArchetypeMatchRequirements(const FMassArchetypeHandle & ArchetypeHandle,const FMassFragmentRequirements & Requirements,FOutputDevice & OutputDevice)
```

AST · строки 1070–1077

```
1072 Если (const FMassArchetypeData* Archetype = FMassArchetypeHelper::ArchetypeDataFromHandle(ArchetypeHandle))
1074   Возвращает FMassArchetypeHelper::DoesArchetypeMatchRequirements(*Archetype, Requirements, /*bBailOutOnFirstFail=*/false, &OutputDevice)
1076 Возвращает false
```

<a id="sym-1458615"></a>

## FMassDebugger::ShouldProcessorBreak

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1079 · function

```
UE::Mass::Debug::FBreakpointHandle FMassDebugger::ShouldProcessorBreak(const FMassEntityManager & EntityManager,const UMassProcessor * Processor,FMassEntityHandle Entity)
```

AST · строки 1079–1117

```
1081 Если (LIKELY(!UE::Mass::Debug::FBreakpoint::HasBreakpoint()))
1083   Возвращает UE::Mass::Debug::FBreakpointHandle::Invalid()
1086 Объявляет — FEnvironment& ActiveEnvironment = GetActiveEnvironmentChecked(EntityManager);
1088 Если (LIKELY(!ActiveEnvironment.bHasBreakpoint))
1090   Возвращает UE::Mass::Debug::FBreakpointHandle::Invalid()
1093 Объявляет — const bool ProcessorHasBreakpoint = ActiveEnvironment.ProcessorsWithBreakpoints.Contains(Processor);
1095 Если (ProcessorHasBreakpoint)
1097   Объявляет — UE::Mass::Debug::FBreakpointHandle FoundHandle = 0;
1098   Перебор — for (UE::Mass::Debug::FBreakpoint& BreakPoint : ActiveEnvironment.Breakpoints)
1100     Если (BreakPoint.TriggerType == UE::Mass::Debug::FBreakpoint::ETriggerType::ProcessorExecute)
1102       Объявляет — TObjectKey<const UMassProcessor> Proc = BreakPoint.Trigger.Get<TObjectKey<const UMassProcessor>>();
1103       Если (Proc == Processor && BreakPoint.ApplyEntityFilter(EntityManager, Entity))
1105         Операция — ++BreakPoint.HitCount
1106         Если (BreakPoint.bEnabled)
1108           Записывает в UE::Mass::Debug::FBreakpoint::LastBreakpointHandle значение BreakPoint.Handle
1109           Записывает в FoundHandle значение BreakPoint.Handle
1114   Возвращает FoundHandle
1116 Возвращает UE::Mass::Debug::FBreakpointHandle::Invalid()
```

<a id="sym-1458616"></a>

## FMassDebugger::HasAnyProcessorBreakpoints

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1119 · function

```
bool FMassDebugger::HasAnyProcessorBreakpoints(const FMassEntityManager & EntityManager,const UMassProcessor * Processor)
```

AST · строки 1119–1134

```
1121 Если (LIKELY(!UE::Mass::Debug::FBreakpoint::HasBreakpoint()))
1123   Возвращает false
1126 Объявляет — FEnvironment& ActiveEnvironment = GetActiveEnvironmentChecked(EntityManager);
1128 Если (LIKELY(!ActiveEnvironment.bHasBreakpoint))
1130   Возвращает false
1133 Возвращает ActiveEnvironment.ProcessorsWithBreakpoints.Contains(Processor)
```

<a id="sym-1458617"></a>

## FMassDebugger::ShouldBreakOnFragmentWrite

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1136 · function

```
UE::Mass::Debug::FBreakpointHandle FMassDebugger::ShouldBreakOnFragmentWrite(const FMassEntityManager & EntityManager,const UScriptStruct * FragmentType,FMassEntityHandle Entity)
```

AST · строки 1136–1174

```
1138 Если (LIKELY(!UE::Mass::Debug::FBreakpoint::HasBreakpoint()))
1140   Возвращает UE::Mass::Debug::FBreakpointHandle::Invalid()
1143 Объявляет — FEnvironment& ActiveEnvironment = GetActiveEnvironmentChecked(EntityManager);
1145 Если (LIKELY(!ActiveEnvironment.bHasBreakpoint))
1147   Возвращает UE::Mass::Debug::FBreakpointHandle::Invalid()
1150 Объявляет — const bool bFragmentHasBreakpoint = ActiveEnvironment.FragmentsWithBreakpoints.Contains(FragmentType);
1152 Если (bFragmentHasBreakpoint)
1154   Объявляет — UE::Mass::Debug::FBreakpointHandle FoundHandle;
1155   Перебор — for (UE::Mass::Debug::FBreakpoint& BreakPoint : ActiveEnvironment.Breakpoints)
1157     Если (BreakPoint.TriggerType == UE::Mass::Debug::FBreakpoint::ETriggerType::FragmentWrite)
1159       Объявляет — TObjectKey<const UScriptStruct> BreakFragment = BreakPoint.Trigger.Get<TObjectKey<const UScriptStruct>>();
1160       Если (BreakFragment == FragmentType && BreakPoint.ApplyEntityFilter(EntityManager, Entity))
1162         Операция — ++BreakPoint.HitCount
1163         Записывает в UE::Mass::Debug::FBreakpoint::LastBreakpointHandle значение BreakPoint.Handle
1164         Если (BreakPoint.bEnabled)
1166           Записывает в FoundHandle значение BreakPoint.Handle
1171   Возвращает FoundHandle
1173 Возвращает UE::Mass::Debug::FBreakpointHandle::Invalid()
```

<a id="sym-1458618"></a>

## FMassDebugger::FindBreakpoint

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1176 · function

```
UE::Mass::Debug::FBreakpoint * FMassDebugger::FindBreakpoint(const FMassEntityManager & EntityManager,UE::Mass::Debug::FBreakpointHandle Handle)
```

AST · строки 1176–1184

```
1178 Объявляет — FEnvironment* ActiveEnvironment = GetActiveEnvironment(EntityManager);
1179 Если (ActiveEnvironment)
1181   Возвращает ActiveEnvironment->FindBreakpointByHandle(Handle)
1183 Возвращает nullptr
```

<a id="sym-1458619"></a>

## FMassDebugger::GetBreakpoints

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1186 · function

```
TArray<UE::Mass::Debug::FBreakpoint> & FMassDebugger::GetBreakpoints(const FMassEntityManager & EntityManager)
```

Границы Ctags · строки 1186–1190

```
1188 Объявляет — FEnvironment& ActiveEnvironment = GetActiveEnvironmentChecked(EntityManager);
1189 Возвращает ActiveEnvironment.Breakpoints
```

<a id="sym-1458620"></a>

## FMassDebugger::HasAnyFragmentWriteBreakpoints

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1192 · function

```
bool FMassDebugger::HasAnyFragmentWriteBreakpoints(const FMassEntityManager & EntityManager,const UScriptStruct * FragmentType)
```

AST · строки 1192–1212

```
1194 Если (LIKELY(!UE::Mass::Debug::FBreakpoint::HasBreakpoint()))
1196   Возвращает false
1199 Объявляет — FEnvironment& ActiveEnvironment = GetActiveEnvironmentChecked(EntityManager);
1201 Если (LIKELY(!ActiveEnvironment.bHasBreakpoint))
1203   Возвращает false
1206 Если (FragmentType == nullptr)
1208   Возвращает ActiveEnvironment.FragmentsWithBreakpoints.Num() > 0
1211 Возвращает ActiveEnvironment.FragmentsWithBreakpoints.Contains(FragmentType)
```

<a id="sym-1458621"></a>

## FMassDebugger::CreateBreakpoint

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1214 · function

```
UE::Mass::Debug::FBreakpoint & FMassDebugger::CreateBreakpoint(const FMassEntityManager & EntityManager)
```

Границы Ctags · строки 1214–1219

```
1216 Объявляет — FEnvironment& ActiveEnvironment = GetActiveEnvironmentChecked(EntityManager);
1218 Возвращает ActiveEnvironment.Breakpoints.Emplace_GetRef()
```

<a id="sym-1458622"></a>

## FMassDebugger::SetProcessorBreakpoint

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1221 · function

```
void FMassDebugger::SetProcessorBreakpoint(const FMassEntityManager & EntityManager,TNotNull<const UMassProcessor * > Processor,FMassEntityHandle Entity)
```

AST · строки 1221–1242

```
1223 Вызывает UE::Mass::Debug::FNoDebuggerNotification::ConditionallyNotifyUser()
1225 Объявляет — FEnvironment& ActiveEnvironment = GetActiveEnvironmentChecked(EntityManager);
1227 Записывает в ActiveEnvironment.bHasBreakpoint значение true
1228 Записывает в UE::Mass::Debug::FBreakpoint::bHasBreakpoint значение true
1230 Объявляет — UE::Mass::Debug::FBreakpoint& NewBreakpoint = ActiveEnvironment.Breakpoints.Emplace_GetRef();
1231 Записывает в NewBreakpoint.bEnabled значение true
1232 Записывает в NewBreakpoint.TriggerType значение UE::Mass::Debug::FBreakpoint::ETriggerType::ProcessorExecute
1233 Вызывает NewBreakpoint.Trigger.Set<TObjectKey<const UMassProcessor>>(Processor)
1234 Если (Entity.IsSet())
1236   Записывает в NewBreakpoint.FilterType значение UE::Mass::Debug::FBreakpoint::EFilterType::SpecificEntity
1237   Вызывает NewBreakpoint.Filter.Set<FMassEntityHandle>(Entity)
1240 Вызывает ActiveEnvironment.ProcessorsWithBreakpoints.Add(Processor)
1241 Вызывает OnBreakpointsChangedDelegate.Broadcast()
```

<a id="sym-1458623"></a>

## FMassDebugger::SetFragmentWriteBreakpoint

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1244 · function

```
void FMassDebugger::SetFragmentWriteBreakpoint(const FMassEntityManager & EntityManager,TNotNull<const UScriptStruct * > FragmentType,FMassEntityHandle Entity)
```

AST · строки 1244–1265

```
1246 Вызывает UE::Mass::Debug::FNoDebuggerNotification::ConditionallyNotifyUser()
1248 Объявляет — FEnvironment& ActiveEnvironment = GetActiveEnvironmentChecked(EntityManager);
1250 Записывает в ActiveEnvironment.bHasBreakpoint значение true
1251 Записывает в UE::Mass::Debug::FBreakpoint::bHasBreakpoint значение true
1253 Объявляет — UE::Mass::Debug::FBreakpoint& NewBreakpoint = ActiveEnvironment.Breakpoints.Emplace_GetRef();
1254 Записывает в NewBreakpoint.bEnabled значение true
1255 Записывает в NewBreakpoint.TriggerType значение UE::Mass::Debug::FBreakpoint::ETriggerType::FragmentWrite
1256 Вызывает NewBreakpoint.Trigger.Set<TObjectKey<const UScriptStruct>>(FragmentType)
1257 Если (Entity.IsSet())
1259   Записывает в NewBreakpoint.FilterType значение UE::Mass::Debug::FBreakpoint::EFilterType::SpecificEntity
1260   Вызывает NewBreakpoint.Filter.Set<FMassEntityHandle>(Entity)
1263 Вызывает ActiveEnvironment.FragmentsWithBreakpoints.Add(FragmentType)
1264 Вызывает OnBreakpointsChangedDelegate.Broadcast()
```

<a id="sym-1458624"></a>

## FMassDebugger::SetFragmentWriteBreakForSelectedEntity

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1267 · function

```
void FMassDebugger::SetFragmentWriteBreakForSelectedEntity(const FMassEntityManager & EntityManager,TNotNull<const UScriptStruct * > FragmentType)
```

AST · строки 1267–1284

```
1269 Вызывает UE::Mass::Debug::FNoDebuggerNotification::ConditionallyNotifyUser()
1271 Объявляет — FEnvironment& ActiveEnvironment = GetActiveEnvironmentChecked(EntityManager);
1273 Записывает в ActiveEnvironment.bHasBreakpoint значение true
1274 Записывает в UE::Mass::Debug::FBreakpoint::bHasBreakpoint значение true
1276 Объявляет — UE::Mass::Debug::FBreakpoint NewBreakpoint = ActiveEnvironment.Breakpoints.Emplace_GetRef();
1277 Записывает в NewBreakpoint.bEnabled значение true
1278 Записывает в NewBreakpoint.TriggerType значение UE::Mass::Debug::FBreakpoint::ETriggerType::FragmentWrite
1279 Вызывает NewBreakpoint.Trigger.Set<TObjectKey<const UScriptStruct>>(FragmentType)
1280 Записывает в NewBreakpoint.FilterType значение UE::Mass::Debug::FBreakpoint::EFilterType::SelectedEntity
1282 Вызывает ActiveEnvironment.FragmentsWithBreakpoints.Add(FragmentType)
1283 Вызывает OnBreakpointsChangedDelegate.Broadcast()
```

<a id="sym-1458625"></a>

## FMassDebugger::SetBreakpointEnabled

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1286 · function

```
void FMassDebugger::SetBreakpointEnabled(UE::Mass::Debug::FBreakpointHandle Handle,bool bEnable)
```

AST · строки 1286–1300

```
1288 Перебор — for (FEnvironment& Environment : ActiveEnvironments)
1290   Перебор — for (UE::Mass::Debug::FBreakpoint& Breakpoint : Environment.Breakpoints)
1292     Если (Breakpoint.Handle == Handle)
1294       Записывает в Breakpoint.bEnabled значение bEnable
1295       Вызывает OnBreakpointsChangedDelegate.Broadcast()
1296       Завершает вызов без значения
```

<a id="sym-1458626"></a>

## FMassDebugger::ClearProcessorBreakpoint

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1302 · function

```
void FMassDebugger::ClearProcessorBreakpoint(const FMassEntityManager & EntityManager,const UMassProcessor * Processor,FMassEntityHandle Entity)
```

AST · строки 1302–1321

```
1304 Объявляет — FEnvironment& ActiveEnvironment = GetActiveEnvironmentChecked(EntityManager);
1306 Если (ActiveEnvironment.ProcessorsWithBreakpoints.Contains(Processor))
1308   Цикл — for (int EnvironmentIndex = 0; EnvironmentIndex < ActiveEnvironment.Breakpoints.Num(); EnvironmentIndex++)
1310     Объявляет — UE::Mass::Debug::FBreakpoint& Breakpoint = ActiveEnvironment.Breakpoints[EnvironmentIndex];
1312     Если (Breakpoint.TriggerType == UE::Mass::Debug::FBreakpoint::ETriggerType::ProcessorExecute && Breakpoint.Trigger.Get<TObjectKey<const UMassProcessor>>() == Processor && Breakpoint.ApplyEntityFilter(EntityManager, Entity))
1316       Вызывает ActiveEnvironment.Breakpoints.RemoveAt(EnvironmentIndex)
1320 Вызывает OnBreakpointsChangedDelegate.Broadcast()
```

<a id="sym-1458627"></a>

## FMassDebugger::ClearAllProcessorBreakpoints

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1323 · function

```
void FMassDebugger::ClearAllProcessorBreakpoints(const FMassEntityManager & EntityManager,const UMassProcessor * Processor)
```

AST · строки 1323–1339

```
1325 Объявляет — FEnvironment& ActiveEnvironment = GetActiveEnvironmentChecked(EntityManager);
1326 Цикл — for (int EnvironmentIndex = 0; EnvironmentIndex < ActiveEnvironment.Breakpoints.Num(); EnvironmentIndex++)
1328   Объявляет — UE::Mass::Debug::FBreakpoint& Breakpoint = ActiveEnvironment.Breakpoints[EnvironmentIndex];
1330   Если (Breakpoint.TriggerType == UE::Mass::Debug::FBreakpoint::ETriggerType::ProcessorExecute && Breakpoint.Trigger.Get<TObjectKey<const UMassProcessor>>() == Processor)
1333     Вызывает ActiveEnvironment.Breakpoints.RemoveAt(EnvironmentIndex)
1337 Вызывает ActiveEnvironment.ProcessorsWithBreakpoints.Remove(Processor)
1338 Вызывает OnBreakpointsChangedDelegate.Broadcast()
```

<a id="sym-1458628"></a>

## FMassDebugger::ClearFragmentWriteBreak

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1341 · function

```
void FMassDebugger::ClearFragmentWriteBreak(const FMassEntityManager & EntityManager,const UScriptStruct * FragmentType,FMassEntityHandle Entity)
```

AST · строки 1341–1360

```
1343 Объявляет — FEnvironment& ActiveEnvironment = GetActiveEnvironmentChecked(EntityManager);
1345 Если (ActiveEnvironment.FragmentsWithBreakpoints.Contains(FragmentType))
1347   Цикл — for (int EnvironmentIndex = 0; EnvironmentIndex < ActiveEnvironment.Breakpoints.Num(); EnvironmentIndex++)
1349     Объявляет — UE::Mass::Debug::FBreakpoint& Breakpoint = ActiveEnvironment.Breakpoints[EnvironmentIndex];
1351     Если (Breakpoint.TriggerType == UE::Mass::Debug::FBreakpoint::ETriggerType::FragmentWrite && Breakpoint.Trigger.Get<TObjectKey<const UScriptStruct>>() == FragmentType && Breakpoint.ApplyEntityFilter(EntityManager, Entity))
1355       Вызывает ActiveEnvironment.Breakpoints.RemoveAt(EnvironmentIndex)
1359 Вызывает OnBreakpointsChangedDelegate.Broadcast()
```

<a id="sym-1458629"></a>

## FMassDebugger::ClearAllFragmentWriteBreak

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1362 · function

```
void FMassDebugger::ClearAllFragmentWriteBreak(const FMassEntityManager & EntityManager,const UScriptStruct * FragmentType)
```

AST · строки 1362–1378

```
1364 Объявляет — FEnvironment& ActiveEnvironment = GetActiveEnvironmentChecked(EntityManager);
1365 Цикл — for (int EnvironmentIndex = 0; EnvironmentIndex < ActiveEnvironment.Breakpoints.Num(); EnvironmentIndex++)
1367   Объявляет — UE::Mass::Debug::FBreakpoint& Breakpoint = ActiveEnvironment.Breakpoints[EnvironmentIndex];
1369   Если (Breakpoint.TriggerType == UE::Mass::Debug::FBreakpoint::ETriggerType::ProcessorExecute && Breakpoint.Trigger.Get<TObjectKey<const UScriptStruct>>() == FragmentType)
1372     Вызывает ActiveEnvironment.Breakpoints.RemoveAt(EnvironmentIndex)
1376 Вызывает ActiveEnvironment.FragmentsWithBreakpoints.Remove(FragmentType)
1377 Вызывает OnBreakpointsChangedDelegate.Broadcast()
```

<a id="sym-1458630"></a>

## FMassDebugger::ClearAllEntityBreakpoints

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1380 · function

```
void FMassDebugger::ClearAllEntityBreakpoints(const FMassEntityManager & EntityManager,FMassEntityHandle Entity)
```

AST · строки 1380–1397

```
1382 Объявляет — FEnvironment& ActiveEnvironment = GetActiveEnvironmentChecked(EntityManager);
1384 Цикл — for (int EnvironmentIndex = 0; EnvironmentIndex < ActiveEnvironment.Breakpoints.Num(); EnvironmentIndex++)
1386   Объявляет — UE::Mass::Debug::FBreakpoint& Breakpoint = ActiveEnvironment.Breakpoints[EnvironmentIndex];
1388   Объявляет — FMassEntityHandle* BreakHandle = Breakpoint.Filter.TryGet<FMassEntityHandle>();
1389   Если (BreakHandle && *BreakHandle == Entity)
1392     Вызывает ActiveEnvironment.Breakpoints.RemoveAt(EnvironmentIndex)
1396 Вызывает OnBreakpointsChangedDelegate.Broadcast()
```

<a id="sym-1458631"></a>

## FMassDebugger::BreakOnFragmentWriteForSelectedEntity

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1399 · function

```
void FMassDebugger::BreakOnFragmentWriteForSelectedEntity(FName FragmentName)
```

AST · строки 1399–1406

```
1401 Перебор — for (FEnvironment& Environment : ActiveEnvironments)
1403   Вызывает SetFragmentWriteBreakForSelectedEntity(*Environment.EntityManager.Pin(), GetFragmentTypeFromName(FragmentName))
1405 Вызывает OnBreakpointsChangedDelegate.Broadcast()
```

<a id="sym-1458632"></a>

## FMassDebugger::ClearAllBreakpoints

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1408 · function

```
void FMassDebugger::ClearAllBreakpoints()
```

AST · строки 1408–1416

```
1410 Перебор — for (FEnvironment& Environment : ActiveEnvironments)
1412   Вызывает Environment.ClearBreakpoints()
1414 Записывает в UE::Mass::Debug::FBreakpoint::bHasBreakpoint значение false
1415 Вызывает OnBreakpointsChangedDelegate.Broadcast()
```

<a id="sym-1458633"></a>

## FMassDebugger::RemoveBreakpoint

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1418 · function

```
void FMassDebugger::RemoveBreakpoint(UE::Mass::Debug::FBreakpointHandle Handle)
```

AST · строки 1418–1432

```
1420 Перебор — for (FEnvironment& Environment : ActiveEnvironments)
1422   Цикл — for (int EnvironmentIndex = 0; EnvironmentIndex < Environment.Breakpoints.Num(); EnvironmentIndex++)
1424     Если (Environment.Breakpoints[EnvironmentIndex].Handle == Handle)
1426       Вызывает Environment.Breakpoints.RemoveAt(EnvironmentIndex)
1427       Вызывает RefreshBreakpoints()
1428       Завершает вызов без значения
```

<a id="sym-1458634"></a>

## FMassDebugger::ShutdownDebugger

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1434 · function

```
void FMassDebugger::ShutdownDebugger()
```

AST · строки 1434–1444

```
1437 Перебор — for (FEnvironment& Environment : ActiveEnvironments)
1439   Вызывает Environment.ClearBreakpoints()
1441 Записывает в UE::Mass::Debug::FBreakpoint::bHasBreakpoint значение false
1442 Вызывает ActiveEnvironments.Empty()
1443 Вызывает FragmentsByName.Empty()
```

<a id="sym-1458635"></a>

## FMassDebugger::GetFragmentTypeFromName

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1446 · function

```
const UScriptStruct * FMassDebugger::GetFragmentTypeFromName(FName FragmentName)
```

AST · строки 1446–1510

```
1448 Объявляет — const UScriptStruct** FoundType = FragmentsByName.Find(FragmentName);
1449 Если (FoundType)
1451   Возвращает *FoundType
1454 Перебор — for (FEnvironment& Environment : ActiveEnvironments)
1456   Объявляет — TArray<FMassArchetypeHandle> ArchetypeHandles = GetAllArchetypes(*Environment.EntityManager.Pin());
1457   Перебор — for (FMassArchetypeHandle& ArchetypeHandle : ArchetypeHandles)
1459     Объявляет — const FMassArchetypeCompositionDescriptor& Composition = GetArchetypeComposition(ArchetypeHandle);
1461     Объявляет — FMassFragmentBitSet::FIndexIterator It = Composition.DebugGetFragments().GetIndexIterator();
1462     Цикл с условием — while (It)
1464       Объявляет — FName StructName = Composition.DebugGetFragments().DebugGetStructTypeName(*It);
1465       Объявляет — const UScriptStruct* StructType = Composition.DebugGetFragments().GetTypeAtIndex(*It);
1467       Вызывает FragmentsByName.Add(StructName, StructType)
1468       Операция — ++It
1471     Объявляет — FMassChunkFragmentBitSet::FIndexIterator ChunkIt = Composition.DebugGetChunkFragments().GetIndexIterator();
1472     Цикл с условием — while (ChunkIt)
1474       Объявляет — FName StructName = Composition.DebugGetChunkFragments().DebugGetStructTypeName(*ChunkIt);
1475       Объявляет — const UScriptStruct* StructType = Composition.DebugGetChunkFragments().GetTypeAtIndex(*ChunkIt);
1477       Вызывает FragmentsByName.Add(StructName, StructType)
1478       Операция — ++ChunkIt
1481     Объявляет — FMassSharedFragmentBitSet::FIndexIterator SharedFragIt = Composition.DebugGetSharedFragments().GetIndexIterator();
1482     Цикл с условием — while (SharedFragIt)
1484       Объявляет — FName StructName = Composition.DebugGetSharedFragments().DebugGetStructTypeName(*SharedFragIt);
1485       Объявляет — const UScriptStruct* StructType = Composition.DebugGetSharedFragments().GetTypeAtIndex(*SharedFragIt);
1487       Вызывает FragmentsByName.Add(StructName, StructType)
1488       Операция — ++SharedFragIt
1491     Объявляет — FMassConstSharedFragmentBitSet::FIndexIterator ConstSharedFragIt = Composition.DebugGetConstSharedFragments().GetIndexIterator();
1492     Цикл с условием — while (ConstSharedFragIt)
1494       Объявляет — FName StructName = Composition.DebugGetConstSharedFragments().DebugGetStructTypeName(*ConstSharedFragIt);
1495       Объявляет — const UScriptStruct* StructType = Composition.DebugGetConstSharedFragments().GetTypeAtIndex(*ConstSharedFragIt);
1497       Вызывает FragmentsByName.Add(StructName, StructType)
1498       Операция — ++ConstSharedFragIt
1503 Записывает в FoundType значение FragmentsByName.Find(FragmentName)
1504 Если (FoundType)
1506   Возвращает *FoundType
1509 Возвращает nullptr
```

<a id="sym-1458636"></a>

## FMassDebugger::GetFragmentData

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1512 · function

```
TSharedPtr<FStructOnScope> FMassDebugger::GetFragmentData(const FMassEntityManager & EntityManager,const UScriptStruct * FragmentType,FMassEntityHandle Entity)
```

AST · строки 1512–1520

```
1514 Объявляет — TSharedPtr<FStructOnScope> StructOnScope = MakeShared<FStructOnScope>(FragmentType);
1515 Если (GetFragmentData(EntityManager, FragmentType, Entity, StructOnScope))
1517   Возвращает StructOnScope
1519 Возвращает nullptr
```

<a id="sym-1458637"></a>

## FMassDebugger::GetFragmentData

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1522 · function

```
bool FMassDebugger::GetFragmentData(const FMassEntityManager & EntityManager,const UScriptStruct * FragmentType,FMassEntityHandle Entity,TSharedPtr<FStructOnScope> & OutStructData)
```

AST · строки 1522–1545

```
1524 Если (!EntityManager.IsEntityValid(Entity))
1526   Возвращает false
1528 Объявляет — TSharedPtr<FMassArchetypeData> Archetype = EntityManager.DebugGetEntityStorageInterface().GetArchetypeAsShared(Entity.Index);
1529 Если (Archetype.IsValid())
1531   Объявляет — const void* FragmentData = Archetype->GetFragmentDataForEntity(FragmentType, Entity);
1532   Если (FragmentData)
1534     Объявляет — const UStruct* AsUStruct = FragmentType;
1535     Если (OutStructData->GetStruct() != AsUStruct)
1537       Вызывает OutStructData->Initialize(FragmentType)
1540     Вызывает CastChecked<UScriptStruct>(OutStructData->GetStruct())->CopyScriptStruct(OutStructData->GetStructMemory(), FragmentData)
1541     Возвращает true
1544 Возвращает false
```

<a id="sym-1458638"></a>

## FMassDebugger::GetSharedFragmentValues

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1547 · function

```
const FMassArchetypeSharedFragmentValues & FMassDebugger::GetSharedFragmentValues(const FMassEntityManager & EntityManager,FMassEntityHandle Entity)
```

Границы Ctags · строки 1547–1560

```
1549 Если (EntityManager.IsEntityValid(Entity))
1551   Объявляет — TSharedPtr<FMassArchetypeData> Archetype = EntityManager.DebugGetEntityStorageInterface().GetArchetypeAsShared(Entity.Index);
1552   Если (Archetype.IsValid())
1554     Возвращает Archetype->GetSharedFragmentValues(Entity)
1558 Объявляет — static FMassArchetypeSharedFragmentValues Dummy;
1559 Возвращает Dummy
```

<a id="sym-1458639"></a>

## FMassDebugger::GetSharedFragmentData

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1562 · function

```
TSharedPtr<FStructOnScope> FMassDebugger::GetSharedFragmentData(const FMassEntityManager & EntityManager,const UScriptStruct * FragmentType,FMassEntityHandle Entity)
```

AST · строки 1562–1570

```
1564 Объявляет — TSharedPtr<FStructOnScope> StructOnScope = MakeShared<FStructOnScope>(FragmentType);
1565 Если (GetSharedFragmentData(EntityManager, FragmentType, Entity, StructOnScope))
1567   Возвращает StructOnScope
1569 Возвращает nullptr
```

<a id="sym-1458640"></a>

## FMassDebugger::GetSharedFragmentData

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1572 · function

```
bool FMassDebugger::GetSharedFragmentData(const FMassEntityManager & EntityManager,const UScriptStruct * FragmentType,FMassEntityHandle Entity,TSharedPtr<FStructOnScope> & OutStructData)
```

AST · строки 1572–1597

```
1574 Если (!EntityManager.IsEntityValid(Entity))
1576   Возвращает false
1578 Объявляет — TSharedPtr<FMassArchetypeData> Archetype = EntityManager.DebugGetEntityStorageInterface().GetArchetypeAsShared(Entity.Index);
1579 Если (Archetype.IsValid())
1581   Объявляет — const FSharedStruct* SharedFragment = Archetype->GetSharedFragmentValues(Entity).GetSharedFragments().FindByPredicate(FStructTypeEqualOperator(FragmentType));
1582   Объявляет — void* FragmentData = (SharedFragment != nullptr) ? SharedFragment->GetMemory() : nullptr;
1584   Если (FragmentData)
1586     Объявляет — const UStruct* AsUStruct = FragmentType;
1587     Если (OutStructData->GetStruct() != AsUStruct)
1589       Вызывает OutStructData->Initialize(FragmentType)
1592     Вызывает CastChecked<UScriptStruct>(OutStructData->GetStruct())->CopyScriptStruct(OutStructData->GetStructMemory(), FragmentData)
1593     Возвращает true
1596 Возвращает false
```

<a id="sym-1458641"></a>

## FMassDebugger::GetConstSharedFragmentData

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1599 · function

```
TSharedPtr<FStructOnScope> FMassDebugger::GetConstSharedFragmentData(const FMassEntityManager & EntityManager,const UScriptStruct * FragmentType,FMassEntityHandle Entity)
```

AST · строки 1599–1607

```
1601 Объявляет — TSharedPtr<FStructOnScope> StructOnScope = MakeShared<FStructOnScope>(FragmentType);
1602 Если (GetConstSharedFragmentData(EntityManager, FragmentType, Entity, StructOnScope))
1604   Возвращает StructOnScope
1606 Возвращает nullptr
```

<a id="sym-1458642"></a>

## FMassDebugger::GetConstSharedFragmentData

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1609 · function

```
bool FMassDebugger::GetConstSharedFragmentData(const FMassEntityManager & EntityManager,const UScriptStruct * FragmentType,FMassEntityHandle Entity,TSharedPtr<FStructOnScope> & OutStructData)
```

AST · строки 1609–1634

```
1611 Если (!EntityManager.IsEntityValid(Entity))
1613   Возвращает false
1615 Объявляет — TSharedPtr<FMassArchetypeData> Archetype = EntityManager.DebugGetEntityStorageInterface().GetArchetypeAsShared(Entity.Index);
1616 Если (Archetype.IsValid())
1618   Объявляет — const FConstSharedStruct* SharedFragment = Archetype->GetSharedFragmentValues(Entity).GetConstSharedFragments().FindByPredicate(FStructTypeEqualOperator(FragmentType));
1619   Объявляет — const void* FragmentData = (SharedFragment != nullptr) ? SharedFragment->GetMemory() : nullptr;
1621   Если (FragmentData)
1623     Объявляет — const UStruct* AsUStruct = FragmentType;
1624     Если (OutStructData->GetStruct() != AsUStruct)
1626       Вызывает OutStructData->Initialize(FragmentType)
1629     Вызывает CastChecked<UScriptStruct>(OutStructData->GetStruct())->CopyScriptStruct(OutStructData->GetStructMemory(), FragmentData)
1630     Возвращает true
1633 Возвращает false
```

<a id="sym-1458643"></a>

## FMassDebugger::RefreshBreakpoints

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1636 · function

```
void FMassDebugger::RefreshBreakpoints()
```

AST · строки 1636–1663

```
1638 Записывает в UE::Mass::Debug::FBreakpoint::bHasBreakpoint значение false
1640 Перебор — for (FEnvironment& Environment : ActiveEnvironments)
1642   Вызывает Environment.ProcessorsWithBreakpoints.Reset()
1643   Вызывает Environment.FragmentsWithBreakpoints.Reset()
1645   Перебор — for (UE::Mass::Debug::FBreakpoint& BreakPoint : Environment.Breakpoints)
1647     Если (TObjectKey<const UMassProcessor>* BreakProcessor = BreakPoint.Trigger.TryGet<TObjectKey<const UMassProcessor>>())
1649       Вызывает Environment.ProcessorsWithBreakpoints.Add(*BreakProcessor)
1651     Иначе
1651       Если (TObjectKey<const UScriptStruct>* BreakFragment = BreakPoint.Trigger.TryGet<TObjectKey<const UScriptStruct>>())
1653         Вызывает Environment.FragmentsWithBreakpoints.Add(*BreakFragment)
1657   Записывает в Environment.bHasBreakpoint значение Environment.ProcessorsWithBreakpoints.Num() != 0 || Environment.FragmentsWithBreakpoints.Num() != 0
1659   Обновляет UE::Mass::Debug::FBreakpoint::bHasBreakpoint операцией |= с Environment.bHasBreakpoint
1662 Вызывает OnBreakpointsChangedDelegate.Broadcast()
```

<a id="sym-1458644"></a>

## FMassDebugger::GetActiveEnvironmentChecked

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1665 · function

```
FMassDebugger::FEnvironment & FMassDebugger::GetActiveEnvironmentChecked(const FMassEntityManager & EntityManager)
```

Границы Ctags · строки 1665–1675

```
1667 Объявляет — const int32 Index = ActiveEnvironments.IndexOfByPredicate([WeakManager = EntityManager.AsWeak()](const FEnvironment& Element) { return Element.EntityManager == WeakManager; });
1672 Вызывает checkf(Index != INDEX_NONE, TEXT("Mass Debug Environment not found for specified EntitManager"))
1674 Возвращает ActiveEnvironments[Index]
```

<a id="sym-1458645"></a>

## FMassDebugger::GetActiveEnvironmentChecked::__anon1eacbf6c1102

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1668 · function

```
FMassDebugger::GetActiveEnvironmentChecked::__anon1eacbf6c1102(const FEnvironment& Element)
```

Лямбда AST · строки 1668–1670

```
1667 Захват лямбды — [WeakManager = EntityManager.AsWeak()]
1669 Возвращает Element.EntityManager == WeakManager
```

<a id="sym-1458646"></a>

## FMassDebugger::GetActiveEnvironment

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1677 · function

```
FMassDebugger::FEnvironment * FMassDebugger::GetActiveEnvironment(const FMassEntityManager & EntityManager)
```

AST · строки 1677–1690

```
1679 Объявляет — const int32 Index = ActiveEnvironments.IndexOfByPredicate([WeakManager = EntityManager.AsWeak()](const FEnvironment& Element) { return Element.EntityManager == WeakManager; });
1684 Если (Index == INDEX_NONE)
1686   Возвращает nullptr
1689 Возвращает &ActiveEnvironments[Index]
```

<a id="sym-1458647"></a>

## FMassDebugger::GetActiveEnvironment::__anon1eacbf6c1202

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1680 · function

```
FMassDebugger::GetActiveEnvironment::__anon1eacbf6c1202(const FEnvironment& Element)
```

Лямбда AST · строки 1680–1682

```
1679 Захват лямбды — [WeakManager = EntityManager.AsWeak()]
1681 Возвращает Element.EntityManager == WeakManager
```

<a id="sym-1458648"></a>

## FMassDebugger::FEnvironment::FEnvironment

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1692 · function

```
FMassDebugger::FEnvironment::FEnvironment(FMassEntityManager & InEntityManager)
```

Границы Ctags с фрагментами · строки 1692–1708

```
1696 Ветка препроцессора — #if UE_MASS_TRACE_ENABLED
1697   Записывает в TraceStartedDelegateHandle значение FTraceAuxiliary::OnTraceStarted.AddLambda([WeakEntityManager = EntityManager](FTraceAuxiliary::EConnectionType TraceType, const FString& TraceDestination) { if (TSharedPtr<const FMassEntityManager> Manager = WeakEntityManager.Pin()) { ForEachArchetype(*Manager, [](FMassArchetypeHandle ArchetypeHandle) { UE_TRACE_MASS_ARCHETYPE_CREATED(ArchetypeHandle) }); } })
```

<a id="sym-1458649"></a>

## FMassDebugger::FEnvironment::FEnvironment::__anon1eacbf6c1302

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1698 · function

```
FMassDebugger::FEnvironment::FEnvironment::__anon1eacbf6c1302(FTraceAuxiliary::EConnectionType TraceType, const FString& TraceDestination)
```

Лямбда AST с фрагментами · строки 1698–1706

```
1697 Захват лямбды — [WeakEntityManager = EntityManager]
1699 Если (TSharedPtr<const FMassEntityManager> Manager = WeakEntityManager.Pin())
1701   Вызывает ForEachArchetype(*Manager, [](FMassArchetypeHandle ArchetypeHandle) { UE_TRACE_MASS_ARCHETYPE_CREATED(ArchetypeHandle) })
```

<a id="sym-1458650"></a>

## FMassDebugger::FEnvironment::FEnvironment::__anon1eacbf6c1302::__anon1eacbf6c1402

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1702 · function

```
FMassDebugger::FEnvironment::FEnvironment::__anon1eacbf6c1302::__anon1eacbf6c1402(FMassArchetypeHandle ArchetypeHandle)
```

Лямбда AST с фрагментами · строки 1702–1704

```
1701 Захват лямбды — []
1703 Вызывает UE_TRACE_MASS_ARCHETYPE_CREATED(ArchetypeHandle)
```

<a id="sym-1458651"></a>

## FMassDebugger::FEnvironment::~FEnvironment

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1710 · function

```
FMassDebugger::FEnvironment::~FEnvironment()
```

Границы Ctags · строки 1710–1715

```
1712 Ветка препроцессора — #if UE_MASS_TRACE_ENABLED
1713   Вызывает FTraceAuxiliary::OnTraceStarted.Remove(TraceStartedDelegateHandle)
```

<a id="sym-1458652"></a>

## FMassDebugger::FEnvironment::ClearBreakpoints

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1717 · function

```
void FMassDebugger::FEnvironment::ClearBreakpoints()
```

Границы Ctags · строки 1717–1723

```
1719 Вызывает ProcessorsWithBreakpoints.Reset()
1720 Вызывает FragmentsWithBreakpoints.Reset()
1721 Вызывает Breakpoints.Reset()
1722 Записывает в UE::Mass::Debug::FBreakpoint::bHasBreakpoint значение false
```

<a id="sym-1458653"></a>

## FMassDebugger::FEnvironment::FindBreakpointByHandle

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1725 · function

```
UE::Mass::Debug::FBreakpoint * FMassDebugger::FEnvironment::FindBreakpointByHandle(UE::Mass::Debug::FBreakpointHandle Handle)
```

Границы Ctags · строки 1725–1735

```
1727 Перебор — for (UE::Mass::Debug::FBreakpoint& Breakpoint : Breakpoints)
1729   Если (Breakpoint.Handle == Handle)
1731     Возвращает &Breakpoint
1734 Возвращает nullptr
```

<a id="sym-1458654"></a>

## UE::Mass::Debug::GetDebugDrawWorld

Source/Runtime/MassEntity/Private/MassDebugger.cpp, строка 1743 · function

```
UWorld * UE::Mass::Debug::GetDebugDrawWorld(const FMassExecutionContext & Context)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_MASSENTITY_DEBUG → #else
```

Возвращает результат Context.GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1743–1746

```
1745 Возвращает Context.GetWorld()
```

<a id="sym-1458655"></a>

## UE::Mass::Debug::FBreakpoint::DebugBreak

Source/Runtime/MassEntity/Private/MassDebuggerBreakpoints.cpp, строка 16 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void UE::Mass::Debug::FBreakpoint::DebugBreak()
```

AST · строки 16–33

```
18 Объявляет — bool bDisableThisBreakpoint = false;
27 Вызывает UE_DEBUG_BREAK()
29 Если (bDisableThisBreakpoint)
31   Вызывает DisableActiveBreakpoint()
```

<a id="sym-1458656"></a>

## UE::Mass::Debug::FBreakpoint::FBreakpoint

Source/Runtime/MassEntity/Private/MassDebuggerBreakpoints.cpp, строка 39 · function

```
UE::Mass::Debug::FBreakpoint::FBreakpoint()
```

AST · строки 39–42

```
41 Записывает в Handle значение FBreakpointHandle::CreateHandle()
```

<a id="sym-1458657"></a>

## UE::Mass::Debug::FBreakpoint::ApplyEntityFilterByFragments

Source/Runtime/MassEntity/Private/MassDebuggerBreakpoints.cpp, строка 44 · function

```
bool UE::Mass::Debug::FBreakpoint::ApplyEntityFilterByFragments(const TArray<const UScriptStruct * > & Fragments) const
```

AST · строки 44–118

```
46 Выбор ветви — switch (FilterType)
48   Ветка EFilterType::None
49     Возвращает true
51   Ветка EFilterType::SpecificEntity
52     Возвращает false
54   Ветка EFilterType::SelectedEntity
55     Возвращает false
57   Ветка EFilterType::Query
58     Если (const FMassFragmentRequirements* Requirements = Filter.TryGet<FMassFragmentRequirements>())
60       Объявляет — TConstArrayView<FMassFragmentRequirementDescription> FragmentRequirements = Requirements->GetFragmentRequirements();
61       Перебор — for (const FMassFragmentRequirementDescription& FragmentRequirement : FragmentRequirements)
63         Если (FragmentRequirement.Presence == EMassFragmentPresence::All && !Fragments.Contains(FragmentRequirement.StructType))
66           Возвращает false
68         Иначе
68           Если (FragmentRequirement.Presence == EMassFragmentPresence::None && Fragments.Contains(FragmentRequirement.StructType))
71             Возвращает false
75       Объявляет — TConstArrayView<FMassFragmentRequirementDescription> ChunkRequirements = Requirements->GetChunkFragmentRequirements();
76       Перебор — for (const FMassFragmentRequirementDescription& FragmentRequirement : ChunkRequirements)
78         Если (FragmentRequirement.Presence == EMassFragmentPresence::All && !Fragments.Contains(FragmentRequirement.StructType))
81           Возвращает false
83         Иначе
83           Если (FragmentRequirement.Presence == EMassFragmentPresence::None && Fragments.Contains(FragmentRequirement.StructType))
86             Возвращает false
90       Объявляет — const FMassTagBitSet& RequiredAllTagsBitSet = Requirements->GetRequiredAllTags();
91       Объявляет — TArray<const UScriptStruct*> RequiredAllTags;
92       Вызывает RequiredAllTagsBitSet.ExportTypes(RequiredAllTags)
93       Перебор — for (const UScriptStruct* Tag : RequiredAllTags)
95         Если (!Fragments.Contains(Tag))
97           Возвращает false
101       Объявляет — const FMassTagBitSet& BlockedTagsBitSet = Requirements->GetRequiredNoneTags();
102       Объявляет — TArray<const UScriptStruct*> BlockedTags;
103       Вызывает BlockedTagsBitSet.ExportTypes(BlockedTags)
104       Перебор — for (const UScriptStruct* Tag : BlockedTags)
106         Если (Fragments.Contains(Tag))
108           Возвращает false
112     Возвращает false
113   Ветка default
114     Выходит из ближайшего цикла или switch — break;
117 Возвращает true
```

<a id="sym-1458658"></a>

## UE::Mass::Debug::FBreakpoint::ApplyEntityFilterByArchetype

Source/Runtime/MassEntity/Private/MassDebuggerBreakpoints.cpp, строка 120 · function

```
bool UE::Mass::Debug::FBreakpoint::ApplyEntityFilterByArchetype(const FMassArchetypeHandle & ArchetypeHandle) const
```

AST · строки 120–140

```
122 Выбор ветви — switch (FilterType)
124   Ветка EFilterType::None
125     Возвращает true
127   Ветка EFilterType::Query
129     Если (const FMassFragmentRequirements* Requirements = Filter.TryGet<FMassFragmentRequirements>())
131       Возвращает Requirements->DoesArchetypeMatchRequirements(ArchetypeHandle)
133     Возвращает false
135   Ветка default
136     Выходит из ближайшего цикла или switch — break;
139 Возвращает false
```

<a id="sym-1458659"></a>

## UE::Mass::Debug::FBreakpoint::ApplyEntityFilter

Source/Runtime/MassEntity/Private/MassDebuggerBreakpoints.cpp, строка 142 · function

```
bool UE::Mass::Debug::FBreakpoint::ApplyEntityFilter(const FMassEntityManager & EntityManager,const FMassEntityHandle & Entity) const
```

AST · строки 142–181

```
144 Выбор ветви — switch (FilterType)
146   Ветка EFilterType::None
147     Возвращает true
149   Ветка EFilterType::SpecificEntity
151     Если (const FMassEntityHandle* SpecificEntity = Filter.TryGet<FMassEntityHandle>())
153       Возвращает SpecificEntity && (*SpecificEntity == Entity)
155     Возвращает false
158   Ветка EFilterType::SelectedEntity
160     Объявляет — FMassEntityHandle SelectedEntity = FMassDebugger::GetSelectedEntity(EntityManager);
161     Возвращает SelectedEntity == Entity
164   Ветка EFilterType::Query
166     Если (const FMassFragmentRequirements* Requirements = Filter.TryGet<FMassFragmentRequirements>())
168       Объявляет — FMassArchetypeHandle Archetype = EntityManager.GetArchetypeForEntity(Entity);
169       Если (Archetype.IsValid())
171         Возвращает Requirements->DoesArchetypeMatchRequirements(Archetype)
174     Возвращает false
176   Ветка default
177     Выходит из ближайшего цикла или switch — break;
180 Возвращает false
```

<a id="sym-1458660"></a>

## UE::Mass::Debug::FBreakpoint::TriggerTypeToString

Source/Runtime/MassEntity/Private/MassDebuggerBreakpoints.cpp, строка 183 · function

```
FString UE::Mass::Debug::FBreakpoint::TriggerTypeToString(FBreakpoint::ETriggerType InType)
```

AST · строки 183–215

```
185 Выбор ветви — switch (InType)
187   Ветка FBreakpoint::ETriggerType::None
188     Возвращает TEXT("None")
190   Ветка FBreakpoint::ETriggerType::ProcessorExecute
191     Возвращает TEXT("ProcessorExecute")
193   Ветка FBreakpoint::ETriggerType::FragmentWrite
194     Возвращает TEXT("FragmentWrite")
196   Ветка FBreakpoint::ETriggerType::EntityCreate
197     Возвращает TEXT("EntityCreate")
199   Ветка FBreakpoint::ETriggerType::EntityDestroy
200     Возвращает TEXT("EntityDestroy")
202   Ветка FBreakpoint::ETriggerType::FragmentAdd
203     Возвращает TEXT("FragmentAdd")
205   Ветка FBreakpoint::ETriggerType::FragmentRemove
206     Возвращает TEXT("FragmentRemove")
208   Ветка FBreakpoint::ETriggerType::TagAdd
209     Возвращает TEXT("TagAdd")
211   Ветка FBreakpoint::ETriggerType::TagRemove
212     Возвращает TEXT("TagRemove")
214 Возвращает TEXT("UnknownTrigger")
```

<a id="sym-1458661"></a>

## UE::Mass::Debug::FBreakpoint::StringToTriggerType

Source/Runtime/MassEntity/Private/MassDebuggerBreakpoints.cpp, строка 217 · function

```
bool UE::Mass::Debug::FBreakpoint::StringToTriggerType(const FString & InString,FBreakpoint::ETriggerType & OutType)
```

AST · строки 217–266

```
219 Если (InString == TEXT("None"))
221   Записывает в OutType значение FBreakpoint::ETriggerType::None
222   Возвращает true
224 Если (InString == TEXT("ProcessorExecute"))
226   Записывает в OutType значение FBreakpoint::ETriggerType::ProcessorExecute
227   Возвращает true
229 Если (InString == TEXT("FragmentWrite"))
231   Записывает в OutType значение FBreakpoint::ETriggerType::FragmentWrite
232   Возвращает true
234 Если (InString == TEXT("EntityCreate"))
236   Записывает в OutType значение FBreakpoint::ETriggerType::EntityCreate
237   Возвращает true
239 Если (InString == TEXT("EntityDestroy"))
241   Записывает в OutType значение FBreakpoint::ETriggerType::EntityDestroy
242   Возвращает true
244 Если (InString == TEXT("FragmentAdd"))
246   Записывает в OutType значение FBreakpoint::ETriggerType::FragmentAdd
247   Возвращает true
249 Если (InString == TEXT("FragmentRemove"))
251   Записывает в OutType значение FBreakpoint::ETriggerType::FragmentRemove
252   Возвращает true
254 Если (InString == TEXT("TagAdd"))
256   Записывает в OutType значение FBreakpoint::ETriggerType::TagAdd
257   Возвращает true
259 Если (InString == TEXT("TagRemove"))
261   Записывает в OutType значение FBreakpoint::ETriggerType::TagRemove
262   Возвращает true
265 Возвращает false
```

<a id="sym-1458662"></a>

## UE::Mass::Debug::FBreakpoint::FilterTypeToString

Source/Runtime/MassEntity/Private/MassDebuggerBreakpoints.cpp, строка 269 · function

```
FString UE::Mass::Debug::FBreakpoint::FilterTypeToString(FBreakpoint::EFilterType InType)
```

AST · строки 269–287

```
271 Выбор ветви — switch (InType)
273   Ветка FBreakpoint::EFilterType::None
274     Возвращает TEXT("None")
276   Ветка FBreakpoint::EFilterType::SpecificEntity
277     Возвращает TEXT("SpecificEntity")
279   Ветка FBreakpoint::EFilterType::SelectedEntity
280     Возвращает TEXT("SelectedEntity")
282   Ветка FBreakpoint::EFilterType::Query
283     Возвращает TEXT("Query")
286 Возвращает TEXT("UnknownFilter")
```

<a id="sym-1458663"></a>

## UE::Mass::Debug::FBreakpoint::StringToFilterType

Source/Runtime/MassEntity/Private/MassDebuggerBreakpoints.cpp, строка 289 · function

```
bool UE::Mass::Debug::FBreakpoint::StringToFilterType(const FString & InString,FBreakpoint::EFilterType & OutType)
```

AST · строки 289–313

```
291 Если (InString == TEXT("None"))
293   Записывает в OutType значение FBreakpoint::EFilterType::None
294   Возвращает true
296 Если (InString == TEXT("SpecificEntity"))
298   Записывает в OutType значение FBreakpoint::EFilterType::SpecificEntity
299   Возвращает true
301 Если (InString == TEXT("SelectedEntity"))
303   Записывает в OutType значение FBreakpoint::EFilterType::SelectedEntity
304   Возвращает true
306 Если (InString == TEXT("Query"))
308   Записывает в OutType значение FBreakpoint::EFilterType::Query
309   Возвращает true
312 Возвращает false
```

<a id="sym-1458664"></a>

## UE::Mass::Debug::FBreakpoint::CheckDestroyEntityBreakpoints

Source/Runtime/MassEntity/Private/MassDebuggerBreakpoints.cpp, строка 315 · function

```
bool UE::Mass::Debug::FBreakpoint::CheckDestroyEntityBreakpoints(const FMassEntityHandle & Entity)
```

AST · строки 315–353

```
317 Если (LIKELY(!bHasBreakpoint))
319   Возвращает false
322 Перебор — for (const FMassDebugger::FEnvironment& Env : FMassDebugger::GetEnvironments())
324   Если (!Env.bHasBreakpoint)
326     Переходит к следующей итерации — continue;
329   Если (TSharedPtr<const FMassEntityManager> Manager = Env.EntityManager.Pin())
331     Объявляет — bool bShouldBreak = false;
332     Перебор — for (const FBreakpoint& Breakpoint : Env.Breakpoints)
334       Если (Breakpoint.TriggerType == FBreakpoint::ETriggerType::EntityDestroy && Breakpoint.ApplyEntityFilter(*Manager, Entity))
337         Операция — ++Breakpoint.HitCount
338         Если (Breakpoint.bEnabled)
340           Записывает в LastBreakpointHandle значение Breakpoint.Handle
342           Записывает в bShouldBreak значение true
346     Если (bShouldBreak)
348       Возвращает true
352 Возвращает false
```

<a id="sym-1458665"></a>

## UE::Mass::Debug::FBreakpoint::CheckDestroyEntityBreakpoints

Source/Runtime/MassEntity/Private/MassDebuggerBreakpoints.cpp, строка 355 · function

```
bool UE::Mass::Debug::FBreakpoint::CheckDestroyEntityBreakpoints(TConstArrayView<FMassEntityHandle> Entities)
```

AST · строки 355–369

```
357 Если (LIKELY(!bHasBreakpoint))
359   Возвращает false
362 Объявляет — bool ShouldBreak = false;
363 Перебор — for (const FMassEntityHandle& Handle : Entities)
366   Записывает в ShouldBreak значение CheckDestroyEntityBreakpoints(Handle) | ShouldBreak
368 Возвращает ShouldBreak
```

<a id="sym-1458666"></a>

## UE::Mass::Debug::FBreakpoint::CheckFragmentAddBreakpoints

Source/Runtime/MassEntity/Private/MassDebuggerBreakpoints.cpp, строка 371 · function

```
bool UE::Mass::Debug::FBreakpoint::CheckFragmentAddBreakpoints(const FMassEntityHandle & Entity,const UScriptStruct * FragmentType)
```

AST · строки 371–419

```
373 Если (LIKELY(!bHasBreakpoint))
375   Возвращает false
378 Перебор — for (const FMassDebugger::FEnvironment& Env : FMassDebugger::GetEnvironments())
380   Если (!Env.bHasBreakpoint)
382     Переходит к следующей итерации — continue;
385   Если (TSharedPtr<const FMassEntityManager> ManagerPtr = Env.EntityManager.Pin())
387     Если (Env.FragmentsWithBreakpoints.Contains(TObjectKey<const UScriptStruct>(FragmentType)))
389       Объявляет — bool bShouldBreak = false;
391       Перебор — for (const FBreakpoint& Breakpoint : Env.Breakpoints)
393         Если (Breakpoint.TriggerType != FBreakpoint::ETriggerType::FragmentAdd || !Breakpoint.Trigger.IsType<TObjectKey<const UScriptStruct>>())
396           Переходит к следующей итерации — continue;
399         Объявляет — const UScriptStruct* BreakpointFragmentType = Breakpoint.Trigger.Get<TObjectKey<const UScriptStruct>>().ResolveObjectPtr();
401         Если (BreakpointFragmentType == FragmentType && Breakpoint.ApplyEntityFilter(*ManagerPtr, Entity))
403           Операция — ++Breakpoint.HitCount
404           Если (Breakpoint.bEnabled)
406             Записывает в LastBreakpointHandle значение Breakpoint.Handle
407             Записывает в bShouldBreak значение true
411       Если (bShouldBreak)
413         Возвращает true
418 Возвращает false
```

<a id="sym-1458667"></a>

## UE::Mass::Debug::FBreakpoint::CheckFragmentAddBreakpoints

Source/Runtime/MassEntity/Private/MassDebuggerBreakpoints.cpp, строка 421 · function

```
bool UE::Mass::Debug::FBreakpoint::CheckFragmentAddBreakpoints(TConstArrayView<FMassEntityHandle> Entities,const UScriptStruct * FragmentType)
```

AST · строки 421–436

```
423 Если (LIKELY(!bHasBreakpoint))
425   Возвращает false
428 Перебор — for (const FMassEntityHandle& Handle : Entities)
430   Если (FBreakpoint::CheckFragmentAddBreakpoints(Handle, FragmentType))
432     Возвращает true
435 Возвращает false
```

<a id="sym-1458668"></a>

## UE::Mass::Debug::FBreakpoint::CheckFragmentRemoveBreakpoints

Source/Runtime/MassEntity/Private/MassDebuggerBreakpoints.cpp, строка 438 · function

```
bool UE::Mass::Debug::FBreakpoint::CheckFragmentRemoveBreakpoints(const FMassEntityHandle & Handle,const UScriptStruct * FragmentType)
```

AST · строки 438–486

```
440 Если (LIKELY(!bHasBreakpoint))
442   Возвращает false
445 Перебор — for (const FMassDebugger::FEnvironment& Env : FMassDebugger::GetEnvironments())
447   Если (!Env.bHasBreakpoint)
449     Переходит к следующей итерации — continue;
452   Если (TSharedPtr<const FMassEntityManager> ManagerPtr = Env.EntityManager.Pin())
454     Если (Env.FragmentsWithBreakpoints.Contains(TObjectKey<const UScriptStruct>(FragmentType)))
456       Объявляет — bool bShouldBreak = false;
458       Перебор — for (const FBreakpoint& Breakpoint : Env.Breakpoints)
460         Если (Breakpoint.TriggerType != FBreakpoint::ETriggerType::FragmentRemove || !Breakpoint.Trigger.IsType<TObjectKey<const UScriptStruct>>())
463           Переходит к следующей итерации — continue;
466         Объявляет — const UScriptStruct* BreakpointFragmentType = Breakpoint.Trigger.Get<TObjectKey<const UScriptStruct>>().ResolveObjectPtr();
468         Если (BreakpointFragmentType == FragmentType && Breakpoint.ApplyEntityFilter(*ManagerPtr, Handle))
470           Операция — ++Breakpoint.HitCount
471           Если (Breakpoint.bEnabled)
473             Записывает в LastBreakpointHandle значение Breakpoint.Handle
474             Записывает в bShouldBreak значение true
478       Если (bShouldBreak)
480         Возвращает true
485 Возвращает false
```

<a id="sym-1458669"></a>

## UE::Mass::Debug::FBreakpoint::CheckFragmentRemoveBreakpoints

Source/Runtime/MassEntity/Private/MassDebuggerBreakpoints.cpp, строка 488 · function

```
bool UE::Mass::Debug::FBreakpoint::CheckFragmentRemoveBreakpoints(TConstArrayView<FMassEntityHandle> Entities,const UScriptStruct * FragmentType)
```

AST · строки 488–503

```
490 Если (LIKELY(!bHasBreakpoint))
492   Возвращает false
495 Перебор — for (const FMassEntityHandle& Handle : Entities)
497   Если (CheckFragmentRemoveBreakpoints(Handle, FragmentType))
499     Возвращает true
502 Возвращает false
```

<a id="sym-1458670"></a>

## UE::Mass::Debug::FBreakpoint::CheckCreateEntityBreakpoints

Source/Runtime/MassEntity/Private/MassDebuggerBreakpoints.cpp, строка 505 · function

```
bool UE::Mass::Debug::FBreakpoint::CheckCreateEntityBreakpoints(TArray<const UScriptStruct * > Fragments)
```

AST · строки 505–545

```
507 Если (LIKELY(!bHasBreakpoint))
509   Возвращает false
512 Перебор — for (const FMassDebugger::FEnvironment& Env : FMassDebugger::GetEnvironments())
514   Если (!Env.bHasBreakpoint)
516     Переходит к следующей итерации — continue;
519   Объявляет — bool bShouldBreak = false;
521   Перебор — for (const FBreakpoint& Breakpoint : Env.Breakpoints)
523     Если (Breakpoint.TriggerType != FBreakpoint::ETriggerType::EntityCreate)
525       Переходит к следующей итерации — continue;
528     Если (Breakpoint.ApplyEntityFilterByFragments(Fragments))
530       Операция — ++Breakpoint.HitCount
531       Если (Breakpoint.bEnabled)
533         Записывает в LastBreakpointHandle значение Breakpoint.Handle
534         Записывает в bShouldBreak значение true
538   Если (bShouldBreak)
540     Возвращает true
544 Возвращает false
```

<a id="sym-1458671"></a>

## UE::Mass::Debug::FBreakpoint::CheckCreateEntityBreakpoints

Source/Runtime/MassEntity/Private/MassDebuggerBreakpoints.cpp, строка 547 · function

```
bool UE::Mass::Debug::FBreakpoint::CheckCreateEntityBreakpoints(const FMassArchetypeHandle & ArchetypeHandle)
```

AST · строки 547–587

```
549 Если (LIKELY(!bHasBreakpoint))
551   Возвращает false
554 Перебор — for (const FMassDebugger::FEnvironment& Env : FMassDebugger::GetEnvironments())
556   Если (!Env.bHasBreakpoint)
558     Переходит к следующей итерации — continue;
561   Объявляет — bool bShouldBreak = false;
563   Перебор — for (const FBreakpoint& Breakpoint : Env.Breakpoints)
565     Если (Breakpoint.TriggerType != FBreakpoint::ETriggerType::EntityCreate)
567       Переходит к следующей итерации — continue;
570     Если (Breakpoint.ApplyEntityFilterByArchetype(ArchetypeHandle))
572       Операция — ++Breakpoint.HitCount
573       Если (Breakpoint.bEnabled)
575         Записывает в LastBreakpointHandle значение Breakpoint.Handle
576         Записывает в bShouldBreak значение true
580   Если (bShouldBreak)
582     Возвращает true
586 Возвращает false
```

<a id="sym-1458672"></a>

## UE::Mass::Debug::FBreakpoint::DisableActiveBreakpoint

Source/Runtime/MassEntity/Private/MassDebuggerBreakpoints.cpp, строка 589 · function

```
void UE::Mass::Debug::FBreakpoint::DisableActiveBreakpoint()
```

Передаёт управление FMassDebugger::SetBreakpointEnabled с аргументами LastBreakpointHandle, false. Сам вызов записан как отдельная инструкция.

AST · строки 589–592

```
591 Вызывает FMassDebugger::SetBreakpointEnabled(LastBreakpointHandle, false)
```

<a id="sym-1458673"></a>

## DEFINE_TYPEBITSET

Source/Runtime/MassEntity/Private/MassElement.cpp, строка 5 · prototype

```
DEFINE_TYPEBITSET(FMassExternalSubsystemBitSet)
```

[Одноимённые определения макроса](macros.md#macro-453)

<a id="sym-1458674"></a>

## UE::Mass::DEFINE_TYPEBITSET

Source/Runtime/MassEntity/Private/MassElement.cpp, строка 9 · prototype

```
UE::Mass::DEFINE_TYPEBITSET(FElementBitSetBase)
```

[Одноимённые определения макроса](macros.md#macro-453)

<a id="sym-1458675"></a>

## UE::Mass::FElementBitSet::OnTypeRegistered

Source/Runtime/MassEntity/Private/MassElement.cpp, строка 17 · function

```
void UE::Mass::FElementBitSet::OnTypeRegistered(const TNotNull<const UStruct * > Type,int32 Index)
```

AST · строки 17–39

```
19 Объявляет — const EElementType ElementType = DetermineElementType(Type);
20 Вызывает GetTypeBitArray(ElementType).AddAtIndex(Index)
22 Выбор ветви — switch (ElementType)
24   Ветка EElementType::Fragment
24     Операция — [[fallthrough]];
25   Ветка EElementType::Tag
26     Вызывает AllFragmentsAndTagsBitSet.AddAtIndex(Index)
27     Если (IsSparse(Type))
29       Вызывает AllSparseElementsBitSet.AddAtIndex(Index)
31     Выходит из ближайшего цикла или switch — break;
32   Ветка EElementType::ChunkFragment
33     Выходит из ближайшего цикла или switch — break;
34   Ветка EElementType::SharedFragment
34     Операция — [[fallthrough]];
35   Ветка EElementType::ConstSharedFragment
36     Вызывает AllSharedFragmentsBitSet.AddAtIndex(Index)
37     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1458676"></a>

## UE::Mass::FElementBitSet::OnModuleInitialized

Source/Runtime/MassEntity/Private/MassElement.cpp, строка 41 · function

```
void UE::Mass::FElementBitSet::OnModuleInitialized()
```

AST · строки 41–57

```
43 Объявляет — FStructTracker& Tracker = FElementBitSetBaseStructTrackerWrapper::StructTracker;
44 Записывает в OnTypeRegisteredDelegateHandle значение Tracker.OnTypeRegistered.AddStatic(&FElementBitSet::OnTypeRegistered)
48 Объявляет — const int32 NumTypes = Tracker.Num();
49 Цикл — for (int32 Index = 0; Index < NumTypes; ++Index)
51   Если (const UStruct* Type = Tracker.GetStructType(Index))
54     Вызывает OnTypeRegistered(Type, Index)
```

<a id="sym-1458677"></a>

## UE::Mass::Private::FEntityBuilderHelper::AppendFromEntity

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 44 · function

```
void UE::Mass::Private::FEntityBuilderHelper::AppendFromEntity(FEntityBuilder & Builder,const FMassEntityHandle SourceEntityHandle,const FMassArchetypeCompositionDescriptor & ArchetypeComposition)
```

AST · строки 44–65

```
46 Объявляет — auto SourceContainer = ArchetypeComposition.GetContainer<T>();
47 Объявляет — TArray<FInstancedStruct>& ElementInstanceContainer = Builder.GetInstancedStructContainerInternal<T>();
51 Цикл — for (auto Iterator = SourceContainer.GetIndexIterator(); Iterator; ++Iterator)
54   Объявляет — TNotNull<const UScriptStruct*> ElementType = SourceContainer.GetTypeAtIndex(*Iterator);
55   Объявляет — const int32 FoundIndex = ElementInstanceContainer.IndexOfByPredicate([&ElementType](const FInstancedStruct& ExistingElement) { return ExistingElement.GetScriptStruct() == ElementType; });
59   Если (FoundIndex != INDEX_NONE)
61     Вызывает ElementInstanceContainer.RemoveAtSwap(FoundIndex, EAllowShrinking::No)
64 Вызывает CopyFromEntity<T>(Builder, SourceEntityHandle, ArchetypeComposition)
```

<a id="sym-1458678"></a>

## UE::Mass::Private::FEntityBuilderHelper::AppendFromEntity::__anon274c3bcb0302

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 56 · function

```
UE::Mass::Private::FEntityBuilderHelper::AppendFromEntity::__anon274c3bcb0302(const FInstancedStruct& ExistingElement)
```

Лямбда AST · строки 56–58

```
55 Захват лямбды — [&ElementType]
57 Возвращает ExistingElement.GetScriptStruct() == ElementType
```

<a id="sym-1458679"></a>

## UE::Mass::Private::FEntityBuilderHelper::CopyFromEntity

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 68 · function

```
void UE::Mass::Private::FEntityBuilderHelper::CopyFromEntity(FEntityBuilder & Builder,const FMassEntityHandle SourceEntityHandle,const FMassArchetypeCompositionDescriptor & ArchetypeComposition)
```

AST · строки 68–85

```
70 Объявляет — auto SourceContainer = ArchetypeComposition.GetContainer<T>();
71 Объявляет — TArray<FInstancedStruct>& ElementInstanceContainer = Builder.GetInstancedStructContainerInternal<T>();
73 Вызывает ElementInstanceContainer.Reserve(ElementInstanceContainer.Num() + SourceContainer.CountStoredTypes())
75 Цикл — for (auto Iterator = SourceContainer.GetIndexIterator(); Iterator; ++Iterator)
78   Объявляет — TNotNull<const UScriptStruct*> Type = SourceContainer.GetTypeAtIndex(*Iterator);
79   Объявляет — FConstStructView SourceElementView = Builder.EntityManager->GetElementDataStruct<T>(SourceEntityHandle, Type);
82   Вызывает checkSlow(SourceElementView.IsValid())
83   Вызывает ElementInstanceContainer.Emplace(SourceElementView)
```

<a id="sym-1458680"></a>

## UE::Mass::Private::CheckStructContainer

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 90 · function

```
bool UE::Mass::Private::CheckStructContainer(TConstArrayView<TWrapper> Container,const TBitset & Bitset,const UObject * LogOwner)
```

AST · строки 90–113

```
92 Объявляет — bool bIssuesFound = false;
94 Перебор — for (const TWrapper& Element : Container)
96   Если (Mass::IsA<TElement>(Element.GetScriptStruct()))
98     Если (Bitset.Contains(Element.GetScriptStruct()) == false)
100       Записывает в bIssuesFound значение true
101       Вызывает UE_VLOG_UELOG(LogOwner, LogMass, Error, TEXT("%hs: input Composition doesn't contain %s"), __FUNCTION__, *GetNameSafe(Element.GetScriptStruct()))
104   Иначе
106     Записывает в bIssuesFound значение true
107     Вызывает UE_VLOG_UELOG(LogOwner, LogMass, Error, TEXT("%hs: %s is not a valid %s type") , __FUNCTION__, *GetNameSafe(Element.GetScriptStruct()), *TElement::StaticStruct()->GetName())
112 Возвращает bIssuesFound
```

<a id="sym-1458681"></a>

## UE::Mass::Private::ValidateMakeInput

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 115 · function

```
bool UE::Mass::Private::ValidateMakeInput(const TSharedRef<FMassEntityManager> & InEntityManager,const FMassArchetypeCompositionDescriptor & Composition,TConstArrayView<FInstancedStruct> InitialFragmentValues,TConstArrayView<FConstSharedStruct> ConstSharedFragments,TConstArrayView<FSharedStruct> SharedFragments)
```

AST · строки 115–124

```
118 Объявляет — const UObject* LogOwner = InEntityManager->GetOwner();
119 Объявляет — bool bIssuesFound = CheckStructContainer<FMassFragment>(InitialFragmentValues, Composition.GetElementsBitSet(), LogOwner);
120 Обновляет bIssuesFound операцией |= с CheckStructContainer<FMassConstSharedFragment>(ConstSharedFragments, Composition.GetElementsBitSet(), LogOwner)
121 Обновляет bIssuesFound операцией |= с CheckStructContainer<FMassSharedFragment>(SharedFragments, Composition.GetElementsBitSet(), LogOwner)
123 Возвращает !bIssuesFound
```

<a id="sym-1458682"></a>

## UE::Mass::FEntityBuilder::FEntityBuilder

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 131 · function

```
UE::Mass::FEntityBuilder::FEntityBuilder(FMassEntityManager & InEntityManager)
```

AST · строки 131–135

```
132 Инициализирует — : EntityManager(InEntityManager.AsShared()) , bForceDeferred(UE::Mass::Tweakable::bForceDeferredEntityBuilderCommit)
134 Пустое тело функции.
```

<a id="sym-1458683"></a>

## UE::Mass::FEntityBuilder::FEntityBuilder

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 137 · function

```
UE::Mass::FEntityBuilder::FEntityBuilder(const TSharedRef<FMassEntityManager> & InEntityManager)
```

AST · строки 137–142

```
138 Инициализирует — : EntityManager(InEntityManager) , bForceDeferred(UE::Mass::Tweakable::bForceDeferredEntityBuilderCommit)
140 Пустое тело функции.
```

<a id="sym-1458684"></a>

## UE::Mass::FEntityBuilder::FEntityBuilder

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 144 · function

```
UE::Mass::FEntityBuilder::FEntityBuilder(const FEntityBuilder & Other)
```

AST · строки 144–148

```
145 Инициализирует — : EntityManager(Other.EntityManager)
147 Записывает в *this значение Other
```

<a id="sym-1458685"></a>

## UE::Mass::FEntityBuilder::operator =

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 150 · function

```
FEntityBuilder & UE::Mass::FEntityBuilder::operator =(const FEntityBuilder & Other)
```

Границы Ctags · строки 150–179

```
152 Если (testableEnsureMsgf(Other.IsValid(), TEXT("Copying invalid entity builder instances is not supported")))
157   Если (EntityManager != Other.EntityManager)
159     Вызывает ConditionallyReleaseEntityHandle()
160     Записывает в EntityManager значение Other.EntityManager
164   Иначе
164     Если (State == EState::Committed)
166       Вызывает EntityHandle.Reset()
169   Записывает в Composition значение Other.Composition
170   Записывает в Fragments значение Other.Fragments
171   Записывает в SharedFragments значение Other.SharedFragments
172   Записывает в ConstSharedFragments значение Other.ConstSharedFragments
174   Записывает в State значение Composition.IsEmpty() ? EState::Empty : EState::ReadyToCommit
175   Записывает в bForceDeferred значение Other.bForceDeferred
178 Возвращает *this
```

<a id="sym-1458686"></a>

## UE::Mass::FEntityBuilder::operator =

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 181 · function

```
FEntityBuilder & UE::Mass::FEntityBuilder::operator =(FEntityBuilder && Other)
```

Границы Ctags · строки 181–222

```
183 Если (testableEnsureMsgf(Other.IsValid(), TEXT("Copying invalid entity builder instances is not supported")))
188   Если (EntityManager != Other.EntityManager)
190     Вызывает ConditionallyReleaseEntityHandle()
191     Записывает в EntityManager значение MoveTemp(Other.EntityManager)
193   Записывает в Fragments значение MoveTemp(Other.Fragments)
194   Записывает в SharedFragments значение MoveTemp(Other.SharedFragments)
195   Записывает в ConstSharedFragments значение MoveTemp(Other.ConstSharedFragments)
198   Если (HasReservedEntityHandle())
200     Если (Other.HasReservedEntityHandle())
202       Вызывает ConditionallyReleaseEntityHandle()
203       Записывает в EntityHandle значение Other.EntityHandle
205     Записывает в State значение (Other.State == EState::Committed) ? EState::ReadyToCommit // we have a reserved entity at hand, we can Commit again : Other.State
209   Иначе
212     Записывает в EntityHandle значение Other.EntityHandle
213     Записывает в State значение Other.State
215   Записывает в bForceDeferred значение Other.bForceDeferred
217   Вызывает Other.EntityHandle.Reset()
218   Записывает в Other.State значение EState::Invalid
221 Возвращает *this
```

<a id="sym-1458687"></a>

## UE::Mass::FEntityBuilder::~FEntityBuilder

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 224 · function

```
UE::Mass::FEntityBuilder::~FEntityBuilder()
```

Передаёт управление ConditionallyReleaseEntityHandle без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 224–227

```
226 Вызывает ConditionallyReleaseEntityHandle()
```

<a id="sym-1458688"></a>

## UE::Mass::FEntityBuilder::Make

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 229 · function

```
FEntityBuilder UE::Mass::FEntityBuilder::Make(const TSharedRef<FMassEntityManager> & InEntityManager,const FMassArchetypeCompositionDescriptor & Composition,TConstArrayView<FInstancedStruct> InitialFragmentValues,TConstArrayView<FConstSharedStruct> ConstSharedFragments,TConstArrayView<FSharedStruct> SharedFragments)
```

AST · строки 229–248

```
232 Объявляет — FEntityBuilder Builder(InEntityManager);
234 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
235   Если (Debug::bValidateEntityBuilderMakeInput)
237     Вызывает ensureMsgf(Private::ValidateMakeInput(InEntityManager, Composition, InitialFragmentValues, ConstSharedFragments, SharedFragments) , TEXT("%hs: failed input validation. See log for details."), __FUNCTION__)
242 Записывает в Builder.Composition значение Composition
243 Записывает в Builder.Fragments значение InitialFragmentValues
244 Записывает в Builder.SharedFragments значение SharedFragments
245 Записывает в Builder.ConstSharedFragments значение ConstSharedFragments
247 Возвращает Builder
```

<a id="sym-1458689"></a>

## UE::Mass::FEntityBuilder::Make

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 250 · function

```
FEntityBuilder UE::Mass::FEntityBuilder::Make(const TSharedRef<FMassEntityManager> & InEntityManager,const FMassArchetypeCompositionDescriptor & Composition,TArray<FInstancedStruct> && InitialFragmentValues,TArray<FConstSharedStruct> && ConstSharedFragments,TArray<FSharedStruct> && SharedFragments)
```

AST · строки 250–272

```
256 Объявляет — FEntityBuilder Builder(InEntityManager);
258 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
259   Если (Debug::bValidateEntityBuilderMakeInput)
261     Вызывает ensureMsgf(Private::ValidateMakeInput(InEntityManager, Composition, InitialFragmentValues, ConstSharedFragments, SharedFragments) , TEXT("%hs: failed input validation. See log for details."), __FUNCTION__)
266 Записывает в Builder.Composition значение Composition
267 Записывает в Builder.Fragments значение InitialFragmentValues
268 Вызывает Builder.SharedFragments.Append(Forward<TArray<FSharedStruct>>(SharedFragments))
269 Вызывает Builder.ConstSharedFragments.Append(Forward<TArray<FConstSharedStruct>>(ConstSharedFragments))
271 Возвращает Builder
```

<a id="sym-1458690"></a>

## UE::Mass::FEntityBuilder::Commit

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 274 · function

```
FMassEntityHandle UE::Mass::FEntityBuilder::Commit()
```

AST · строки 274–316

```
278 Если (!testableEnsureMsgf(State != EState::Committed, TEXT("Trying to commit an already committed EntityBuilder. This request will be ignored.")))
280   Возвращает EntityHandle
282 Если (Composition.IsEmpty())
284   Вызывает UE_VLOG_UELOG(EntityManager->GetOwner(), LogMass, Warning, TEXT("%hs: Attempting to commit while no composition has been configured."), __FUNCTION__)
285   Вызывает UE_CVLOG_UELOG(EntityHandle.IsValid(), EntityManager->GetOwner(), LogMass, Error, TEXT("Failing to commit while the entity handle has already been reserved."))
286   Возвращает FMassEntityHandle()
289 Вызывает CacheEntityHandle()
290 Вызывает CacheSharedFragmentValue()
291 Вызывает CacheArchetypeHandle()
293 Если (bForceDeferred || EntityManager->IsProcessing())
296   Вызывает EntityManager->Defer().PushCommand<FMassDeferredCreateCommand>( [ReservedEntityHandle = EntityHandle, SharedFragmentValues = CachedSharedFragmentValues , ArchetypeHandle = CachedArchetypeHandle, FragmentsCopy = Fragments , RelationsParams = RelationsParams , CompositionBitSet = Composition.GetElementsBitSet()](FMassEntityManager& Manager) { FEntityBuilder::CreateEntityImpl(Manager, ReservedEntityHandle, ArchetypeHandle , SharedFragmentValues, FragmentsCopy, RelationsParams, CompositionBitSet); })
306 Иначе
309   Вызывает CreateEntityImpl(*EntityManager, EntityHandle, CachedArchetypeHandle, CachedSharedFragmentValues , Fragments, RelationsParams, Composition.GetElementsBitSet())
313 Записывает в State значение EState::Committed
315 Возвращает EntityHandle
```

<a id="sym-1458691"></a>

## UE::Mass::FEntityBuilder::Commit::__anon274c3bcb0402

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 301 · function

```
UE::Mass::FEntityBuilder::Commit::__anon274c3bcb0402(FMassEntityManager& Manager)
```

Лямбда AST · строки 301–304

```
297 Захват лямбды — [ReservedEntityHandle = EntityHandle, SharedFragmentValues = CachedSharedFragmentValues , ArchetypeHandle = CachedArchetypeHandle, FragmentsCopy = Fragments , RelationsParams = RelationsParams , CompositionBitSet = Composition.GetElementsBitSet()]
302 Вызывает FEntityBuilder::CreateEntityImpl(Manager, ReservedEntityHandle, ArchetypeHandle , SharedFragmentValues, FragmentsCopy, RelationsParams, CompositionBitSet)
```

<a id="sym-1458692"></a>

## UE::Mass::FEntityBuilder::CreateEntityImpl

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 318 · function

```
void UE::Mass::FEntityBuilder::CreateEntityImpl(FMassEntityManager & EntityManager,FMassEntityHandle EntityHandle,const FMassArchetypeHandle & ArchetypeHandle,const FMassArchetypeSharedFragmentValues & SharedFragmentValues,const TConstArrayView<FInstancedStruct> Fragments,TConstArrayView<FPendingRelationParams> RelationsParams,const FMassElementBitSet & CompositionBitSet)
```

AST · строки 318–350

```
325 Объявляет — TSharedRef<FMassEntityManager::FEntityCreationContext> CreationContext = EntityManager.GetOrMakeCreationContext();
327 Вызывает EntityManager.BuildEntity(EntityHandle, ArchetypeHandle, SharedFragmentValues)
328 Вызывает EntityManager.SetEntityFragmentValues(EntityHandle, Fragments)
330 Объявляет — FMassElementBitSet SparseElements = CompositionBitSet & FMassElementBitSet::GetAllSparseElements();
331 Если (SparseElements.IsEmpty() == false)
333   Вызывает EntityManager.AddSparseElementsToEntity(EntityHandle, SparseElements)
336 Перебор — for (const FPendingRelationParams& Relation : RelationsParams)
338   Выбор ветви — switch (Relation.OtherEntityRole)
340     Ветка ERelationRole::Subject
341       Вызывает EntityManager.GetRelationManager().CreateRelationInstance(Relation.RelationTypeHandle, Relation.OtherEntity, EntityHandle)
342       Выходит из ближайшего цикла или switch — break;
343     Ветка ERelationRole::Object
344       Вызывает EntityManager.GetRelationManager().CreateRelationInstance(Relation.RelationTypeHandle, EntityHandle, Relation.OtherEntity)
345       Выходит из ближайшего цикла или switch — break;
346     Ветка default
347       Вызывает ensureMsgf(false, TEXT("Unhandled value %s"), *LexToString(Relation.OtherEntityRole))
```

<a id="sym-1458693"></a>

## UE::Mass::FEntityBuilder::CommitAndReprepare

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 352 · function

```
FMassEntityHandle UE::Mass::FEntityBuilder::CommitAndReprepare()
```

AST · строки 352–357

```
354 Объявляет — FMassEntityHandle CreatedEntity = Commit();
355 Вызывает Reprepare()
356 Возвращает CreatedEntity
```

<a id="sym-1458694"></a>

## UE::Mass::FEntityBuilder::Reprepare

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 359 · function

```
void UE::Mass::FEntityBuilder::Reprepare()
```

AST · строки 359–366

```
361 Если (ensureMsgf(State == EState::Committed, TEXT("Expected to be called only on Committed builders")))
363   Вызывает EntityHandle.Reset()
364   Записывает в State значение EState::ReadyToCommit
```

<a id="sym-1458695"></a>

## UE::Mass::FEntityBuilder::Reset

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 368 · function

```
void UE::Mass::FEntityBuilder::Reset(const bool bReleaseEntityHandleIfReserved)
```

AST · строки 368–387

```
370 Если (bReleaseEntityHandleIfReserved)
372   Вызывает ConditionallyReleaseEntityHandle()
375 Если (State != EState::Empty)
377   Вызывает InvalidateCachedData()
379   Записывает в State значение EState::Empty
381   Вызывает Composition.Reset()
382   Вызывает Fragments.Reset()
383   Вызывает SharedFragments.Reset()
384   Вызывает ConstSharedFragments.Reset()
385   Вызывает RelationsParams.Reset()
```

<a id="sym-1458696"></a>

## UE::Mass::FEntityBuilder::SetReservedEntityHandle

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 389 · function

```
bool UE::Mass::FEntityBuilder::SetReservedEntityHandle(const FMassEntityHandle ReservedEntityHandle)
```

AST · строки 389–404

```
391 Если (!ensureMsgf(ReservedEntityHandle.IsValid() && EntityManager->IsEntityReserved(ReservedEntityHandle), TEXT("Input ReservedEntityHandle is expected to be valid and represent a reserved entity")))
393   Возвращает false
396 Если (EntityHandle.IsValid() && EntityManager->IsEntityReserved(EntityHandle))
398   Вызывает checkf(IsCommitted() == false, TEXT("We only expect to be here when the entity builder has not been `Committed` yet"))
399   Вызывает EntityManager->ReleaseReservedEntity(EntityHandle)
402 Записывает в EntityHandle значение ReservedEntityHandle
403 Возвращает true
```

<a id="sym-1458697"></a>

## UE::Mass::FEntityBuilder::AppendDataFromEntity

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 406 · function

```
bool UE::Mass::FEntityBuilder::AppendDataFromEntity(const FMassEntityHandle SourceEntityHandle,EIncludeSparseElements IncludeSparseElements)
```

AST · строки 406–464

```
408 Если (!testableEnsureMsgf(EntityManager->IsEntityActive(SourceEntityHandle) , TEXT("%hs expecting a valid, built entity as input"), __FUNCTION__))
411   Возвращает false
413 Если (State == EState::Empty)
416   Возвращает CopyDataFromEntity(SourceEntityHandle, IncludeSparseElements)
419 Вызывает InvalidateCachedData()
423 Если (IncludeSparseElements == EIncludeSparseElements::Yes)
425   Объявляет — const FMassElementBitSet SparseElements = EntityManager->GetSparseElementsBitSetForEntity(SourceEntityHandle);
426   Объявляет — const FMassElementBitSet SparseFragments = SparseElements & FMassElementBitSet::GetTypeBitArray(UE::Mass::EElementType::Fragment);
427   Цикл — for (FMassElementBitSet::FIndexIterator It = SparseFragments.GetIndexIterator(); It; ++It)
429     Объявляет — const UScriptStruct* SparseElementType = FMassElementBitSet::GetTypeAtIndex(*It);
430     Вызывает CA_ASSUME(SparseElementType)
431     Объявляет — const FConstStructView FragmentInstance = EntityManager->GetSparseElementDataForEntity(SparseElementType, SourceEntityHandle);
433     Если (Composition.GetElementsBitSet().IsBitSet(*It))
436       Объявляет — FInstancedStruct* ExistingStruct = Fragments.FindByPredicate([&SparseElementType](const FInstancedStruct& Element) { return Element.GetScriptStruct() == SparseElementType; });
440       Если (ExistingStruct)
442         Записывает в *ExistingStruct значение FragmentInstance
443         Переходит к следующей итерации — continue;
447     Вызывает Fragments.Emplace(FragmentInstance)
449   Обновляет Composition.GetElementsBitSet() операцией += с SparseElements
452 Объявляет — const FMassArchetypeHandle ArchetypeHandle = EntityManager->GetArchetypeForEntity(SourceEntityHandle);
453 Объявляет — const FMassArchetypeCompositionDescriptor& ArchetypeComposition = EntityManager->GetArchetypeComposition(ArchetypeHandle);
455 Вызывает Private::FEntityBuilderHelper::AppendFromEntity<FMassFragment>(*this, SourceEntityHandle, ArchetypeComposition)
456 Вызывает Private::FEntityBuilderHelper::AppendFromEntity<FMassSharedFragment>(*this, SourceEntityHandle, ArchetypeComposition)
457 Вызывает Private::FEntityBuilderHelper::AppendFromEntity<FMassConstSharedFragment>(*this, SourceEntityHandle, ArchetypeComposition)
459 Вызывает Composition.Append(ArchetypeComposition)
461 Записывает в State значение Composition.IsEmpty() ? EState::Empty : EState::ReadyToCommit
463 Возвращает true
```

<a id="sym-1458698"></a>

## UE::Mass::FEntityBuilder::AppendDataFromEntity::__anon274c3bcb0502

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 437 · function

```
UE::Mass::FEntityBuilder::AppendDataFromEntity::__anon274c3bcb0502(const FInstancedStruct& Element)
```

Лямбда AST · строки 437–439

```
436 Захват лямбды — [&SparseElementType]
438 Возвращает Element.GetScriptStruct() == SparseElementType
```

<a id="sym-1458699"></a>

## UE::Mass::FEntityBuilder::CopyDataFromEntity

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 466 · function

```
bool UE::Mass::FEntityBuilder::CopyDataFromEntity(const FMassEntityHandle SourceEntityHandle,EIncludeSparseElements IncludeSparseElements)
```

AST · строки 466–504

```
468 Если (!testableEnsureMsgf(EntityManager->IsEntityActive(SourceEntityHandle) , TEXT("%hs expecting a valid, built entity as input"), __FUNCTION__))
471   Возвращает false
474 Вызывает Reset(/*bReleaseEntityHandleIfReserved=*/false)
476 Объявляет — const FMassArchetypeHandle ArchetypeHandle = EntityManager->GetArchetypeForEntity(SourceEntityHandle);
477 Объявляет — const FMassArchetypeCompositionDescriptor& ArchetypeComposition = EntityManager->GetArchetypeComposition(ArchetypeHandle);
479 Вызывает Private::FEntityBuilderHelper::CopyFromEntity<FMassFragment>(*this, SourceEntityHandle, ArchetypeComposition)
480 Вызывает Private::FEntityBuilderHelper::CopyFromEntity<FMassSharedFragment>(*this, SourceEntityHandle, ArchetypeComposition)
481 Вызывает Private::FEntityBuilderHelper::CopyFromEntity<FMassConstSharedFragment>(*this, SourceEntityHandle, ArchetypeComposition)
483 Записывает в Composition значение ArchetypeComposition
485 Если (IncludeSparseElements == EIncludeSparseElements::Yes)
487   Объявляет — const FMassElementBitSet SparseElements = EntityManager->GetSparseElementsBitSetForEntity(SourceEntityHandle);
488   Объявляет — const FMassElementBitSet SparseFragments = SparseElements & FMassElementBitSet::GetTypeBitArray(UE::Mass::EElementType::Fragment);
489   Цикл — for (FMassElementBitSet::FIndexIterator It = SparseFragments.GetIndexIterator(); It; ++It)
491     Объявляет — const UScriptStruct* SparseElementType = FMassElementBitSet::GetTypeAtIndex(*It);
492     Вызывает CA_ASSUME(SparseElementType)
493     Объявляет — const FConstStructView FragmentInstance = EntityManager->GetSparseElementDataForEntity(SparseElementType, SourceEntityHandle);
496     Вызывает Fragments.Emplace(FragmentInstance)
498   Обновляет Composition.GetElementsBitSet() операцией += с SparseElements
501 Записывает в State значение Composition.IsEmpty() ? EState::Empty : EState::ReadyToCommit
503 Возвращает true
```

<a id="sym-1458700"></a>

## UE::Mass::FEntityBuilder::GetEntityHandle

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 506 · function

```
FMassEntityHandle UE::Mass::FEntityBuilder::GetEntityHandle() const
```

AST · строки 506–510

```
508 Вызывает CacheEntityHandle()
509 Возвращает EntityHandle
```

<a id="sym-1458701"></a>

## UE::Mass::FEntityBuilder::ConditionallyReleaseEntityHandle

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 512 · function

```
void UE::Mass::FEntityBuilder::ConditionallyReleaseEntityHandle()
```

AST · строки 512–520

```
514 Если ((EntityHandle.IsValid() == true) && (State != EState::Committed))
516   Вызывает EntityManager->ReleaseReservedEntity(EntityHandle)
519 Вызывает EntityHandle.Reset()
```

<a id="sym-1458702"></a>

## UE::Mass::FEntityBuilder::CacheEntityHandle

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 522 · function

```
void UE::Mass::FEntityBuilder::CacheEntityHandle() const
```

AST · строки 522–529

```
524 Если (EntityHandle.IsValid() == false)
526   Вызывает checkf(State != EState::Committed, TEXT("Reserving an entity while the builder has already committed. This should not happen. Indicates an error during builder copying from another instance."))
527   Записывает в EntityHandle значение EntityManager->ReserveEntity()
```

<a id="sym-1458703"></a>

## UE::Mass::FEntityBuilder::CacheArchetypeHandle

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 531 · function

```
void UE::Mass::FEntityBuilder::CacheArchetypeHandle()
```

AST · строки 531–537

```
533 Если (CachedArchetypeHandle.IsValid() == false)
535   Записывает в CachedArchetypeHandle значение EntityManager->CreateArchetype(Composition, ArchetypeCreationParams)
```

<a id="sym-1458704"></a>

## UE::Mass::FEntityBuilder::InvalidateCachedData

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 539 · function

```
void UE::Mass::FEntityBuilder::InvalidateCachedData()
```

AST · строки 539–543

```
541 Записывает в CachedArchetypeHandle значение {}
542 Вызывает CachedSharedFragmentValues.Reset()
```

<a id="sym-1458705"></a>

## UE::Mass::FEntityBuilder::GetArchetypeHandle

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 545 · function

```
FMassArchetypeHandle UE::Mass::FEntityBuilder::GetArchetypeHandle()
```

AST · строки 545–549

```
547 Вызывает CacheArchetypeHandle()
548 Возвращает CachedArchetypeHandle
```

<a id="sym-1458706"></a>

## UE::Mass::FEntityBuilder::CacheSharedFragmentValue

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 551 · function

```
void UE::Mass::FEntityBuilder::CacheSharedFragmentValue()
```

AST · строки 551–570

```
553 Если (CachedSharedFragmentValues.IsEmpty())
555   Перебор — for (FInstancedStruct& SharedFragmentInstance : SharedFragments)
557     Вызывает check(SharedFragmentInstance.IsValid())
558     Объявляет — const FSharedStruct& SharedStruct = EntityManager->GetOrCreateSharedFragment(*SharedFragmentInstance.GetScriptStruct(), SharedFragmentInstance.GetMemory());
559     Вызывает CachedSharedFragmentValues.Add(SharedStruct)
561   Перебор — for (FInstancedStruct& ConstSharedFragmentInstance : ConstSharedFragments)
563     Вызывает check(ConstSharedFragmentInstance.IsValid())
564     Объявляет — const FConstSharedStruct& ConstSharedStruct = EntityManager->GetOrCreateConstSharedFragment(*ConstSharedFragmentInstance.GetScriptStruct(), ConstSharedFragmentInstance.GetMemory());
565     Вызывает CachedSharedFragmentValues.Add(ConstSharedStruct)
568   Вызывает CachedSharedFragmentValues.Sort()
```

<a id="sym-1458707"></a>

## UE::Mass::FEntityBuilder::HandleTypeInstance

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 573 · function

```
bool UE::Mass::FEntityBuilder::HandleTypeInstance(const UScriptStruct * Type,TArray<FInstancedStruct> * & OutTargetContainer,bool & bOutAlreadyInComposition)
```

AST · строки 573–591

```
575 Если (UE::Mass::IsA<T>(Type))
577   Объявляет — auto& BitSet = Composition.GetElementsBitSet();
578   Объявляет — const int32 TypeIndex = BitSet.GetTypeIndex(Type);
579   Записывает в OutTargetContainer значение &GetInstancedStructContainerInternal<T>()
580   Если (BitSet.IsBitSet(TypeIndex) == false)
582     Вызывает BitSet.AddAtIndex(TypeIndex)
584   Иначе
586     Записывает в bOutAlreadyInComposition значение true
588   Возвращает true
590 Возвращает false
```

<a id="sym-1458708"></a>

## UE::Mass::FEntityBuilder::AddInternal

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 594 · function

```
FEntityBuilder & UE::Mass::FEntityBuilder::AddInternal(TInstancedStruct && ElementInstance)
```

Границы Ctags · строки 594–629

```
596 Если (const UScriptStruct* Type = ElementInstance.GetScriptStruct())
598   Объявляет — TArray<FInstancedStruct>* TargetContainer = nullptr;
600   Объявляет — bool bAlreadyInComposition = false;
603   Операция — HandleTypeInstance<FMassFragment>(Type, TargetContainer, bAlreadyInComposition) || HandleTypeInstance<FMassSharedFragment>(Type, TargetContainer, bAlreadyInComposition) || HandleTypeInstance<FMassConstSharedFragment>(Type, TargetContainer, bAlreadyInComposition)
607   Если (TargetContainer)
609     Объявляет — auto* FoundElement = bAlreadyInComposition ? TargetContainer->FindByPredicate(FStructInstanceFindingPredicate{Type}) : nullptr;
617     Если (FoundElement)
619       Записывает в *FoundElement значение Forward<TInstancedStruct>(ElementInstance)
621     Иначе
623       Вызывает TargetContainer->Add(Forward<TInstancedStruct>(ElementInstance))
628 Возвращает *this
```

<a id="sym-1458709"></a>

## UE::Mass::FEntityBuilder::Add

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 631 · function

```
FEntityBuilder & UE::Mass::FEntityBuilder::Add(const FInstancedStruct & ElementInstance)
```

Возвращает результат AddInternal с аргументами ElementInstance. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 631–634

```
633 Возвращает AddInternal(ElementInstance)
```

<a id="sym-1458710"></a>

## UE::Mass::FEntityBuilder::Add

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 636 · function

```
FEntityBuilder & UE::Mass::FEntityBuilder::Add(FInstancedStruct && ElementInstance)
```

Возвращает результат AddInternal с аргументами ElementInstance. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 636–639

```
638 Возвращает AddInternal(ElementInstance)
```

<a id="sym-1458711"></a>

## UE::Mass::FEntityBuilder::Add

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 641 · function

```
FEntityBuilder & UE::Mass::FEntityBuilder::Add(TNotNull<const UScriptStruct * > ElementType)
```

Границы Ctags · строки 641–651

```
643 Если (UE::Mass::IsA<FMassElement>(ElementType))
645   Вызывает Composition.GetElementsBitSet().Add(ElementType)
646   Записывает в State значение EState::ReadyToCommit
647   Записывает в CachedArchetypeHandle значение FMassArchetypeHandle()
650 Возвращает *this
```

<a id="sym-1458712"></a>

## UE::Mass::FEntityBuilder::AddRelation

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 653 · function

```
FEntityBuilder & UE::Mass::FEntityBuilder::AddRelation(const FTypeHandle RelationTypeHandle,const FMassEntityHandle OtherEntity,const ERelationRole InputEntityRole)
```

Границы Ctags · строки 653–657

```
655 Вызывает RelationsParams.Add({RelationTypeHandle, OtherEntity, InputEntityRole})
656 Возвращает *this
```

<a id="sym-1458713"></a>

## UE::Mass::FEntityBuilder::ForEachRelation

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 659 · function

```
void UE::Mass::FEntityBuilder::ForEachRelation(const TFunctionRef<bool (FPendingRelationParams &)> & Operator)
```

AST · строки 659–668

```
661 Цикл — for (int32 ElementIndex = RelationsParams.Num() - 1; ElementIndex >= 0; --ElementIndex)
663   Если (Operator(RelationsParams[ElementIndex]) == false)
665     Вызывает RelationsParams.RemoveAt(ElementIndex, EAllowShrinking::No)
```

<a id="sym-1458714"></a>

## UE::Mass::FEntityBuilder::GetDefaultValueOfForceDeferredCommit

Source/Runtime/MassEntity/Private/MassEntityBuilder.cpp, строка 670 · function

```
bool UE::Mass::FEntityBuilder::GetDefaultValueOfForceDeferredCommit()
```

AST · строки 670–673

```
672 Возвращает Tweakable::bForceDeferredEntityBuilderCommit
```

<a id="sym-1458715"></a>

## UE::Mass::FEntityCollection::FEntityCollection

Source/Runtime/MassEntity/Private/MassEntityCollection.cpp, строка 11 · function

```
UE::Mass::FEntityCollection::FEntityCollection(FMassArchetypeEntityCollection && InEntityCollection)
```

AST · строки 11–14

```
13 Вызывает AppendCollection(Forward<FMassArchetypeEntityCollection>(InEntityCollection))
```

<a id="sym-1458716"></a>

## UE::Mass::FEntityCollection::FEntityCollection

Source/Runtime/MassEntity/Private/MassEntityCollection.cpp, строка 16 · function

```
UE::Mass::FEntityCollection::FEntityCollection(const FMassArchetypeEntityCollection & InEntityCollection)
```

Передаёт управление AppendCollection с аргументами InEntityCollection. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает AppendCollection(InEntityCollection)
```

<a id="sym-1458717"></a>

## UE::Mass::FEntityCollection::FEntityCollection

Source/Runtime/MassEntity/Private/MassEntityCollection.cpp, строка 21 · function

```
UE::Mass::FEntityCollection::FEntityCollection(const TConstArrayView<FMassEntityHandle> InEntityHandles)
```

AST · строки 21–24

```
22 Инициализирует — : EntityHandles(InEntityHandles)
23 Пустое тело функции.
```

<a id="sym-1458718"></a>

## UE::Mass::FEntityCollection::FEntityCollection

Source/Runtime/MassEntity/Private/MassEntityCollection.cpp, строка 26 · function

```
UE::Mass::FEntityCollection::FEntityCollection(const TConstArrayView<FMassEntityHandle> InEntityHandles,FMassArchetypeEntityCollection && InEntityCollection)
```

AST · строки 26–30

```
27 Инициализирует — : EntityHandles(InEntityHandles)
29 Вызывает CachedCollections.Add(Forward<FMassArchetypeEntityCollection>(InEntityCollection))
```

<a id="sym-1458719"></a>

## UE::Mass::FEntityCollection::ConditionallyUpdate

Source/Runtime/MassEntity/Private/MassEntityCollection.cpp, строка 32 · function

```
void UE::Mass::FEntityCollection::ConditionallyUpdate(const FMassEntityManager & EntityManager) const
```

AST · строки 32–41

```
34 Если (IsUpToDate() == false)
36   Вызывает ensureMsgf(CachedCollections.IsEmpty(), TEXT("Failing IsUpToDate test should result in clearing out the cached collections"))
37   Вызывает Utils::CreateEntityCollections(EntityManager, EntityHandles , CollectionCreationDuplicatesHandling , CachedCollections)
```

<a id="sym-1458720"></a>

## UE::Mass::FEntityCollection::AppendHandles

Source/Runtime/MassEntity/Private/MassEntityCollection.cpp, строка 43 · function

```
void UE::Mass::FEntityCollection::AppendHandles(TConstArrayView<FMassEntityHandle> Handles)
```

AST · строки 43–48

```
45 Вызывает EntityHandles.Append(Handles)
46 Вызывает MarkDirty()
47 Записывает в CollectionCreationDuplicatesHandling значение FMassArchetypeEntityCollection::FoldDuplicates
```

<a id="sym-1458721"></a>

## UE::Mass::FEntityCollection::AppendHandles

Source/Runtime/MassEntity/Private/MassEntityCollection.cpp, строка 50 · function

```
void UE::Mass::FEntityCollection::AppendHandles(TConstArrayView<FMassEntityHandle> Handles,FMassArchetypeEntityCollection && InEntityCollection)
```

AST · строки 50–55

```
52 Объявляет — const bool bWasEmpty = EntityHandles.IsEmpty();
53 Вызывает EntityHandles.Append(Handles)
54 Вызывает ConditionallyStoreCollection(bWasEmpty, Forward<FMassArchetypeEntityCollection>(InEntityCollection))
```

<a id="sym-1458722"></a>

## UE::Mass::FEntityCollection::AppendHandles

Source/Runtime/MassEntity/Private/MassEntityCollection.cpp, строка 57 · function

```
void UE::Mass::FEntityCollection::AppendHandles(TArray<FMassEntityHandle> && Handles)
```

AST · строки 57–62

```
59 Вызывает EntityHandles.Append(Forward<TArray<FMassEntityHandle>>(Handles))
60 Вызывает MarkDirty()
61 Записывает в CollectionCreationDuplicatesHandling значение FMassArchetypeEntityCollection::FoldDuplicates
```

<a id="sym-1458723"></a>

## UE::Mass::FEntityCollection::AddHandle

Source/Runtime/MassEntity/Private/MassEntityCollection.cpp, строка 64 · function

```
void UE::Mass::FEntityCollection::AddHandle(FMassEntityHandle Handle)
```

AST · строки 64–69

```
66 Вызывает EntityHandles.Emplace(Handle)
67 Вызывает MarkDirty()
68 Записывает в CollectionCreationDuplicatesHandling значение FMassArchetypeEntityCollection::FoldDuplicates
```

<a id="sym-1458724"></a>

## UE::Mass::FEntityCollection::UpdateAndRemoveDuplicates

Source/Runtime/MassEntity/Private/MassEntityCollection.cpp, строка 71 · function

```
bool UE::Mass::FEntityCollection::UpdateAndRemoveDuplicates(const FMassEntityManager & EntityManager,bool bForceOperation)
```

AST · строки 71–93

```
73 Объявляет — const int32 StartingHandlesCount = EntityHandles.Num();
74 Если (bForceOperation || CollectionCreationDuplicatesHandling == FMassArchetypeEntityCollection::FoldDuplicates)
76   Вызывает CachedCollections.Reset()
78   Вызывает Utils::CreateEntityCollections(EntityManager, EntityHandles , FMassArchetypeEntityCollection::FoldDuplicates , CachedCollections)
82   Вызывает EntityHandles.Reset()
83   Перебор — for (const FMassArchetypeEntityCollection& Collection : CachedCollections)
85     Вызывает Collection.ExportEntityHandles(EntityHandles)
88   Записывает в CollectionCreationDuplicatesHandling значение FMassArchetypeEntityCollection::NoDuplicates
90   Вызывает ensureMsgf(EntityHandles.Num() <= StartingHandlesCount, TEXT("We don't expect to gain new handles"))
92 Возвращает StartingHandlesCount != EntityHandles.Num()
```

<a id="sym-1458725"></a>

## UE::Mass::FEntityCollection::IsUpToDate

Source/Runtime/MassEntity/Private/MassEntityCollection.cpp, строка 95 · function

```
bool UE::Mass::FEntityCollection::IsUpToDate() const
```

AST · строки 95–113

```
97 Если (CachedCollections.IsEmpty() != EntityHandles.IsEmpty())
99   Вызывает ensureMsgf(CachedCollections.IsEmpty(), TEXT("Unexpected development. We don't expect to have cached collections without any stored handles"))
100   Вызывает CachedCollections.Reset()
101   Возвращает false
104 Перебор — for (const FMassArchetypeEntityCollection& Collection : GetCachedPerArchetypeCollections())
106   Если (Collection.IsUpToDate() == false)
108     Вызывает CachedCollections.Reset()
109     Возвращает false
112 Возвращает true
```

<a id="sym-1458726"></a>

## UE::Mass::Private::ConvertArchetypelessSubchunksIntoEntityHandles

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 34 · function

```
void UE::Mass::Private::ConvertArchetypelessSubchunksIntoEntityHandles(FMassArchetypeEntityCollection::FConstEntityRangeArrayView Subchunks,TArray<FMassEntityHandle> & OutEntityHandles)
```

AST · строки 34–52

```
36 Объявляет — int32 TotalCount = 0;
37 Перебор — for (const FMassArchetypeEntityCollection::FArchetypeEntityRange& Subchunk : Subchunks)
39   Обновляет TotalCount операцией += с Subchunk.Length
42 Объявляет — int32 Index = OutEntityHandles.Num();
43 Вызывает OutEntityHandles.AddDefaulted(TotalCount)
45 Перебор — for (const FMassArchetypeEntityCollection::FArchetypeEntityRange& Subchunk : Subchunks)
47   Цикл — for (int i = Subchunk.SubchunkStart; i < Subchunk.SubchunkStart + Subchunk.Length; ++i)
49     Записывает в OutEntityHandles[Index++].Index значение i
```

<a id="sym-1458727"></a>

## UE::Mass::Private::IsElement

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 54 · function

```
bool UE::Mass::Private::IsElement(TNotNull<const UScriptStruct * > ElementType)
```

AST · строки 54–60

```
56 Возвращает UE::Mass::IsA<FMassFragment>(ElementType) || UE::Mass::IsA<FMassTag>(ElementType) || UE::Mass::IsA<FMassSharedFragment>(ElementType) || UE::Mass::IsA<FMassConstSharedFragment>(ElementType)
```

<a id="sym-1458728"></a>

## UE::Mass::Private::IsSparseElement

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 62 · function

```
bool UE::Mass::Private::IsSparseElement(TNotNull<const UScriptStruct * > ElementType)
```

AST · строки 62–66

```
64 Возвращает ElementType->IsChildOf(FMassSparseFragment::StaticStruct()) || ElementType->IsChildOf(FMassSparseTag::StaticStruct())
```

<a id="sym-1458729"></a>

## FMassEntityManager::SetEntityFragmentValues

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 72 · prototype

```
void FMassEntityManager::SetEntityFragmentValues(FMassEntityHandle EntityHandle,TConstArrayView<FInstancedStruct> FragmentInstanceList)
```

Комментарий исходника

```
-----------------------------------------------------------------------------
FMassEntityManager
-----------------------------------------------------------------------------
```

<a id="sym-1458730"></a>

## FMassEntityManager::SetEntityFragmentValues

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 73 · prototype

```
void FMassEntityManager::SetEntityFragmentValues(FMassEntityHandle EntityHandle,TConstArrayView<FStructView> FragmentInstanceList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1458731"></a>

## FMassEntityManager::SetEntityFragmentValues

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 74 · prototype

```
void FMassEntityManager::SetEntityFragmentValues(FMassEntityHandle EntityHandle,TConstArrayView<FConstStructView> FragmentInstanceList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1458732"></a>

## FMassEntityManager::BatchSetEntityFragmentValues

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 75 · prototype

```
void FMassEntityManager::BatchSetEntityFragmentValues(const FMassArchetypeEntityCollection & SparseEntities,TConstArrayView<FInstancedStruct> FragmentInstanceList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1458733"></a>

## FMassEntityManager::BatchSetEntityFragmentValues

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 76 · prototype

```
void FMassEntityManager::BatchSetEntityFragmentValues(const FMassArchetypeEntityCollection & SparseEntities,TConstArrayView<FStructView> FragmentInstanceList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1458734"></a>

## FMassEntityManager::BatchSetEntityFragmentValues

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 77 · prototype

```
void FMassEntityManager::BatchSetEntityFragmentValues(const FMassArchetypeEntityCollection & SparseEntities,TConstArrayView<FConstStructView> FragmentInstanceList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1458735"></a>

## FMassEntityManager::BatchSetEntityFragmentValues

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 78 · prototype

```
void FMassEntityManager::BatchSetEntityFragmentValues(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,TConstArrayView<FInstancedStruct> FragmentInstanceList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1458736"></a>

## FMassEntityManager::BatchSetEntityFragmentValues

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 79 · prototype

```
void FMassEntityManager::BatchSetEntityFragmentValues(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,TConstArrayView<FStructView> FragmentInstanceList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1458737"></a>

## FMassEntityManager::BatchSetEntityFragmentValues

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 80 · prototype

```
void FMassEntityManager::BatchSetEntityFragmentValues(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,TConstArrayView<FConstStructView> FragmentInstanceList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1458738"></a>

## FMassEntityManager::FMassEntityManager

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 82 · function

```
FMassEntityManager::FMassEntityManager(UObject * InOwner)
```

AST · строки 82–91

```
83 Инициализирует — : ObserverManager(*this) , TypeManager(new UE::Mass::FTypeManager(*this)) , RelationManager(*this) , Owner(InOwner)
88 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
89   Записывает в DebugName значение InOwner ? (InOwner->GetName() + TEXT("_EntityManager")) : TEXT("Unset")
```

<a id="sym-1458739"></a>

## FMassEntityManager::~FMassEntityManager

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 93 · function

```
FMassEntityManager::~FMassEntityManager()
```

AST · строки 93–99

```
95 Если (InitializationState == EInitializationState::Initialized)
97   Вызывает Deinitialize()
```

<a id="sym-1458740"></a>

## FMassEntityManager::GetResourceSizeEx

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 101 · function

```
void FMassEntityManager::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 101–121

```
103 Объявляет — SIZE_T MyExtraSize = (InitializationState == EInitializationState::Initialized ? GetEntityStorageInterface().GetAllocatedSize() : 0) + FragmentHashToArchetypeMap.GetAllocatedSize() + FragmentTypeToArchetypeMap.GetAllocatedSize();
107 Перебор — for (const TSharedPtr<FMassCommandBuffer>& CommandBuffer : DeferredCommandBuffers)
109   Обновляет MyExtraSize операцией += с (CommandBuffer ? CommandBuffer->GetAllocatedSize() : 0)
112 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(MyExtraSize)
114 Перебор — for (const auto& KVP : FragmentHashToArchetypeMap)
116   Перебор — for (const TSharedPtr<FMassArchetypeData>& ArchetypePtr : KVP.Value)
118     Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(ArchetypePtr->GetAllocatedSize())
```

<a id="sym-1458741"></a>

## FMassEntityManager::AddReferencedObjects

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 123 · function

```
void FMassEntityManager::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 123–151

```
125 Если (InitializationState == EInitializationState::Uninitialized)
127   Вызывает UE_VLOG_UELOG(GetOwner(), LogMass, Log, TEXT("AddReferencedObjects called before Initialize call"))
128   Завершает вызов без значения
131 Если (InitializationState == EInitializationState::Deinitialized)
135   Завершает вызов без значения
138 Перебор — for (FConstSharedStruct& Struct : ConstSharedFragmentsContainer.GetAllInstances())
140   Вызывает Struct.AddStructReferencedObjects(Collector)
143 Перебор — for (FSharedStruct& Struct : SharedFragmentsContainer.GetAllInstances())
145   Вызывает Struct.AddStructReferencedObjects(Collector)
148 Объявляет — const class UScriptStruct* ScriptStruct = FMassObserverManager::StaticStruct();
149 Объявляет — TWeakObjectPtr<const UScriptStruct> ScriptStructPtr{ScriptStruct};
150 Вызывает Collector.AddReferencedObjects(ScriptStructPtr, &ObserverManager)
```

<a id="sym-1458742"></a>

## FMassEntityManager::Initialize

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 153 · function

```
void FMassEntityManager::Initialize()
```

AST с фрагментами · строки 153–160

```
155 Объявляет — FMassEntityManagerStorageInitParams InitializationParams;
156 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InitializationParams.Emplace<FMassEntityManager_InitParams_SingleThreaded>();
158 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Initialize(InitializationParams);
```

<a id="sym-1458743"></a>

## UE::Mass::Private::FEntityStorageInitializer::operator ()

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 167 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UE::Mass::Private::FEntityStorageInitializer::operator ()(const FMassEntityManager_InitParams_SingleThreaded & Params)
```

AST · строки 167–172

```
170 Вызывает EntityStorage->Emplace<UE::Mass::FSingleThreadedEntityStorage>()
171 Вызывает EntityStorage->Get<FSingleThreadedEntityStorage>().Initialize(Params)
```

<a id="sym-1458744"></a>

## UE::Mass::Private::FEntityStorageInitializer::operator ()

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 174 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UE::Mass::Private::FEntityStorageInitializer::operator ()(const FMassEntityManager_InitParams_Concurrent & Params)
```

AST · строки 174–182

```
176 Ветка препроцессора — #if WITH_MASS_CONCURRENT_RESERVE
177   Вызывает EntityStorage->Emplace<UE::Mass::FConcurrentEntityStorage>()
178   Вызывает EntityStorage->Get<UE::Mass::FConcurrentEntityStorage>().Initialize(Params)
179   Ветка препроцессора — #else
180     Вызывает checkf(false, TEXT("Mass does not support this storage backend"))
```

<a id="sym-1458745"></a>

## FMassEntityManager::Initialize

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 188 · function

```
void FMassEntityManager::Initialize(const FMassEntityManagerStorageInitParams & InitializationParams)
```

AST · строки 188–269

```
190 Если (InitializationState == EInitializationState::Initialized)
192   Вызывает UE_VLOG_UELOG(GetOwner(), LogMass, Log, TEXT("Calling %hs on already initialized entity manager owned by %s") , __FUNCTION__, *GetNameSafe(Owner.Get()))
194   Завершает вызов без значения
197 Вызывает LLM_SCOPE_BYNAME(TEXT("Mass/EntityManager"))
199 Вызывает Visit(UE::Mass::Private::FEntityStorageInitializer{&EntityStorage}, InitializationParams)
200 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
201   Записывает в DebugEntityStoragePtr значение &DebugGetEntityStorageInterface()
204 Перебор — for (TSharedPtr<FMassCommandBuffer>& CommandBuffer : DeferredCommandBuffers)
206   Записывает в CommandBuffer значение MakeShareable(new FMassCommandBuffer())
211 Если (FForkProcessHelper::IsForkRequested())
213   Записывает в OnPostForkHandle значение FCoreDelegates::OnPostFork.AddSP(AsShared(), &FMassEntityManager::OnPostFork)
217 Объявляет — FMassFragmentBitSet Fragments;
218 Объявляет — FMassTagBitSet Tags;
219 Объявляет — FMassChunkFragmentBitSet ChunkFragments;
220 Объявляет — FMassSharedFragmentBitSet LocalSharedFragments;
221 Объявляет — FMassConstSharedFragmentBitSet LocalConstSharedFragments;
223 Цикл — for (TObjectIterator<UScriptStruct> StructIt; StructIt; ++StructIt)
225   Если (UE::Mass::IsA<FMassFragment>(*StructIt))
227     Если (*StructIt != FMassFragment::StaticStruct())
229       Вызывает Fragments.Add(*StructIt)
232   Иначе
232     Если (UE::Mass::IsA<FMassTag>(*StructIt))
234       Если (*StructIt != FMassTag::StaticStruct())
236         Вызывает Tags.Add(*StructIt)
239     Иначе
239       Если (UE::Mass::IsA<FMassChunkFragment>(*StructIt))
241         Если (*StructIt != FMassChunkFragment::StaticStruct())
243           Вызывает ChunkFragments.Add(*StructIt)
246       Иначе
246         Если (UE::Mass::IsA<FMassSharedFragment>(*StructIt))
248           Если (*StructIt != FMassSharedFragment::StaticStruct())
250             Вызывает LocalSharedFragments.Add(*StructIt)
253         Иначе
253           Если (UE::Mass::IsA<FMassConstSharedFragment>(*StructIt))
255             Если (*StructIt != FMassConstSharedFragment::StaticStruct())
257               Вызывает LocalConstSharedFragments.Add(*StructIt)
262 Записывает в InitializationState значение EInitializationState::Initialized
263 Записывает в bFirstCommandFlush значение true
265 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
266   Вызывает RequirementAccessDetector.Initialize()
267   Вызывает FMassDebugger::RegisterEntityManager(*this)
```

<a id="sym-1458746"></a>

## FMassEntityManager::PostInitialize

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 271 · function

```
void FMassEntityManager::PostInitialize()
```

AST · строки 271–288

```
273 Вызывает ensureMsgf(InitializationState == EInitializationState::Initialized, TEXT("This needs to be done after all the subsystems have been initialized since some processors might want to access" " them during processors' initialization"))
277 Вызывает TypeManager->RegisterBuiltInTypes()
282 Цикл — for (UE::Mass::FTypeManager::FTypeInfoConstIterator It = TypeManager->MakeIterator(); It; ++It)
284   Вызывает OnNewTypeRegistered(It->Key)
287 Вызывает ObserverManager.Initialize()
```

<a id="sym-1458747"></a>

## FMassEntityManager::Deinitialize

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 290 · function

```
void FMassEntityManager::Deinitialize()
```

AST · строки 290–322

```
292 Если (InitializationState == EInitializationState::Initialized)
294   Вызывает FCoreDelegates::OnPostFork.Remove(OnPostForkHandle)
297   Перебор — for (TSharedPtr<FMassCommandBuffer>& CommandBuffer : DeferredCommandBuffers)
299     Если (CommandBuffer)
301       Вызывает CommandBuffer->CleanUp()
305   Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
306     Вызывает FMassDebugger::UnregisterEntityManager(*this)
309   Вызывает EntityStorage.Emplace<FEmptyVariantState>()
311   Вызывает ObserverManager.DeInitialize()
313   Вызывает SparseElementsStorage.Deinitialize()
315   Записывает в InitializationState значение EInitializationState::Deinitialized
317 Иначе
319   Вызывает UE_VLOG_UELOG(GetOwner(), LogMass, Log, TEXT("Calling %hs on already deinitialized entity manager owned by %s") , __FUNCTION__, *GetNameSafe(Owner.Get()))
```

<a id="sym-1458748"></a>

## FMassEntityManager::OnPostFork

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 324 · function

```
void FMassEntityManager::OnPostFork(EForkProcessRole Role)
```

AST · строки 324–343

```
326 Если (Role == EForkProcessRole::Child)
328   Вызывает LLM_SCOPE_BYNAME(TEXT("Mass/EntityManager"))
329   Перебор — for (TSharedPtr<FMassCommandBuffer>& CommandBuffer : DeferredCommandBuffers)
331     Если (CommandBuffer)
333       Вызывает CommandBuffer->ForceUpdateCurrentThreadID()
335     Иначе
337       Записывает в CommandBuffer значение MakeShareable(new FMassCommandBuffer())
341   Вызывает ObserverManager.OnPostFork(Role)
```

<a id="sym-1458749"></a>

## FMassEntityManager::CreateArchetype

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 345 · function

```
FMassArchetypeHandle FMassEntityManager::CreateArchetype(TConstArrayView<const UScriptStruct * > FragmentsAndTagsList,const FMassArchetypeCreationParams & CreationParams)
```

AST · строки 345–350

```
347 Объявляет — FMassArchetypeCompositionDescriptor Composition;
348 Вызывает InternalAppendFragmentsAndTagsToArchetypeCompositionDescriptor(Composition, FragmentsAndTagsList)
349 Возвращает CreateArchetype(Composition, CreationParams)
```

<a id="sym-1458750"></a>

## FMassEntityManager::CreateArchetype

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 352 · function

```
FMassArchetypeHandle FMassEntityManager::CreateArchetype(FMassArchetypeHandle SourceArchetype,TConstArrayView<const UScriptStruct * > FragmentsAndTagsList)
```

AST · строки 352–356

```
354 Объявляет — const FMassArchetypeData& ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(SourceArchetype);
355 Возвращает CreateArchetype(SourceArchetype, FragmentsAndTagsList, FMassArchetypeCreationParams(ArchetypeData))
```

<a id="sym-1458751"></a>

## FMassEntityManager::CreateArchetype

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 358 · function

```
FMassArchetypeHandle FMassEntityManager::CreateArchetype(FMassArchetypeHandle SourceArchetype,TConstArrayView<const UScriptStruct * > FragmentsAndTagsList,const FMassArchetypeCreationParams & CreationParams)
```

AST · строки 358–365

```
361 Объявляет — const FMassArchetypeData& ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(SourceArchetype);
362 Объявляет — FMassArchetypeCompositionDescriptor Composition = FMassArchetypeCompositionDescriptor(ArchetypeData.GetCompositionBitSet());
363 Вызывает InternalAppendFragmentsAndTagsToArchetypeCompositionDescriptor(Composition, FragmentsAndTagsList)
364 Возвращает CreateArchetype(Composition, CreationParams)
```

<a id="sym-1458752"></a>

## FMassEntityManager::CreateArchetype

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 367 · function

```
FMassArchetypeHandle FMassEntityManager::CreateArchetype(const TSharedPtr<FMassArchetypeData> & SourceArchetype,const FMassFragmentBitSet & AddedFragments)
```

AST · строки 367–370

```
369 Возвращает CreateArchetype(SourceArchetype, AddedFragments, FMassArchetypeCreationParams(*SourceArchetype))
```

<a id="sym-1458753"></a>

## FMassEntityManager::CreateArchetype

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 372 · function

```
FMassArchetypeHandle FMassEntityManager::CreateArchetype(const TSharedPtr<FMassArchetypeData> & SourceArchetype,const FMassFragmentBitSet & AddedFragments,const FMassArchetypeCreationParams & CreationParams)
```

AST · строки 372–379

```
374 Вызывает check(SourceArchetype.IsValid())
375 Вызывает checkf(AddedFragments.IsEmpty() == false, TEXT("%hs Adding an empty fragment list to an archetype is not supported."), __FUNCTION__)
377 Объявляет — FMassArchetypeCompositionDescriptor Composition(SourceArchetype->GetCompositionBitSet() + AddedFragments);
378 Возвращает CreateArchetype(Composition, CreationParams)
```

<a id="sym-1458754"></a>

## FMassEntityManager::GetOrCreateSuitableArchetype

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 381 · function

```
FMassArchetypeHandle FMassEntityManager::GetOrCreateSuitableArchetype(const FMassArchetypeHandle & ArchetypeHandle,const FMassSharedFragmentBitSet & SharedFragmentBitSet,const FMassConstSharedFragmentBitSet & ConstSharedFragmentBitSet,const FMassArchetypeCreationParams & CreationParams)
```

AST · строки 381–387

```
386 Возвращает GetOrCreateSuitableArchetype(ArchetypeHandle, FMassElementBitSet(SharedFragmentBitSet) + ConstSharedFragmentBitSet, CreationParams)
```

<a id="sym-1458755"></a>

## FMassEntityManager::GetOrCreateSuitableArchetype

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 389 · function

```
FMassArchetypeHandle FMassEntityManager::GetOrCreateSuitableArchetype(const FMassArchetypeHandle & ArchetypeHandle,const FMassElementBitSet & SharedElementsBitSet,const FMassArchetypeCreationParams & CreationParams)
```

AST · строки 389–403

```
392 Объявляет — const FMassArchetypeData& ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(ArchetypeHandle);
393 Если (UE::Mass::DoContainEquivalentSharedFragments(ArchetypeData.GetCompositionBitSet(), SharedElementsBitSet) == false)
395   Вызывает checkf(UE::Mass::DoesContainOnlySharedFragments(SharedElementsBitSet) , TEXT("SharedElementsBitSet is expected to contain only shared fragments (const and non-const)"))
398   Объявляет — FMassArchetypeCompositionDescriptor NewDescriptor(ArchetypeData.GetCompositionBitSet());
399   Вызывает NewDescriptor.SetAllSharedElements(SharedElementsBitSet)
400   Возвращает CreateArchetype(NewDescriptor, CreationParams)
402 Возвращает ArchetypeHandle
```

<a id="sym-1458756"></a>

## FMassEntityManager::CreateArchetype

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 405 · function

```
FMassArchetypeHandle FMassEntityManager::CreateArchetype(const FMassArchetypeCompositionDescriptor & Composition,const FMassArchetypeCreationParams & CreationParams)
```

AST · строки 405–408

```
407 Возвращает CreateArchetype(Composition.GetElementsBitSet(), CreationParams)
```

<a id="sym-1458757"></a>

## FMassEntityManager::CreateArchetype

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 410 · function

```
FMassArchetypeHandle FMassEntityManager::CreateArchetype(const FMassElementBitSet & ElementBitSet,const FMassArchetypeCreationParams & CreationParams)
```

AST с фрагментами · строки 410–463

```
412 Вызывает LLM_SCOPE_BYNAME(TEXT("Mass/EntityManager"))
413 Объявляет — const FMassElementBitSet NonSparseComposition = ElementBitSet.AndNot(FMassElementBitSet::GetAllSparseElements());
414 Объявляет — const uint32 TypeHash = HashCombine(GetTypeHash(NonSparseComposition), GetTypeHash(UE::Mass::FArchetypeGroups()));
416 Объявляет — TArray<TSharedPtr<FMassArchetypeData>>& HashRow = FragmentHashToArchetypeMap.FindOrAdd(TypeHash);
418 Объявляет — TSharedPtr<FMassArchetypeData> ArchetypeDataPtr;
419 Перебор — for (const TSharedPtr<FMassArchetypeData>& Ptr : HashRow)
421   Если (Ptr->IsEquivalent(NonSparseComposition, /*Groups=*/{}))
423     Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
425       Если (!CreationParams.DebugName.IsNone())
427         Вызывает Ptr->AddUniqueDebugName(CreationParams.DebugName)
430     Если (CreationParams.ChunkMemorySize > 0 && CreationParams.ChunkMemorySize != Ptr->GetChunkAllocSize())
432       Вызывает UE_LOGF(LogMass, Warning, "Reusing existing Archetype, but the requested ChunkMemorySize is different. Requested %d, existing: %llu" , CreationParams.ChunkMemorySize, Ptr->GetChunkAllocSize())
435     Записывает в ArchetypeDataPtr значение Ptr
436     Выходит из ближайшего цикла или switch — break;
440 Если (!ArchetypeDataPtr.IsValid())
443   Операция — ++ArchetypeDataVersion
446   Объявляет — FMassArchetypeData* NewArchetype = new FMassArchetypeData(CreationParams);
447   Вызывает NewArchetype->Initialize(*this, NonSparseComposition, ArchetypeDataVersion, SparseElementsStorage)
448   Записывает в ArchetypeDataPtr значение HashRow.Add_GetRef(MakeShareable(NewArchetype))
449   Вызывает AllArchetypes.Add(ArchetypeDataPtr)
450   Вызывает ensure(AllArchetypes.Num() == ArchetypeDataVersion)
452   Перебор — for (const FMassArchetypeFragmentConfig& FragmentConfig : NewArchetype->GetFragmentConfigs())
454     Вызывает checkSlow(FragmentConfig.FragmentType)
455     Вызывает FragmentTypeToArchetypeMap.FindOrAdd(FragmentConfig.FragmentType).Add(ArchetypeDataPtr)
458   Вызывает OnNewArchetypeEvent.Broadcast(FMassArchetypeHandle(ArchetypeDataPtr))
459   Вызывает UE_TRACE_MASS_ARCHETYPE_CREATED(ArchetypeDataPtr)
462 Возвращает FMassArchetypeHelper::ArchetypeHandleFromData(ArchetypeDataPtr)
```

<a id="sym-1458758"></a>

## FMassEntityManager::InternalCreateSimilarArchetype

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 465 · function

```
FMassArchetypeHandle FMassEntityManager::InternalCreateSimilarArchetype(const TSharedPtr<FMassArchetypeData> & SourceArchetype,FMassElementBitSet && NewCompositionBitSet)
```

AST · строки 465–471

```
467 Вызывает checkSlow(SourceArchetype.IsValid())
468 Объявляет — const FMassArchetypeData& SourceArchetypeRef = *SourceArchetype.Get();
470 Возвращает InternalCreateSimilarArchetype(SourceArchetypeRef, MoveTemp(NewCompositionBitSet), SourceArchetypeRef.GetGroups())
```

<a id="sym-1458759"></a>

## FMassEntityManager::InternalCreateSimilarArchetype

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 473 · function

```
FMassArchetypeHandle FMassEntityManager::InternalCreateSimilarArchetype(const TSharedPtr<FMassArchetypeData> & SourceArchetype,const UE::Mass::FArchetypeGroups & GroupsOverride)
```

AST · строки 473–478

```
475 Вызывает checkSlow(SourceArchetype.IsValid())
476 Объявляет — const FMassArchetypeData& SourceArchetypeRef = *SourceArchetype.Get();
477 Возвращает InternalCreateSimilarArchetype(SourceArchetypeRef, FMassArchetypeCompositionDescriptor(SourceArchetype->GetCompositionBitSet()), GroupsOverride)
```

<a id="sym-1458760"></a>

## FMassEntityManager::InternalCreateSimilarArchetype

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 480 · function

```
FMassArchetypeHandle FMassEntityManager::InternalCreateSimilarArchetype(const FMassArchetypeData & SourceArchetypeRef,FMassArchetypeCompositionDescriptor && NewComposition,const UE::Mass::FArchetypeGroups & Groups)
```

AST с фрагментами · строки 480–527

```
482 Вызывает LLM_SCOPE_BYNAME(TEXT("Mass/EntityManager"))
485 Вызывает checkf(Groups.IsShrunk(), TEXT("A group container with invalid trailing IDs has been passed to archetype creation - this is not expected and will cause issues. Make sure to Shrink your Groups before passing to %hs"), __FUNCTION__)
487 Объявляет — FMassElementBitSet NonSparseComposition = NewComposition.GetElementsBitSet().AndNot(FMassElementBitSet::GetAllSparseElements());
488 Объявляет — const uint32 TypeHash = HashCombine(GetTypeHash(NonSparseComposition), GetTypeHash(UE::Mass::FArchetypeGroups()));
490 Объявляет — TArray<TSharedPtr<FMassArchetypeData>>& HashRow = FragmentHashToArchetypeMap.FindOrAdd(TypeHash);
492 Объявляет — TSharedPtr<FMassArchetypeData> ArchetypeDataPtr;
493 Перебор — for (const TSharedPtr<FMassArchetypeData>& Ptr : HashRow)
495   Если (Ptr->IsEquivalent(NonSparseComposition, Groups))
497     Записывает в ArchetypeDataPtr значение Ptr
498     Выходит из ближайшего цикла или switch — break;
502 Если (!ArchetypeDataPtr.IsValid())
505   Операция — ++ArchetypeDataVersion
508   Объявляет — FMassArchetypeData* NewArchetype = new FMassArchetypeData(FMassArchetypeCreationParams(SourceArchetypeRef));
509   Вызывает NewArchetype->InitializeWithSimilar(*this, SourceArchetypeRef, MoveTemp(NonSparseComposition), Groups, ArchetypeDataVersion, SparseElementsStorage)
510   Вызывает NewArchetype->CopyDebugNamesFrom(SourceArchetypeRef)
512   Записывает в ArchetypeDataPtr значение HashRow.Add_GetRef(MakeShareable(NewArchetype))
513   Вызывает AllArchetypes.Add(ArchetypeDataPtr)
514   Вызывает ensure(AllArchetypes.Num() == ArchetypeDataVersion)
516   Перебор — for (const FMassArchetypeFragmentConfig& FragmentConfig : NewArchetype->GetFragmentConfigs())
518     Вызывает checkSlow(FragmentConfig.FragmentType)
519     Вызывает FragmentTypeToArchetypeMap.FindOrAdd(FragmentConfig.FragmentType).Add(ArchetypeDataPtr)
522   Вызывает OnNewArchetypeEvent.Broadcast(FMassArchetypeHandle(ArchetypeDataPtr))
523   Вызывает UE_TRACE_MASS_ARCHETYPE_CREATED(ArchetypeDataPtr)
526 Возвращает FMassArchetypeHelper::ArchetypeHandleFromData(ArchetypeDataPtr)
```

<a id="sym-1458761"></a>

## FMassEntityManager::InternalAppendFragmentsAndTagsToArchetypeCompositionDescriptor

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 529 · function

```
void FMassEntityManager::InternalAppendFragmentsAndTagsToArchetypeCompositionDescriptor(FMassArchetypeCompositionDescriptor & InOutComposition,TConstArrayView<const UScriptStruct * > FragmentsAndTagsList) const
```

AST · строки 529–546

```
532 Перебор — for (const UScriptStruct* Type : FragmentsAndTagsList)
534   Если (UE::Mass::IsA<FMassFragment>(Type) || UE::Mass::IsA<FMassTag>(Type) || UE::Mass::IsA<FMassChunkFragment>(Type))
538     Вызывает InOutComposition.Add(Type)
540   Иначе
542     Вызывает UE_LOGF(LogMass, Warning, "%s: %ls is not a valid fragment nor tag type. Ignoring." , __FUNCTION__, *GetNameSafe(Type))
```

<a id="sym-1458762"></a>

## FMassEntityManager::GetArchetypeForEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 548 · function

```
FMassArchetypeHandle FMassEntityManager::GetArchetypeForEntity(FMassEntityHandle Entity) const
```

AST · строки 548–555

```
550 Если (IsEntityValid(Entity))
552   Возвращает FMassArchetypeHelper::ArchetypeHandleFromData(GetEntityStorageInterface().GetArchetypeAsShared(Entity.Index))
554 Возвращает FMassArchetypeHandle()
```

<a id="sym-1458763"></a>

## FMassEntityManager::GetArchetypeForEntityUnsafe

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 557 · function

```
FMassArchetypeHandle FMassEntityManager::GetArchetypeForEntityUnsafe(FMassEntityHandle Entity) const
```

AST · строки 557–561

```
559 Вызывает check(GetEntityStorageInterface().IsValidIndex(Entity.Index))
560 Возвращает FMassArchetypeHelper::ArchetypeHandleFromData(GetEntityStorageInterface().GetArchetypeAsShared(Entity.Index))
```

<a id="sym-1458764"></a>

## FMassEntityManager::GetMatchingArchetypes

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 563 · function

```
void FMassEntityManager::GetMatchingArchetypes(const FMassFragmentRequirements & Requirements,TArray<FMassArchetypeHandle> & OutValidArchetypes) const
```

Передаёт управление GetMatchingArchetypes с аргументами Requirements, OutValidArchetypes, 0. Сам вызов записан как отдельная инструкция.

AST · строки 563–566

```
565 Вызывает GetMatchingArchetypes(Requirements, OutValidArchetypes, 0)
```

<a id="sym-1458765"></a>

## FMassEntityManager::ForEachArchetypeElementType

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 568 · function

```
void FMassEntityManager::ForEachArchetypeElementType(const FMassArchetypeHandle & ArchetypeHandle,TFunctionRef<bool (const UScriptStruct *)> Function)
```

AST · строки 568–572

```
570 Объявляет — const FMassArchetypeData& ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(ArchetypeHandle);
571 Вызывает ArchetypeData.GetCompositionBitSet().ExportTypes(Function)
```

<a id="sym-1458766"></a>

## FMassEntityManager::ForEachArchetypeFragmentType

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 574 · function

```
void FMassEntityManager::ForEachArchetypeFragmentType(const FMassArchetypeHandle & ArchetypeHandle,TFunction<void (const UScriptStruct *)> Function)
```

AST · строки 574–578

```
576 Объявляет — const FMassArchetypeData& ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(ArchetypeHandle);
577 Вызывает ArchetypeData.ForEachFragmentType(Function)
```

<a id="sym-1458767"></a>

## FMassEntityManager::ForEachArchetypeChunkEntityList

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 580 · function

```
void FMassEntityManager::ForEachArchetypeChunkEntityList(const FMassArchetypeHandle & ArchetypeHandle,TFunctionRef<void (TConstArrayView<FMassEntityHandle>)> Function)
```

AST · строки 580–584

```
582 Объявляет — const FMassArchetypeData& ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(ArchetypeHandle);
583 Вызывает ArchetypeData.ListEntitiesForEachChunk(Function)
```

<a id="sym-1458768"></a>

## FMassEntityManager::DoEntityCompaction

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 586 · function

```
void FMassEntityManager::DoEntityCompaction(const double TimeAllowed)
```

AST · строки 586–611

```
588 Объявляет — int32 TotalEntitiesMoved = 0;
589 Объявляет — const double TimeAllowedEnd = FPlatformTime::Seconds() + TimeAllowed;
591 Объявляет — bool bReachedTimeLimit = false;
592 Перебор — for (const auto& KVP : FragmentHashToArchetypeMap)
594   Перебор — for (const TSharedPtr<FMassArchetypeData>& ArchetypePtr : KVP.Value)
596     Объявляет — const double TimeAllowedLeft = TimeAllowedEnd - FPlatformTime::Seconds();
597     Записывает в bReachedTimeLimit значение TimeAllowedLeft <= 0.0
598     Если (bReachedTimeLimit)
600       Выходит из ближайшего цикла или switch — break;
602     Обновляет TotalEntitiesMoved операцией += с ArchetypePtr->CompactEntities(TimeAllowedLeft)
604   Если (bReachedTimeLimit)
606     Выходит из ближайшего цикла или switch — break;
610 Вызывает UE_CVLOG(TotalEntitiesMoved, GetOwner(), LogMass, Verbose, TEXT("Entity Compaction: moved %d entities"), TotalEntitiesMoved)
```

<a id="sym-1458769"></a>

## FMassEntityManager::CreateEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 613 · function

```
FMassEntityHandle FMassEntityManager::CreateEntity(const FMassArchetypeHandle & ArchetypeHandle,const FMassArchetypeSharedFragmentValues & SharedFragmentValues)
```

AST · строки 613–626

```
615 Вызывает CHECK_SYNC_API_RETURN(return {})
616 Вызывает check(ArchetypeHandle.IsValid())
618 Вызывает MASS_BREAKPOINT(UE::Mass::Debug::FBreakpoint::CheckCreateEntityBreakpoints(ArchetypeHandle))
620 Объявляет — const FMassEntityHandle Entity = ReserveEntity();
621 Вызывает InternalBuildEntity(Entity , GetOrCreateSuitableArchetype(ArchetypeHandle, SharedFragmentValues.GetBitSet()) , SharedFragmentValues)
625 Возвращает Entity
```

<a id="sym-1458770"></a>

## FMassEntityManager::CreateEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 628 · function

```
FMassEntityHandle FMassEntityManager::CreateEntity(TConstArrayView<FInstancedStruct> FragmentInstanceList,const FMassArchetypeSharedFragmentValues & SharedFragmentValues,const FMassArchetypeCreationParams & CreationParams)
```

AST · строки 628–649

```
630 Вызывает CHECK_SYNC_API_RETURN(return {})
631 Вызывает check(FragmentInstanceList.Num() > 0)
633 Объявляет — const FMassArchetypeHandle& ArchetypeHandle = CreateArchetype(FMassArchetypeCompositionDescriptor(FragmentInstanceList, FMassTagBitSet(), FMassChunkFragmentBitSet(), FMassSharedFragmentBitSet(), FMassConstSharedFragmentBitSet()), CreationParams);
635 Вызывает check(ArchetypeHandle.IsValid())
637 Объявляет — const FMassEntityHandle Entity = ReserveEntity();
640 Объявляет — const TSharedRef<FEntityCreationContext> CreationContext = ObserverManager.GetOrMakeCreationContext();
642 Вызывает InternalBuildEntity(Entity, ArchetypeHandle, SharedFragmentValues)
644 Объявляет — FMassArchetypeData* CurrentArchetype = GetEntityStorageInterface().GetArchetype(Entity.Index);
645 Вызывает check(CurrentArchetype)
646 Вызывает CurrentArchetype->SetFragmentsData(Entity, FragmentInstanceList)
648 Возвращает Entity
```

<a id="sym-1458771"></a>

## FMassEntityManager::CreateEntityAsyncUnsafe

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 651 · function

```
FMassEntityHandle FMassEntityManager::CreateEntityAsyncUnsafe(const FMassArchetypeHandle & ArchetypeHandle,const FMassArchetypeSharedFragmentValues & SharedFragmentValues)
```

AST · строки 651–662

```
653 Вызывает check(ArchetypeHandle.IsValid())
655 Вызывает MASS_BREAKPOINT(UE::Mass::Debug::FBreakpoint::CheckCreateEntityBreakpoints(ArchetypeHandle))
657 Объявляет — const FMassEntityHandle Entity = ReserveEntity();
658 Вызывает InternalBuildEntity(Entity , GetOrCreateSuitableArchetype(ArchetypeHandle, SharedFragmentValues.GetBitSet()) , SharedFragmentValues)
661 Возвращает Entity
```

<a id="sym-1458772"></a>

## FMassEntityManager::BuildEntityAsyncUnsafe

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 664 · function

```
void FMassEntityManager::BuildEntityAsyncUnsafe(const FMassArchetypeHandle & ArchetypeHandle,const FMassEntityHandle & ReservedEntityHandle,const FMassArchetypeSharedFragmentValues & SharedFragmentValues)
```

AST · строки 664–673

```
666 Вызывает check(ArchetypeHandle.IsValid())
668 Вызывает MASS_BREAKPOINT(UE::Mass::Debug::FBreakpoint::CheckCreateEntityBreakpoints(ArchetypeHandle))
670 Вызывает InternalBuildEntity(ReservedEntityHandle , GetOrCreateSuitableArchetype(ArchetypeHandle, SharedFragmentValues.GetBitSet()) , SharedFragmentValues)
```

<a id="sym-1458773"></a>

## FMassEntityManager::ReserveEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 675 · function

```
FMassEntityHandle FMassEntityManager::ReserveEntity()
```

AST · строки 675–680

```
677 Объявляет — FMassEntityHandle Result = GetEntityStorageInterface().AcquireOne();
679 Возвращает Result
```

<a id="sym-1458774"></a>

## FMassEntityManager::ReleaseReservedEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 682 · function

```
void FMassEntityManager::ReleaseReservedEntity(FMassEntityHandle Entity)
```

AST · строки 682–687

```
684 Вызывает checkf(!IsEntityBuilt(Entity), TEXT("Entity is already built, use DestroyEntity() instead"))
686 Вызывает InternalReleaseEntity(Entity)
```

<a id="sym-1458775"></a>

## FMassEntityManager::BuildEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 689 · function

```
void FMassEntityManager::BuildEntity(FMassEntityHandle Entity,const FMassArchetypeHandle & ArchetypeHandle,const FMassArchetypeSharedFragmentValues & SharedFragmentValues)
```

AST · строки 689–696

```
691 Вызывает CHECK_SYNC_API()
692 Вызывает checkf(!IsEntityBuilt(Entity), TEXT("Expecting an entity that is not already built"))
693 Вызывает check(ArchetypeHandle.IsValid())
695 Вызывает InternalBuildEntity(Entity, ArchetypeHandle, SharedFragmentValues)
```

<a id="sym-1458776"></a>

## FMassEntityManager::BuildEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 698 · function

```
void FMassEntityManager::BuildEntity(FMassEntityHandle Entity,TConstArrayView<FInstancedStruct> FragmentInstanceList,const FMassArchetypeSharedFragmentValues & SharedFragmentValues)
```

AST · строки 698–726

```
700 Вызывает CHECK_SYNC_API()
701 Вызывает check(FragmentInstanceList.Num() > 0)
702 Вызывает checkf(!IsEntityBuilt(Entity), TEXT("Expecting an entity that is not already built"))
704 Вызывает checkf(SharedFragmentValues.IsSorted(), TEXT("Expecting shared fragment values to be previously sorted"))
705 Объявляет — FMassArchetypeCompositionDescriptor Composition(FragmentInstanceList, FMassTagBitSet(), FMassChunkFragmentBitSet(), FMassSharedFragmentBitSet(), FMassConstSharedFragmentBitSet());
706 Перебор — for (const FConstSharedStruct& SharedFragment : SharedFragmentValues.GetConstSharedFragments())
708   Вызывает Composition.Add(SharedFragment.GetScriptStruct())
710 Перебор — for (const FSharedStruct& SharedFragment : SharedFragmentValues.GetSharedFragments())
712   Вызывает Composition.Add(SharedFragment.GetScriptStruct())
715 Объявляет — const FMassArchetypeHandle& ArchetypeHandle = CreateArchetype(Composition);
716 Вызывает check(ArchetypeHandle.IsValid())
719 Объявляет — const TSharedRef<FEntityCreationContext> CreationContext = ObserverManager.GetOrMakeCreationContext();
721 Вызывает InternalBuildEntity(Entity, ArchetypeHandle, SharedFragmentValues)
723 Объявляет — FMassArchetypeData* CurrentArchetype = GetEntityStorageInterface().GetArchetype(Entity.Index);
724 Вызывает check(CurrentArchetype)
725 Вызывает CurrentArchetype->SetFragmentsData(Entity, FragmentInstanceList)
```

<a id="sym-1458777"></a>

## FMassEntityManager::BatchReserveEntities

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 728 · function

```
TConstArrayView<FMassEntityHandle> FMassEntityManager::BatchReserveEntities(const int32 Count,TArray<FMassEntityHandle> & InOutEntities)
```

AST · строки 728–735

```
730 Объявляет — const int32 Index = InOutEntities.Num();
731 Объявляет — const int32 NumAdded = GetEntityStorageInterface().Acquire(Count, InOutEntities);
732 Вызывает ensureMsgf(NumAdded == Count, TEXT("Failed to reserve %d entities, was able to only reserve %d"), Count, NumAdded)
734 Возвращает MakeArrayView(InOutEntities.GetData() + Index, NumAdded)
```

<a id="sym-1458778"></a>

## FMassEntityManager::BatchReserveEntities

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 737 · function

```
int32 FMassEntityManager::BatchReserveEntities(TArrayView<FMassEntityHandle> InOutEntities)
```

AST · строки 737–740

```
739 Возвращает GetEntityStorageInterface().Acquire(InOutEntities)
```

<a id="sym-1458779"></a>

## FMassEntityManager::BatchBuildEntities

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 742 · function

```
TSharedRef<FMassEntityManager::FEntityCreationContext> FMassEntityManager::BatchBuildEntities(const FMassArchetypeEntityCollectionWithPayload & EncodedEntitiesWithPayload,const FMassFragmentBitSet & FragmentsAffected,const FMassArchetypeSharedFragmentValues & SharedFragmentValues,const FMassArchetypeCreationParams & CreationParams)
```

AST с фрагментами · строки 742–762

```
748 Фрагмент с неоднозначным синтаксисом — CHECK_SYNC_API_RETURN(return FMassObserverManager::FCreationContext::DebugCreateDummyCreationContext())
748 Операция — ;
749 Вызывает check(SharedFragmentValues.IsSorted())
751 Объявляет — FMassArchetypeCompositionDescriptor Composition(FragmentsAffected, FMassTagBitSet(), FMassChunkFragmentBitSet(), FMassSharedFragmentBitSet(), FMassConstSharedFragmentBitSet());
752 Перебор — for (const FConstSharedStruct& SharedFragment : SharedFragmentValues.GetConstSharedFragments())
754   Вызывает Composition.Add(SharedFragment.GetScriptStruct())
756 Перебор — for (const FSharedStruct& SharedFragment : SharedFragmentValues.GetSharedFragments())
758   Вызывает Composition.Add(SharedFragment.GetScriptStruct())
761 Возвращает BatchBuildEntities(EncodedEntitiesWithPayload, MoveTemp(Composition), SharedFragmentValues, CreationParams)
```

<a id="sym-1458780"></a>

## FMassEntityManager::BatchBuildEntities

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 764 · function

```
TSharedRef<FMassEntityManager::FEntityCreationContext> FMassEntityManager::BatchBuildEntities(const FMassArchetypeEntityCollectionWithPayload & EncodedEntitiesWithPayload,const FMassArchetypeCompositionDescriptor & Composition,const FMassArchetypeSharedFragmentValues & SharedFragmentValues,const FMassArchetypeCreationParams & CreationParams)
```

AST · строки 764–769

```
768 Возвращает BatchBuildEntities(EncodedEntitiesWithPayload, Composition.GetElementsBitSet(), SharedFragmentValues, CreationParams)
```

<a id="sym-1458781"></a>

## FMassEntityManager::BatchBuildEntities

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 771 · function

```
TSharedRef<FMassEntityManager::FEntityCreationContext> FMassEntityManager::BatchBuildEntities(const FMassArchetypeEntityCollectionWithPayload & EncodedEntitiesWithPayload,const FMassElementBitSet & Composition,const FMassArchetypeSharedFragmentValues & SharedFragmentValues,const FMassArchetypeCreationParams & CreationParams)
```

AST с фрагментами · строки 771–828

```
777 Фрагмент с неоднозначным синтаксисом — CHECK_SYNC_API_RETURN(return FMassObserverManager::FCreationContext::DebugCreateDummyCreationContext())
777 Операция — ;
779 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Mass_BatchBuildEntities)
781 Объявляет — FMassArchetypeEntityCollection::FEntityRangeArray TargetArchetypeEntityRanges;
784 Объявляет — FMassArchetypeHandle TargetArchetypeHandle = CreateArchetype(Composition, CreationParams);
785 Вызывает check(TargetArchetypeHandle.IsValid())
790 Объявляет — TArray<FMassEntityHandle> EntityHandles;
791 Вызывает UE::Mass::Private::ConvertArchetypelessSubchunksIntoEntityHandles(EncodedEntitiesWithPayload.GetEntityCollection().GetRanges(), EntityHandles)
796 Перебор — for (FMassEntityHandle& Entity : EntityHandles)
798   Вызывает check(GetEntityStorageInterface().IsValidIndex(Entity.Index))
800   Объявляет — const UE::Mass::IEntityStorageInterface::EEntityState EntityState = GetEntityStorageInterface().GetEntityState(Entity.Index);
801   Вызывает checkf(EntityState == UE::Mass::IEntityStorageInterface::EEntityState::Reserved, TEXT("Trying to build entities that are not reserved. Check all handles are reserved or consider using BatchCreateEntities"))
803   Объявляет — const int32 SerialNumber = GetEntityStorageInterface().GetSerialNumber(Entity.Index);
804   Записывает в Entity.SerialNumber значение SerialNumber
806   Вызывает GetEntityStorageInterface().SetArchetypeFromShared(Entity.Index, TargetArchetypeHandle.DataPtr)
809 Вызывает TargetArchetypeHandle.DataPtr->BatchAddEntities(EntityHandles, SharedFragmentValues, TargetArchetypeEntityRanges)
810 Вызывает UE_TRACE_MASS_ENTITIES_CREATED(EntityHandles, *TargetArchetypeHandle.DataPtr.Get())
812 Если (EncodedEntitiesWithPayload.GetPayload().IsEmpty() == false)
817   Вызывает TargetArchetypeHandle.DataPtr->BatchSetFragmentValues(TargetArchetypeEntityRanges, EncodedEntitiesWithPayload.GetPayload())
827 Возвращает ObserverManager.GetOrMakeCreationContext(EntityHandles, FMassArchetypeEntityCollection(TargetArchetypeHandle, MoveTemp(TargetArchetypeEntityRanges)))
```

<a id="sym-1458782"></a>

## FMassEntityManager::BatchCreateReservedEntities

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 830 · function

```
TSharedRef<FMassEntityManager::FEntityCreationContext> FMassEntityManager::BatchCreateReservedEntities(const FMassArchetypeHandle & ArchetypeHandle,const FMassArchetypeSharedFragmentValues & SharedFragmentValues,TConstArrayView<FMassEntityHandle> ReservedEntities)
```

AST с фрагментами · строки 830–841

```
833 Фрагмент с неоднозначным синтаксисом — CHECK_SYNC_API_RETURN(return FMassObserverManager::FCreationContext::DebugCreateDummyCreationContext())
833 Операция — ;
834 Вызывает checkf(!ReservedEntities.IsEmpty(), TEXT("No reserved entities given to batch create."))
836 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Mass_BatchCreateReservedEntities)
838 Возвращает InternalBatchCreateReservedEntities( GetOrCreateSuitableArchetype(ArchetypeHandle, SharedFragmentValues.GetBitSet()) , SharedFragmentValues, ReservedEntities, /*bCreateContext=*/true).ToSharedRef()
```

<a id="sym-1458783"></a>

## FMassEntityManager::BatchCreateEntities

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 843 · function

```
TSharedRef<FMassEntityManager::FEntityCreationContext> FMassEntityManager::BatchCreateEntities(const FMassArchetypeHandle & ArchetypeHandle,const FMassArchetypeSharedFragmentValues & SharedFragmentValues,const int32 Count,TArray<FMassEntityHandle> & InOutEntities)
```

AST с фрагментами · строки 843–859

```
846 Фрагмент с неоднозначным синтаксисом — CHECK_SYNC_API_RETURN(return FMassObserverManager::FCreationContext::DebugCreateDummyCreationContext())
846 Операция — ;
847 Вызывает testableCheckfReturn(ArchetypeHandle.IsValid(), return FMassObserverManager::FCreationContext::DebugCreateDummyCreationContext() , TEXT("%hs expecting a valid ArchetypeHandle"), __FUNCTION__)
850 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Mass_BatchCreateEntities)
852 Вызывает MASS_BREAKPOINT(UE::Mass::Debug::FBreakpoint::CheckCreateEntityBreakpoints(ArchetypeHandle))
854 Объявляет — TConstArrayView<FMassEntityHandle> ReservedEntities = BatchReserveEntities(Count, InOutEntities);
856 Возвращает InternalBatchCreateReservedEntities( GetOrCreateSuitableArchetype(ArchetypeHandle, SharedFragmentValues.GetBitSet()) , SharedFragmentValues, ReservedEntities, /*bCreateContext=*/true).ToSharedRef()
```

<a id="sym-1458784"></a>

## FMassEntityManager::BatchCreateEntitiesAsyncUnsafe

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 861 · function

```
void FMassEntityManager::BatchCreateEntitiesAsyncUnsafe(const FMassArchetypeHandle & ArchetypeHandle,const FMassArchetypeSharedFragmentValues & SharedFragmentValues,const int32 Count,TArray<FMassEntityHandle> & InOutEntities)
```

AST · строки 861–873

```
864 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Mass_BatchCreateEntitiesAsyncUnsafe)
866 Вызывает testableCheckfReturn(ArchetypeHandle.IsValid(), return, TEXT("%hs expecting a valid ArchetypeHandle"), __FUNCTION__)
868 Вызывает MASS_BREAKPOINT(UE::Mass::Debug::FBreakpoint::CheckCreateEntityBreakpoints(ArchetypeHandle))
870 Объявляет — TConstArrayView<FMassEntityHandle> ReservedEntities = BatchReserveEntities(Count, InOutEntities);
872 Вызывает InternalBatchCreateReservedEntities(ArchetypeHandle, SharedFragmentValues, ReservedEntities, /*bCreateContext=*/false)
```

<a id="sym-1458785"></a>

## FMassEntityManager::InternalBatchCreateReservedEntities

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 875 · function

```
TSharedPtr<FMassEntityManager::FEntityCreationContext> FMassEntityManager::InternalBatchCreateReservedEntities(const FMassArchetypeHandle & ArchetypeHandle,const FMassArchetypeSharedFragmentValues & SharedFragmentValues,TConstArrayView<FMassEntityHandle> ReservedEntities,const bool bCreateContext)
```

AST с фрагментами · строки 875–905

```
880 Объявляет — FMassArchetypeData* ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandle(ArchetypeHandle);
881 Вызывает checkf(ArchetypeData, TEXT("Functions calling into this one are required to verify that the archetype handle is valid"))
883 Вызывает MASS_BREAKPOINT(UE::Mass::Debug::FBreakpoint::CheckCreateEntityBreakpoints(ArchetypeHandle))
885 Перебор — for (FMassEntityHandle Entity : ReservedEntities)
887   Вызывает check(IsEntityValid(Entity))
888   Объявляет — const UE::Mass::IEntityStorageInterface::EEntityState EntityState = GetEntityStorageInterface().GetEntityState(Entity.Index);
889   Вызывает checkf(EntityState == UE::Mass::IEntityStorageInterface::EEntityState::Reserved, TEXT("Trying to build entities that are not reserved. Check all handles are reserved or consider using BatchCreateEntities"))
891   Вызывает GetEntityStorageInterface().SetArchetypeFromShared(Entity.Index, ArchetypeHandle.DataPtr)
894 Объявляет — FMassArchetypeEntityCollection::FEntityRangeArray TargetArchetypeEntityRanges;
895 Вызывает ArchetypeData->BatchAddEntities(ReservedEntities, SharedFragmentValues, TargetArchetypeEntityRanges)
897 Вызывает UE_TRACE_MASS_ENTITIES_CREATED(ReservedEntities, *ArchetypeData)
899 Если (bCreateContext)
901   Возвращает ObserverManager.GetOrMakeCreationContext(ReservedEntities, FMassArchetypeEntityCollection(ArchetypeHandle, MoveTemp(TargetArchetypeEntityRanges)))
904 Возвращает nullptr
```

<a id="sym-1458786"></a>

## FMassEntityManager::DestroyEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 907 · function

```
void FMassEntityManager::DestroyEntity(FMassEntityHandle Entity)
```

AST с фрагментами · строки 907–926

```
909 Вызывает CHECK_SYNC_API()
911 Вызывает CheckIfEntityIsActive(Entity)
913 Объявляет — FMassArchetypeData* Archetype = GetEntityStorageInterface().GetArchetype(Entity.Index);
915 Вызывает MASS_BREAKPOINT(UE::Mass::Debug::FBreakpoint::CheckDestroyEntityBreakpoints(Entity))
917 Если (Archetype)
919   Вызывает ObserverManager.OnPreEntityDestroyed(Archetype->GetCompositionDescriptor(), Entity)
920   Вызывает Archetype->RemoveEntity(Entity)
923 Вызывает UE_TRACE_MASS_ENTITY_DESTROYED(Entity)
925 Вызывает InternalReleaseEntity(Entity)
```

<a id="sym-1458787"></a>

## FMassEntityManager::BatchDestroyEntities

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 928 · function

```
void FMassEntityManager::BatchDestroyEntities(TConstArrayView<FMassEntityHandle> InEntities)
```

AST с фрагментами · строки 928–965

```
930 Вызывает CHECK_SYNC_API()
931 Вызывает checkf(ObserverManager.IsLocked() == false, TEXT("%hs: Trying to destroy entities while observers are locked - remove-observers won't get triggered in time to read fragments being removed."), __FUNCTION__)
933 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Mass_BatchDestroyEntities)
935 Вызывает MASS_BREAKPOINT(UE::Mass::Debug::FBreakpoint::CheckDestroyEntityBreakpoints(InEntities))
937 Объявляет — TArray<FMassEntityHandle> ValidEntityHandles;
938 Вызывает ValidEntityHandles.Reserve(InEntities.Num())
940 Перебор — for (const FMassEntityHandle Entity : InEntities)
942   Если (GetEntityStorageInterface().IsValidIndex(Entity.Index) == false)
944     Переходит к следующей итерации — continue;
947   Объявляет — const int32 SerialNumber = GetEntityStorageInterface().GetSerialNumber(Entity.Index);
948   Если (SerialNumber != Entity.SerialNumber)
950     Переходит к следующей итерации — continue;
953   Если (FMassArchetypeData* Archetype = GetEntityStorageInterface().GetArchetype(Entity.Index))
955     Вызывает ObserverManager.OnPreEntityDestroyed(Archetype->GetCompositionDescriptor(), Entity)
956     Вызывает Archetype->RemoveEntity(Entity)
957     Вызывает ValidEntityHandles.Add(Entity)
962 Вызывает UE_TRACE_MASS_ENTITIES_DESTROYED(InEntities)
964 Вызывает GetEntityStorageInterface().Release(InEntities)
```

<a id="sym-1458788"></a>

## FMassEntityManager::BatchDestroyEntityChunks

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 967 · function

```
void FMassEntityManager::BatchDestroyEntityChunks(const FMassArchetypeEntityCollection & EntityCollection)
```

AST · строки 967–970

```
969 Вызывает BatchDestroyEntityChunks(MakeArrayView(&EntityCollection, 1))
```

<a id="sym-1458789"></a>

## FMassEntityManager::BatchDestroyEntityChunks

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 972 · function

```
void FMassEntityManager::BatchDestroyEntityChunks(TConstArrayView<FMassArchetypeEntityCollection> Collections)
```

AST с фрагментами · строки 972–1002

```
974 Вызывает CHECK_SYNC_API()
975 Вызывает checkf(ObserverManager.IsLocked() == false, TEXT("%hs: Trying to destroy entities while observers are locked - remove-observers won't get triggered in time to read fragments being removed."), __FUNCTION__)
977 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Mass_BatchDestroyEntityChunks)
979 Объявляет — TArray<FMassEntityHandle> EntitiesRemoved;
980 Объявляет — FMassProcessingContext ProcessingContext(*this);
982 Перебор — for (const FMassArchetypeEntityCollection& EntityCollection : Collections)
984   Вызывает EntitiesRemoved.Reset()
985   Если (ensureMsgf(EntityCollection.GetArchetype().IsValid() && EntityCollection.IsUpToDate(), TEXT("Provided collection is out of data")))
987     Вызывает ObserverManager.OnPreEntitiesDestroyed(ProcessingContext, EntityCollection)
989     Вызывает checkf(EntityCollection.IsUpToDate(), TEXT("Remove-type observers resulted in additional mutating of entity composition. This is not allowed."))
991     Объявляет — FMassArchetypeData& ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(EntityCollection.GetArchetype());
992     Вызывает ArchetypeData.BatchDestroyEntityChunks(EntityCollection.GetRanges(), EntitiesRemoved)
994     Вызывает GetEntityStorageInterface().Release(EntitiesRemoved)
996   Иначе
998     Вызывает UE::Mass::Private::ConvertArchetypelessSubchunksIntoEntityHandles(EntityCollection.GetRanges(), EntitiesRemoved)
999     Вызывает GetEntityStorageInterface().ForceRelease(EntitiesRemoved)
```

<a id="sym-1458790"></a>

## FMassEntityManager::BatchGroupEntities

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1004 · function

```
void FMassEntityManager::BatchGroupEntities(const UE::Mass::FArchetypeGroupHandle GroupHandle,TConstArrayView<FMassArchetypeEntityCollection> Collections)
```

AST · строки 1004–1042

```
1006 Вызывает CHECK_SYNC_API()
1008 Если (GroupHandle.IsValid() == false)
1010   Вызывает UE_LOGF(LogMass, Warning, "%s called with an invalid GroupHandle", __FUNCTION__)
1011   Завершает вызов без значения
1014 Объявляет — TArray<FMassEntityHandle> EntitiesBeingMoved;
1016 Перебор — for (const FMassArchetypeEntityCollection& EntityCollection : Collections)
1018   Если (EntityCollection.GetArchetype().IsValid())
1020     Объявляет — FMassArchetypeData& CurrentArchetype = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(EntityCollection.GetArchetype());
1021     Если (CurrentArchetype.IsInGroup(GroupHandle) == false)
1023       Объявляет — UE::Mass::FArchetypeGroups NewGroups = CurrentArchetype.GetGroups();
1024       Вызывает NewGroups.Add(GroupHandle)
1026       Объявляет — const FMassArchetypeHandle NewArchetypeHandle = InternalCreateSimilarArchetype(EntityCollection.GetArchetype().DataPtr, MoveTemp(NewGroups));
1028       Вызывает EntitiesBeingMoved.Reset()
1029       Вызывает CurrentArchetype.BatchMoveEntitiesToAnotherArchetype(EntityCollection, *NewArchetypeHandle.DataPtr.Get(), EntitiesBeingMoved // we need something like the following to support observers //, bTagsAddedAreObserved ? &NewArchetypeEntityRanges : nullptr )
1034       Перебор — for (const FMassEntityHandle& Entity : EntitiesBeingMoved)
1036         Вызывает check(GetEntityStorageInterface().IsValidIndex(Entity.Index))
1037         Вызывает GetEntityStorageInterface().SetArchetypeFromShared(Entity.Index, NewArchetypeHandle.DataPtr)
```

<a id="sym-1458791"></a>

## FMassEntityManager::BatchGroupEntities

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1044 · function

```
void FMassEntityManager::BatchGroupEntities(const UE::Mass::FArchetypeGroupHandle GroupHandle,TConstArrayView<FMassEntityHandle> InEntities)
```

AST · строки 1044–1049

```
1046 Объявляет — TArray<FMassArchetypeEntityCollection> Collections;
1047 Вызывает UE::Mass::Utils::CreateEntityCollections(*this, InEntities, FMassArchetypeEntityCollection::FoldDuplicates, Collections)
1048 Вызывает BatchGroupEntities(GroupHandle, Collections)
```

<a id="sym-1458792"></a>

## FMassEntityManager::RemoveEntityFromGroupType

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1051 · function

```
void FMassEntityManager::RemoveEntityFromGroupType(FMassEntityHandle EntityHandle,UE::Mass::FArchetypeGroupType GroupType)
```

AST · строки 1051–1067

```
1053 Вызывает CHECK_SYNC_API()
1055 Объявляет — const FMassArchetypeHandle CurrentArchetypeHandle = GetArchetypeForEntity(EntityHandle);
1056 Если (FMassArchetypeData* CurrentArchetype = CurrentArchetypeHandle.DataPtr.Get())
1058   Если (CurrentArchetype->IsInGroupOfType(GroupType))
1060     Объявляет — const FMassArchetypeHandle NewArchetypeHandle = InternalCreateSimilarArchetype(CurrentArchetypeHandle.DataPtr, CurrentArchetype->GetGroups().Remove(GroupType));
1062     Вызывает CurrentArchetype->MoveEntityToAnotherArchetype(EntityHandle, *NewArchetypeHandle.DataPtr.Get())
1064     Вызывает GetEntityStorageInterface().SetArchetypeFromShared(EntityHandle.Index, NewArchetypeHandle.DataPtr)
```

<a id="sym-1458793"></a>

## FMassEntityManager::GetGroupForEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1069 · function

```
UE::Mass::FArchetypeGroupHandle FMassEntityManager::GetGroupForEntity(FMassEntityHandle EntityHandle,UE::Mass::FArchetypeGroupType GroupType) const
```

AST · строки 1069–1077

```
1071 Если (FMassArchetypeData* CurrentArchetype = GetArchetypeForEntity(EntityHandle).DataPtr.Get())
1073   Возвращает UE::Mass::FArchetypeGroupHandle(GroupType, CurrentArchetype->GetGroups().GetID(GroupType))
1076 Возвращает UE::Mass::FArchetypeGroupHandle()
```

<a id="sym-1458794"></a>

## FMassEntityManager::FindOrAddArchetypeGroupType

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1079 · function

```
UE::Mass::FArchetypeGroupType FMassEntityManager::FindOrAddArchetypeGroupType(const FName GroupName)
```

AST · строки 1079–1091

```
1081 Вызывает LLM_SCOPE_BYNAME(TEXT("Mass/EntityManager"))
1082 Объявляет — const int32* FoundGroupIndex = GroupNameToTypeIndex.Find(GroupName);
1083 Если (LIKELY(FoundGroupIndex))
1085   Возвращает UE::Mass::FArchetypeGroupType(*FoundGroupIndex)
1088 Объявляет — const int32 NewGroupIndex = GroupTypes.Add(GroupName);
1089 Вызывает GroupNameToTypeIndex.Add(GroupName, NewGroupIndex)
1090 Возвращает UE::Mass::FArchetypeGroupType(NewGroupIndex)
```

<a id="sym-1458795"></a>

## FMassEntityManager::GetGroupsForArchetype

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1093 · function

```
const UE::Mass::FArchetypeGroups & FMassEntityManager::GetGroupsForArchetype(const FMassArchetypeHandle & ArchetypeHandle) const
```

Границы Ctags · строки 1093–1102

```
1095 Если (ArchetypeHandle.IsValid() == false)
1097   Объявляет — static UE::Mass::FArchetypeGroups DummyGroups;
1098   Возвращает DummyGroups
1101 Возвращает ArchetypeHandle.DataPtr->GetGroups()
```

<a id="sym-1458796"></a>

## FMassEntityManager::AddFragmentToEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1104 · function

```
void FMassEntityManager::AddFragmentToEntity(FMassEntityHandle Entity,TNotNull<const UScriptStruct * > FragmentType)
```

AST · строки 1104–1113

```
1106 Вызывает CHECK_SYNC_API()
1108 Вызывает CheckIfEntityIsActive(Entity)
1110 Объявляет — FMassFragmentBitSet AddedBits = InternalAddFragmentListToEntityChecked(Entity, FMassFragmentBitSet(FragmentType));
1112 Вызывает ObserverManager.OnPostCompositionAdded(Entity, AddedBits)
```

<a id="sym-1458797"></a>

## FMassEntityManager::AddFragmentToEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1115 · function

```
void FMassEntityManager::AddFragmentToEntity(FMassEntityHandle Entity,TNotNull<const UScriptStruct * > FragmentType,const FStructInitializationCallback & Initializer)
```

AST · строки 1115–1128

```
1117 Вызывает CHECK_SYNC_API()
1119 Вызывает CheckIfEntityIsActive(Entity)
1121 Объявляет — FMassFragmentBitSet Fragments = InternalAddFragmentListToEntityChecked(Entity, FMassFragmentBitSet(FragmentType));
1122 Объявляет — FMassArchetypeData* CurrentArchetype = GetEntityStorageInterface().GetArchetype(Entity.Index);
1123 Вызывает check(CurrentArchetype)
1124 Объявляет — void* FragmentData = CurrentArchetype->GetMutableFragmentDataForEntity(FragmentType, Entity);
1125 Вызывает Initializer(FragmentData, *FragmentType)
1127 Вызывает ObserverManager.OnPostCompositionAdded(Entity, Fragments)
```

<a id="sym-1458798"></a>

## FMassEntityManager::AddFragmentListToEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1130 · function

```
void FMassEntityManager::AddFragmentListToEntity(FMassEntityHandle Entity,TConstArrayView<const UScriptStruct * > FragmentList)
```

AST · строки 1130–1139

```
1132 Вызывает CHECK_SYNC_API()
1134 Вызывает CheckIfEntityIsActive(Entity)
1136 Объявляет — const FMassElementBitSet AddedElements(InternalAddFragmentListToEntityChecked(Entity, FMassElementBitSet(FragmentList)));
1138 Вызывает ObserverManager.OnPostCompositionAdded(Entity, AddedElements)
```

<a id="sym-1458799"></a>

## FMassEntityManager::AddCompositionToEntity_GetDelta

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1141 · function

```
void FMassEntityManager::AddCompositionToEntity_GetDelta(FMassEntityHandle Entity,FMassArchetypeCompositionDescriptor & InOutDescriptor,const FMassArchetypeSharedFragmentValues * AddedSharedFragmentValues)
```

AST · строки 1141–1187

```
1143 Вызывает CHECK_SYNC_API()
1145 Вызывает CheckIfEntityIsActive(Entity)
1147 Объявляет — FMassArchetypeData* OldArchetype = GetEntityStorageInterface().GetArchetype(Entity.Index);
1148 Вызывает check(OldArchetype)
1150 Вызывает InOutDescriptor.Remove(OldArchetype->GetCompositionDescriptor())
1152 Вызывает ensureMsgf(InOutDescriptor.HasAny<FMassChunkFragment>() == false, TEXT("Adding new chunk fragments is not supported"))
1153 Вызывает ensureMsgf(InOutDescriptor.HasAny<FMassSharedFragment>() == false || (AddedSharedFragmentValues && AddedSharedFragmentValues->DoesMatchComposition(InOutDescriptor)) , TEXT("When adding new shared fragments it's required to provide values for said fragments"))
1157 Если (InOutDescriptor.IsEmpty() == false)
1159   Объявляет — FMassArchetypeCompositionDescriptor NewDescriptor = OldArchetype->GetCompositionDescriptor();
1160   Вызывает NewDescriptor.Append(InOutDescriptor)
1162   Объявляет — const FMassArchetypeHandle NewArchetypeHandle = CreateArchetype(NewDescriptor, FMassArchetypeCreationParams(*OldArchetype));
1164   Если (ensure(NewArchetypeHandle.DataPtr.Get() != OldArchetype))
1167     Объявляет — FMassArchetypeData& NewArchetype = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(NewArchetypeHandle);
1168     Вызывает NewArchetype.CopyDebugNamesFrom(*OldArchetype)
1169     Если (AddedSharedFragmentValues)
1172       Объявляет — FMassArchetypeSharedFragmentValues CurrentSharedFragment = OldArchetype->GetSharedFragmentValues(Entity);
1173       Вызывает CurrentSharedFragment.Append(*AddedSharedFragmentValues)
1174       Вызывает CurrentSharedFragment.Sort()
1175       Вызывает OldArchetype->MoveEntityToAnotherArchetype(Entity, NewArchetype, &CurrentSharedFragment)
1177     Иначе
1179       Вызывает OldArchetype->MoveEntityToAnotherArchetype(Entity, NewArchetype)
1182     Вызывает GetEntityStorageInterface().SetArchetypeFromShared(Entity.Index, NewArchetypeHandle.DataPtr)
1184     Вызывает ObserverManager.OnPostCompositionAdded(Entity, InOutDescriptor)
```

<a id="sym-1458800"></a>

## FMassEntityManager::RemoveCompositionFromEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1189 · function

```
void FMassEntityManager::RemoveCompositionFromEntity(FMassEntityHandle Entity,const FMassArchetypeCompositionDescriptor & InDescriptor)
```

AST · строки 1189–1232

```
1191 Вызывает CHECK_SYNC_API()
1193 Вызывает CheckIfEntityIsActive(Entity)
1195 Если (InDescriptor.IsEmpty() == false)
1197   Объявляет — FMassArchetypeData* OldArchetype = GetEntityStorageInterface().GetArchetype(Entity.Index);
1198   Вызывает check(OldArchetype)
1200   Объявляет — FMassArchetypeCompositionDescriptor NewDescriptor = OldArchetype->GetCompositionDescriptor();
1201   Вызывает NewDescriptor.Remove(InDescriptor)
1203   Вызывает ensureMsgf(InDescriptor.HasAny<FMassChunkFragment>() == false, TEXT("Removing chunk fragments is not supported"))
1205   Если (NewDescriptor.IsEquivalent(OldArchetype->GetCompositionDescriptor()) == false)
1207     Вызывает ObserverManager.OnPreCompositionRemoved(Entity, InDescriptor)
1209     Объявляет — const FMassArchetypeHandle NewArchetypeHandle = CreateArchetype(NewDescriptor, FMassArchetypeCreationParams(*OldArchetype));
1211     Если (ensure(NewArchetypeHandle.DataPtr.Get() != OldArchetype))
1214       Объявляет — FMassArchetypeData& NewArchetype = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(NewArchetypeHandle);
1215       Вызывает NewArchetype.CopyDebugNamesFrom(*OldArchetype)
1216       Если (InDescriptor.GetElementsBitSet().HasAnySharedElements() == false)
1218         Вызывает OldArchetype->MoveEntityToAnotherArchetype(Entity, NewArchetype)
1220       Иначе
1223         Объявляет — FMassArchetypeSharedFragmentValues CurrentSharedFragment = OldArchetype->GetSharedFragmentValues(Entity);
1224         Вызывает CurrentSharedFragment.Remove(InDescriptor)
1225         Вызывает CurrentSharedFragment.Sort()
1226         Вызывает OldArchetype->MoveEntityToAnotherArchetype(Entity, NewArchetype, &CurrentSharedFragment)
1228       Вызывает GetEntityStorageInterface().SetArchetypeFromShared(Entity.Index, NewArchetypeHandle.DataPtr)
```

<a id="sym-1458801"></a>

## FMassEntityManager::GetArchetypeComposition

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1234 · function

```
FMassArchetypeCompositionDescriptor FMassEntityManager::GetArchetypeComposition(const FMassArchetypeHandle & ArchetypeHandle) const
```

AST · строки 1234–1238

```
1236 Объявляет — const FMassArchetypeData& ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(ArchetypeHandle);
1237 Возвращает ArchetypeData.GetCompositionDescriptor()
```

<a id="sym-1458802"></a>

## FMassEntityManager::InternalBuildEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1240 · function

```
void FMassEntityManager::InternalBuildEntity(FMassEntityHandle Entity,const FMassArchetypeHandle & ArchetypeHandle,const FMassArchetypeSharedFragmentValues & SharedFragmentValues)
```

AST с фрагментами · строки 1240–1248

```
1242 Объявляет — const TSharedPtr<FMassArchetypeData>& NewArchetype = ArchetypeHandle.DataPtr;
1243 Вызывает GetEntityStorageInterface().SetArchetypeFromShared(Entity.Index, ArchetypeHandle.DataPtr)
1244 Вызывает NewArchetype->AddEntity(Entity, SharedFragmentValues)
1246 Вызывает UE_TRACE_MASS_ENTITY_CREATED(Entity, *NewArchetype)
1247 Вызывает ObserverManager.OnPostEntityCreated(Entity, NewArchetype->GetCompositionDescriptor())
```

<a id="sym-1458803"></a>

## FMassEntityManager::InternalReleaseEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1250 · function

```
void FMassEntityManager::InternalReleaseEntity(FMassEntityHandle Entity)
```

AST · строки 1250–1254

```
1253 Вызывает GetEntityStorageInterface().ForceReleaseOne(Entity)
```

<a id="sym-1458804"></a>

## FMassEntityManager::InternalAddFragmentListToEntityChecked

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1256 · function

```
FMassElementBitSet FMassEntityManager::InternalAddFragmentListToEntityChecked(FMassEntityHandle Entity,const FMassElementBitSet & FragmentList)
```

AST · строки 1256–1275

```
1258 Объявляет — TSharedPtr<FMassArchetypeData>& OldArchetype = GetEntityStorageInterface().GetArchetypeAsShared(Entity.Index);
1259 Вызывает check(OldArchetype)
1261 Объявляет — FMassElementBitSet SparseElements = FMassElementBitSet::GetAllSparseElements() & FragmentList;
1262 Объявляет — FMassElementBitSet RegularElements = FragmentList - SparseElements;
1264 Объявляет — FMassFragmentBitSet NewFragments = RegularElements - OldArchetype->GetCompositionBitSet();
1265 Если (NewFragments.IsEmpty() == false)
1267   Вызывает InternalAddFragmentListToEntity(Entity, NewFragments)
1269 Если (SparseElements.IsEmpty() == false)
1271   Вызывает AddSparseElementsToEntity(Entity, SparseElements)
1274 Возвращает NewFragments + SparseElements
```

<a id="sym-1458805"></a>

## FMassEntityManager::InternalAddFragmentListToEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1277 · function

```
void FMassEntityManager::InternalAddFragmentListToEntity(FMassEntityHandle Entity,const FMassElementBitSet & FragmentList)
```

AST · строки 1277–1294

```
1279 Вызывает checkf(FragmentList.IsEmpty() == false, TEXT("%hs is intended for internal calls with non empty NewFragments parameter"), __FUNCTION__)
1280 Вызывает check(GetEntityStorageInterface().IsValidIndex(Entity.Index))
1281 Объявляет — TSharedPtr<FMassArchetypeData>& OldArchetype = GetEntityStorageInterface().GetArchetypeAsShared(Entity.Index);
1282 Вызывает check(OldArchetype.IsValid())
1285 Объявляет — const FMassArchetypeHandle NewArchetypeHandle = CreateArchetype(OldArchetype, FragmentList);
1286 Вызывает checkf(NewArchetypeHandle.DataPtr != OldArchetype, TEXT("%hs is intended for internal calls with non overlapping fragment list."), __FUNCTION__)
1289 Объявляет — FMassArchetypeData& NewArchetype = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(NewArchetypeHandle);
1290 Вызывает NewArchetype.CopyDebugNamesFrom(*OldArchetype)
1291 Вызывает OldArchetype->MoveEntityToAnotherArchetype(Entity, NewArchetype)
1293 Вызывает GetEntityStorageInterface().SetArchetypeFromShared(Entity.Index, NewArchetypeHandle.DataPtr)
```

<a id="sym-1458806"></a>

## FMassEntityManager::AddFragmentInstanceListToEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1296 · function

```
void FMassEntityManager::AddFragmentInstanceListToEntity(FMassEntityHandle Entity,TConstArrayView<FInstancedStruct> FragmentInstanceList)
```

AST · строки 1296–1310

```
1298 Вызывает CHECK_SYNC_API()
1300 Вызывает CheckIfEntityIsActive(Entity)
1301 Вызывает checkf(FragmentInstanceList.Num() > 0, TEXT("Need to specify at least one fragment instances for this operation"))
1303 Объявляет — const FMassArchetypeCompositionDescriptor Descriptor(InternalAddFragmentListToEntityChecked(Entity, FMassFragmentBitSet(FragmentInstanceList)));
1305 Объявляет — FMassArchetypeData* CurrentArchetype = GetEntityStorageInterface().GetArchetype(Entity.Index);
1306 Вызывает check(CurrentArchetype)
1307 Вызывает CurrentArchetype->SetFragmentsData(Entity, FragmentInstanceList)
1309 Вызывает ObserverManager.OnPostCompositionAdded(Entity, Descriptor)
```

<a id="sym-1458807"></a>

## FMassEntityManager::RemoveFragmentFromEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1312 · function

```
void FMassEntityManager::RemoveFragmentFromEntity(FMassEntityHandle Entity,const UScriptStruct * FragmentType)
```

AST · строки 1312–1315

```
1314 Вызывает RemoveFragmentListFromEntity(Entity, MakeArrayView(&FragmentType, 1))
```

<a id="sym-1458808"></a>

## FMassEntityManager::RemoveFragmentListFromEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1317 · function

```
void FMassEntityManager::RemoveFragmentListFromEntity(FMassEntityHandle EntityHandle,TConstArrayView<const UScriptStruct * > FragmentList)
```

AST · строки 1317–1363

```
1319 Вызывает CHECK_SYNC_API()
1321 Вызывает CheckIfEntityIsActive(EntityHandle)
1323 Объявляет — FMassArchetypeData* OldArchetype = GetEntityStorageInterface().GetArchetype(EntityHandle.Index);
1324 Вызывает check(OldArchetype)
1326 Объявляет — const FMassElementBitSet FragmentsToRemove(FragmentList);
1327 Объявляет — const FMassElementBitSet SparseElements = FragmentsToRemove.GetSparseElements();
1328 Объявляет — const bool bRegularFragmentsChange = OldArchetype->GetCompositionBitSet().HasAny(FragmentsToRemove);
1330 Если (bRegularFragmentsChange)
1333   Объявляет — const FMassArchetypeCompositionDescriptor NewComposition(OldArchetype->GetCompositionBitSet() - FragmentsToRemove);
1334   Объявляет — const FMassArchetypeHandle NewArchetypeHandle = CreateArchetype(NewComposition, FMassArchetypeCreationParams(*OldArchetype));
1337   Вызывает ObserverManager.OnPreCompositionRemoved(EntityHandle, OldArchetype->GetCompositionBitSet().GetOverlap(FragmentsToRemove))
1340   Объявляет — FMassArchetypeData& NewArchetype = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(NewArchetypeHandle);
1341   Вызывает NewArchetype.CopyDebugNamesFrom(*OldArchetype)
1342   Объявляет — const FMassArchetypeSharedFragmentValues& OldSharedFragmentValues = OldArchetype->GetSharedFragmentValues(EntityHandle.Index);
1343   Объявляет — FMassArchetypeSharedFragmentValues NewSharedFragmentValues(OldSharedFragmentValues);
1344   Вызывает NewSharedFragmentValues.Remove(FragmentsToRemove.GetSharedFragments())
1346   Вызывает NewSharedFragmentValues.Sort()
1348   Вызывает OldArchetype->MoveEntityToAnotherArchetype(EntityHandle, NewArchetype, &NewSharedFragmentValues)
1350   Вызывает GetEntityStorageInterface().SetArchetypeFromShared(EntityHandle.Index, NewArchetypeHandle.DataPtr)
1352 Если (SparseElements.IsEmpty() == false)
1355   Объявляет — FMassArchetypeData* CurrentArchetype = bRegularFragmentsChange ? GetEntityStorageInterface().GetArchetype(EntityHandle.Index) : OldArchetype;
1359   Вызывает check(CurrentArchetype)
1361   Вызывает CurrentArchetype->RemoveSparseElementFromEntity(EntityHandle, SparseElements)
```

<a id="sym-1458809"></a>

## FMassEntityManager::SwapTagsForEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1365 · function

```
void FMassEntityManager::SwapTagsForEntity(FMassEntityHandle Entity,TNotNull<const UScriptStruct * > OldTagType,TNotNull<const UScriptStruct * > NewTagType)
```

AST · строки 1365–1402

```
1367 Вызывает CHECK_SYNC_API()
1369 Вызывает checkf(UE::Mass::IsA<FMassTag>(OldTagType), TEXT("%hs works only with tags while '%s' is not one."), __FUNCTION__, *GetPathNameSafe(OldTagType))
1370 Вызывает checkf(UE::Mass::IsA<FMassTag>(NewTagType), TEXT("%hs works only with tags while '%s' is not one."), __FUNCTION__, *GetPathNameSafe(NewTagType))
1372 Если (OldTagType == NewTagType || !ensureMsgf(UE::Mass::IsSparse(OldTagType) == false, TEXT("%hs: %s is a sparse element, not supported"), __FUNCTION__, *OldTagType->GetName()) || !ensureMsgf(UE::Mass::IsSparse(NewTagType) == false, TEXT("%hs: %s is a sparse element, not supported"), __FUNCTION__, *NewTagType->GetName()))
1376   Завершает вызов без значения
1379 Вызывает CheckIfEntityIsActive(Entity)
1381 Объявляет — TSharedPtr<FMassArchetypeData>& CurrentArchetype = GetEntityStorageInterface().GetArchetypeAsShared(Entity.Index);
1382 Вызывает check(CurrentArchetype)
1384 Объявляет — FMassElementBitSet NewCompositionBitSet = CurrentArchetype->GetCompositionBitSet();
1385 Вызывает NewCompositionBitSet.Remove(OldTagType)
1386 Вызывает NewCompositionBitSet.Add(NewTagType)
1388 Вызывает ensureMsgf(NewCompositionBitSet.IsEquivalent(CurrentArchetype->GetCompositionBitSet()) == false, TEXT("Failing this test at this point is unexpected."))
1390 Объявляет — const FMassArchetypeHandle NewArchetypeHandle = InternalCreateSimilarArchetype(CurrentArchetype, MoveTemp(NewCompositionBitSet));
1391 Вызывает checkSlow(NewArchetypeHandle.IsValid())
1393 Вызывает ObserverManager.OnPreCompositionRemoved(Entity, FMassElementBitSet(OldTagType))
1396 Вызывает CurrentArchetype->MoveEntityToAnotherArchetype(Entity, *NewArchetypeHandle.DataPtr.Get())
1399 Вызывает GetEntityStorageInterface().SetArchetypeFromShared(Entity.Index, NewArchetypeHandle.DataPtr)
1401 Вызывает ObserverManager.OnPostCompositionAdded(Entity, FMassElementBitSet(NewTagType))
```

<a id="sym-1458810"></a>

## FMassEntityManager::AddTagToEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1404 · function

```
void FMassEntityManager::AddTagToEntity(FMassEntityHandle Entity,TNotNull<const UScriptStruct * > TagType)
```

AST · строки 1404–1434

```
1406 Вызывает CHECK_SYNC_API()
1407 Вызывает checkf(UE::Mass::IsA<FMassTag>(TagType), TEXT("%hs works only with tags while '%s' is not one."), __FUNCTION__, *GetPathNameSafe(TagType))
1409 Вызывает CheckIfEntityIsActive(Entity)
1411 Если (UE::Mass::IsSparse(TagType) == false)
1413   Объявляет — TSharedPtr<FMassArchetypeData>& CurrentArchetype = GetEntityStorageInterface().GetArchetypeAsShared(Entity.Index);
1414   Вызывает check(CurrentArchetype)
1416   Если (CurrentArchetype->HasTagType(TagType) == false)
1418     Объявляет — FMassElementBitSet NewCompositionBitSet = CurrentArchetype->GetCompositionBitSet();
1419     Вызывает NewCompositionBitSet.Add(TagType)
1420     Объявляет — const FMassArchetypeHandle NewArchetypeHandle = InternalCreateSimilarArchetype(CurrentArchetype, MoveTemp(NewCompositionBitSet));
1421     Вызывает checkSlow(NewArchetypeHandle.IsValid())
1424     Вызывает CurrentArchetype->MoveEntityToAnotherArchetype(Entity, *NewArchetypeHandle.DataPtr.Get())
1425     Вызывает GetEntityStorageInterface().SetArchetypeFromShared(Entity.Index, NewArchetypeHandle.DataPtr)
1427     Вызывает ObserverManager.OnPostCompositionAdded(Entity, FMassElementBitSet(TagType))
1430 Иначе
1432   Объявляет — FStructView _ = AddSparseElementToEntity(Entity, TagType);
```

<a id="sym-1458811"></a>

## FMassEntityManager::RemoveTagFromEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1436 · function

```
void FMassEntityManager::RemoveTagFromEntity(FMassEntityHandle Entity,TNotNull<const UScriptStruct * > TagType)
```

AST · строки 1436–1467

```
1438 Вызывает CHECK_SYNC_API()
1439 Вызывает checkf(UE::Mass::IsA<FMassTag>(TagType), TEXT("%hs works only with tags while '%s' is not one."), __FUNCTION__, *GetPathNameSafe(TagType))
1441 Вызывает CheckIfEntityIsActive(Entity)
1443 Если (UE::Mass::IsSparse(TagType) == false)
1445   Объявляет — TSharedPtr<FMassArchetypeData>& CurrentArchetype = GetEntityStorageInterface().GetArchetypeAsShared(Entity.Index);
1446   Вызывает check(CurrentArchetype)
1448   Если (CurrentArchetype->HasTagType(TagType))
1450     Объявляет — FMassElementBitSet TagDelta(TagType);
1451     Объявляет — FMassElementBitSet NewComposition = CurrentArchetype->GetCompositionBitSet() - TagDelta;
1453     Вызывает ObserverManager.OnPreCompositionRemoved(Entity, MoveTemp(TagDelta))
1455     Объявляет — const FMassArchetypeHandle NewArchetypeHandle = InternalCreateSimilarArchetype(CurrentArchetype, MoveTemp(NewComposition));
1456     Вызывает checkSlow(NewArchetypeHandle.IsValid())
1459     Вызывает CurrentArchetype->MoveEntityToAnotherArchetype(Entity, *NewArchetypeHandle.DataPtr.Get())
1460     Вызывает GetEntityStorageInterface().SetArchetypeFromShared(Entity.Index, NewArchetypeHandle.DataPtr)
1463 Иначе
1465   Вызывает RemoveSparseElementFromEntity(Entity, TagType)
```

<a id="sym-1458812"></a>

## FMassEntityManager::AddSparseElementToEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1469 · function

```
FStructView FMassEntityManager::AddSparseElementToEntity(FMassEntityHandle EntityHandle,TNotNull<const UScriptStruct * > ElementType)
```

AST · строки 1469–1480

```
1471 Вызывает CHECK_SPARSE_ELEMENT(ElementType)
1473 Вызывает CHECK_SYNC_API_RETURN(return {})
1474 Вызывает CheckIfEntityIsActive(EntityHandle)
1476 Объявляет — TSharedPtr<FMassArchetypeData>& CurrentArchetype = GetEntityStorageInterface().GetArchetypeAsShared(EntityHandle.Index);
1477 Вызывает check(CurrentArchetype)
1479 Возвращает CurrentArchetype->AddSparseElementToEntity(EntityHandle, ElementType)
```

<a id="sym-1458813"></a>

## FMassEntityManager::AddSparseElementsToEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1482 · function

```
void FMassEntityManager::AddSparseElementsToEntity(FMassEntityHandle EntityHandle,const FMassElementBitSet & ElementsBitset)
```

AST · строки 1482–1498

```
1484 Вызывает CHECK_SYNC_API_RETURN(return)
1485 Вызывает CheckIfEntityIsActive(EntityHandle)
1487 Объявляет — TSharedPtr<FMassArchetypeData>& CurrentArchetype = GetEntityStorageInterface().GetArchetypeAsShared(EntityHandle.Index);
1488 Вызывает check(CurrentArchetype)
1490 Цикл — for (FMassElementBitSet::FIndexIterator It = ElementsBitset.GetIndexIterator(); It; ++It)
1492   Объявляет — const UScriptStruct* SparseElementType = FMassElementBitSet::GetTypeAtIndex(*It);
1493   Вызывает CA_ASSUME(SparseElementType)
1496   Объявляет — FStructView _ = CurrentArchetype->AddSparseElementToEntity(EntityHandle, SparseElementType);
```

<a id="sym-1458814"></a>

## FMassEntityManager::RemoveSparseElementFromEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1500 · function

```
void FMassEntityManager::RemoveSparseElementFromEntity(FMassEntityHandle EntityHandle,TNotNull<const UScriptStruct * > ElementType)
```

AST · строки 1500–1511

```
1502 Вызывает CHECK_SPARSE_ELEMENT(ElementType)
1504 Вызывает CHECK_SYNC_API()
1505 Вызывает CheckIfEntityIsActive(EntityHandle)
1507 Объявляет — TSharedPtr<FMassArchetypeData>& CurrentArchetype = GetEntityStorageInterface().GetArchetypeAsShared(EntityHandle.Index);
1508 Вызывает check(CurrentArchetype)
1510 Вызывает CurrentArchetype->RemoveSparseElementFromEntity(EntityHandle, ElementType)
```

<a id="sym-1458815"></a>

## FMassEntityManager::DoesEntityHaveElement

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1513 · function

```
bool FMassEntityManager::DoesEntityHaveElement(FMassEntityHandle Entity,TNotNull<const UScriptStruct * > ElementType) const
```

AST · строки 1513–1526

```
1515 Вызывает CHECK_ELEMENT(ElementType)
1517 Вызывает CheckIfEntityIsActive(Entity)
1518 Объявляет — const TSharedPtr<FMassArchetypeData>& CurrentArchetype = GetEntityStorageInterface().GetArchetypeAsShared(Entity.Index);
1519 Вызывает check(CurrentArchetype)
1520 Если (UE::Mass::IsSparse(ElementType))
1522   Возвращает CurrentArchetype->HasSparseElementForEntity(ElementType, Entity)
1525 Возвращает CurrentArchetype->GetCompositionBitSet().Contains(ElementType)
```

<a id="sym-1458816"></a>

## FMassEntityManager::BatchAddElementToEntities

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1528 · function

```
void FMassEntityManager::BatchAddElementToEntities(TConstArrayView<FMassEntityHandle> Entities,TNotNull<const UScriptStruct * > ElementType)
```

AST · строки 1528–1555

```
1530 Вызывает testableCheckfReturn(UE::Mass::Private::IsElement(ElementType) && !UE::Mass::IsA<FMassSharedFragment>(ElementType) && !UE::Mass::IsA<FMassConstSharedFragment>(ElementType) && !UE::Mass::IsA<FMassChunkFragment>(ElementType) , return , TEXT("%hs: Only tags, fragments, and sparse elements can be added via this API." " Shared fragments require a value, chunk fragments require dedicated APIs." " Type provided: %s") , __FUNCTION__, *ElementType->GetName())
1540 Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollections;
1541 Вызывает UE::Mass::Utils::CreateEntityCollections(*this, Entities, FMassArchetypeEntityCollection::EDuplicatesHandling::FoldDuplicates, EntityCollections)
1543 Если (UE::Mass::IsSparse(ElementType))
1545   Вызывает BatchAddSparseElementToEntities(EntityCollections, ElementType)
1547 Иначе
1547   Если (UE::Mass::IsA<FMassTag>(ElementType))
1549     Вызывает BatchChangeTagsForEntities(EntityCollections, FMassTagBitSet(ElementType), {})
1551   Иначе
1553     Вызывает BatchChangeFragmentCompositionForEntities(EntityCollections, FMassFragmentBitSet(ElementType), {})
```

<a id="sym-1458817"></a>

## FMassEntityManager::AddElementToEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1557 · function

```
void FMassEntityManager::AddElementToEntity(FMassEntityHandle EntityHandle,TNotNull<const UScriptStruct * > ElementType)
```

AST · строки 1557–1584

```
1559 Вызывает testableCheckfReturn(UE::Mass::Private::IsElement(ElementType) && !UE::Mass::IsA<FMassSharedFragment>(ElementType) && !UE::Mass::IsA<FMassConstSharedFragment>(ElementType) && !UE::Mass::IsA<FMassChunkFragment>(ElementType) , return , TEXT("%hs: Only tags, fragments, and sparse elements can be added via this API." " Shared fragments require a value, chunk fragments require dedicated APIs." " Type provided: %s") , __FUNCTION__, *ElementType->GetName())
1569 Если (UE::Mass::IsSparse(ElementType))
1571   Объявляет — TSharedPtr<FMassArchetypeData>& CurrentArchetype = GetEntityStorageInterface().GetArchetypeAsShared(EntityHandle.Index);
1572   Вызывает checkf(CurrentArchetype, TEXT("Entity (ID: %d, SN:%d) not assigned an archetype yet"), EntityHandle.Index, EntityHandle.SerialNumber)
1574   Объявляет — FStructView _ = CurrentArchetype->AddSparseElementToEntity(EntityHandle, ElementType);
1576 Иначе
1576   Если (UE::Mass::IsA<FMassTag>(ElementType))
1578     Вызывает AddTagToEntity(EntityHandle, ElementType)
1580   Иначе
1582     Вызывает AddFragmentToEntity(EntityHandle, ElementType)
```

<a id="sym-1458818"></a>

## FMassEntityManager::BatchRemoveElementFromEntities

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1586 · function

```
void FMassEntityManager::BatchRemoveElementFromEntities(TConstArrayView<FMassEntityHandle> Entities,TNotNull<const UScriptStruct * > ElementType)
```

AST · строки 1586–1612

```
1588 Вызывает CHECK_ELEMENT(ElementType)
1590 Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollections;
1591 Вызывает UE::Mass::Utils::CreateEntityCollections(*this, Entities, FMassArchetypeEntityCollection::EDuplicatesHandling::FoldDuplicates, EntityCollections)
1592 Если (UE::Mass::IsSparse(ElementType))
1594   Вызывает BatchRemoveSparseElementFromEntities(EntityCollections, ElementType)
1596 Иначе
1596   Если (UE::Mass::IsA<FMassTag>(ElementType))
1598     Вызывает BatchChangeTagsForEntities(EntityCollections, {}, FMassTagBitSet(ElementType))
1600   Иначе
1600     Если (UE::Mass::IsA<FMassSharedFragment>(ElementType))
1602       Вызывает BatchRemoveSharedFragmentFromEntities(EntityCollections, FMassSharedFragmentBitSet(ElementType))
1604     Иначе
1604       Если (UE::Mass::IsA<FMassConstSharedFragment>(ElementType))
1606         Вызывает BatchRemoveConstSharedFragmentFromEntities(EntityCollections, FMassConstSharedFragmentBitSet(ElementType))
1608       Иначе
1610         Вызывает BatchChangeFragmentCompositionForEntities(EntityCollections, {}, FMassFragmentBitSet(ElementType))
```

<a id="sym-1458819"></a>

## FMassEntityManager::RemoveElementFromEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1614 · function

```
void FMassEntityManager::RemoveElementFromEntity(FMassEntityHandle Entity,TNotNull<const UScriptStruct * > ElementType)
```

AST · строки 1614–1638

```
1616 Вызывает CHECK_ELEMENT(ElementType)
1618 Если (UE::Mass::IsSparse(ElementType))
1620   Вызывает RemoveSparseElementFromEntity(Entity, ElementType)
1622 Иначе
1622   Если (UE::Mass::IsA<FMassTag>(ElementType))
1624     Вызывает RemoveTagFromEntity(Entity, ElementType)
1626   Иначе
1626     Если (UE::Mass::IsA<FMassSharedFragment>(ElementType))
1628       Вызывает RemoveSharedFragmentFromEntity(Entity, ElementType)
1630     Иначе
1630       Если (UE::Mass::IsA<FMassConstSharedFragment>(ElementType))
1632         Вызывает RemoveConstSharedFragmentFromEntity(Entity, ElementType)
1634       Иначе
1636         Вызывает RemoveFragmentFromEntity(Entity, ElementType)
```

<a id="sym-1458820"></a>

## FMassEntityManager::SwapConstSharedFragmentForEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1640 · function

```
bool FMassEntityManager::SwapConstSharedFragmentForEntity(const FMassEntityHandle Entity,const FConstSharedStruct & InConstSharedFragment)
```

AST с фрагментами · строки 1640–1675

```
1642 Фрагмент с неоднозначным синтаксисом — CHECK_SYNC_API_RETURN(return false)
1642 Операция — ;
1644 Если (!ensureMsgf(InConstSharedFragment.IsValid(), TEXT("%hs parameter Fragment is expected to be valid"), __FUNCTION__))
1646   Возвращает false
1649 Вызывает testableCheckfReturn(ConstSharedFragmentsContainer.Find(InConstSharedFragment.GetScriptStruct()) != nullptr , return false , TEXT("Provided shared struct requires to be registered first (i.e., GetGetOrCreateConstSharedFragment)"))
1653 Вызывает CheckIfEntityIsActive(Entity)
1655 Объявляет — FMassArchetypeData* CurrentArchetype = GetEntityStorageInterface().GetArchetypeAsShared(Entity.Index).Get();
1656 Вызывает check(CurrentArchetype)
1658 Объявляет — const UScriptStruct* FragmentType = InConstSharedFragment.GetScriptStruct();
1659 Если (!CurrentArchetype->GetCompositionBitSet().Contains(FragmentType))
1662   Вызывает AddConstSharedFragmentToEntity(Entity, InConstSharedFragment)
1664 Иначе
1667   Вызывает ObserverManager.OnPreCompositionRemoved(Entity, FMassArchetypeCompositionDescriptor(FMassElementBitSet{FragmentType}))
1669   Вызывает CurrentArchetype->SetSharedFragmentsData(Entity, MakeArrayView<FConstSharedStruct>({ InConstSharedFragment }))
1671   Вызывает ObserverManager.OnPostCompositionAdded(Entity, FMassElementBitSet(FragmentType))
1674 Возвращает true
```

<a id="sym-1458821"></a>

## FMassEntityManager::AddConstSharedFragmentToEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1677 · function

```
bool FMassEntityManager::AddConstSharedFragmentToEntity(const FMassEntityHandle Entity,const FConstSharedStruct & InConstSharedFragment)
```

AST с фрагментами · строки 1677–1734

```
1679 Фрагмент с неоднозначным синтаксисом — CHECK_SYNC_API_RETURN(return false)
1679 Операция — ;
1681 Если (!ensureMsgf(InConstSharedFragment.IsValid(), TEXT("%hs parameter Fragment is expected to be valid"), __FUNCTION__))
1683   Возвращает false
1686 Вызывает testableCheckfReturn(ConstSharedFragmentsContainer.Find(InConstSharedFragment.GetScriptStruct()) != nullptr , return false , TEXT("Provided shared struct requires to be registered first (i.e., GetGetOrCreateConstSharedFragment)"))
1690 Вызывает CheckIfEntityIsActive(Entity)
1692 Объявляет — FMassArchetypeData* CurrentArchetype = GetEntityStorageInterface().GetArchetypeAsShared(Entity.Index).Get();
1693 Вызывает check(CurrentArchetype)
1695 Объявляет — const UScriptStruct* StructType = InConstSharedFragment.GetScriptStruct();
1696 Вызывает CA_ASSUME(StructType)
1697 Если (CurrentArchetype->GetCompositionDescriptor().Contains(StructType))
1699   Объявляет — const FMassArchetypeSharedFragmentValues& SharedFragmentValues = CurrentArchetype->GetSharedFragmentValues(Entity);
1700   Объявляет — FConstSharedStruct ExistingConstSharedStruct = SharedFragmentValues.GetConstSharedFragmentStruct(StructType);
1701   Если (ExistingConstSharedStruct == InConstSharedFragment || ExistingConstSharedStruct.CompareStructValues(InConstSharedFragment))
1704     Возвращает true
1706   Вызывает UE_LOGF(LogMass, Warning, "Changing shared fragment value of entities is not supported")
1707   Возвращает false
1710 Объявляет — FMassArchetypeCompositionDescriptor NewComposition(CurrentArchetype->GetCompositionDescriptor());
1711 Вызывает NewComposition.Add(StructType)
1712 Объявляет — const FMassArchetypeHandle NewArchetypeHandle = CreateArchetype(NewComposition, FMassArchetypeCreationParams(*CurrentArchetype));
1713 Вызывает check(NewArchetypeHandle.IsValid())
1714 Объявляет — FMassArchetypeData* NewArchetype = NewArchetypeHandle.DataPtr.Get();
1715 Вызывает check(NewArchetype)
1717 Вызывает NewArchetype->CopyDebugNamesFrom(*CurrentArchetype)
1719 Объявляет — const FMassArchetypeSharedFragmentValues& OldSharedFragmentValues = CurrentArchetype->GetSharedFragmentValues(Entity.Index);
1720 Вызывает check(!OldSharedFragmentValues.ContainsType(StructType))
1721 Объявляет — FMassArchetypeSharedFragmentValues NewSharedFragmentValues(OldSharedFragmentValues);
1722 Вызывает NewSharedFragmentValues.Add(InConstSharedFragment)
1723 Вызывает NewSharedFragmentValues.Sort()
1726 Вызывает CurrentArchetype->MoveEntityToAnotherArchetype(Entity, *NewArchetype, &NewSharedFragmentValues)
1729 Вызывает GetEntityStorageInterface().SetArchetypeFromShared(Entity.Index, NewArchetypeHandle.DataPtr)
1731 Вызывает ObserverManager.OnPostCompositionAdded(Entity, FMassElementBitSet(StructType))
1733 Возвращает true
```

<a id="sym-1458822"></a>

## FMassEntityManager::RemoveConstSharedFragmentFromEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1736 · function

```
bool FMassEntityManager::RemoveConstSharedFragmentFromEntity(const FMassEntityHandle Entity,TNotNull<const UScriptStruct * > ConstSharedFragmentType)
```

AST с фрагментами · строки 1736–1782

```
1738 Фрагмент с неоднозначным синтаксисом — CHECK_SYNC_API_RETURN(return false)
1738 Операция — ;
1740 Если (!ensureMsgf(UE::Mass::IsA<FMassConstSharedFragment>(ConstSharedFragmentType), TEXT("%hs parameter ConstSharedFragmentType is expected to be a FMassConstSharedFragment"), __FUNCTION__))
1742   Возвращает false
1745 Вызывает CheckIfEntityIsActive(Entity)
1747 Объявляет — FMassArchetypeData* CurrentArchetype = GetEntityStorageInterface().GetArchetypeAsShared(Entity.Index).Get();
1748 Вызывает check(CurrentArchetype)
1750 Если (!CurrentArchetype->GetCompositionDescriptor().Contains(ConstSharedFragmentType))
1753   Возвращает false
1756 Объявляет — FMassArchetypeCompositionDescriptor NewComposition(CurrentArchetype->GetCompositionDescriptor());
1757 Вызывает NewComposition.GetElementsBitSet().Remove(ConstSharedFragmentType)
1758 Объявляет — const FMassArchetypeHandle NewArchetypeHandle = CreateArchetype(NewComposition);
1759 Вызывает check(NewArchetypeHandle.IsValid())
1760 Объявляет — FMassArchetypeData* NewArchetype = NewArchetypeHandle.DataPtr.Get();
1761 Вызывает check(NewArchetype)
1763 Вызывает NewArchetype->CopyDebugNamesFrom(*CurrentArchetype)
1765 Объявляет — const FMassArchetypeSharedFragmentValues& OldSharedFragmentValues = CurrentArchetype->GetSharedFragmentValues(Entity.Index);
1766 Вызывает check(OldSharedFragmentValues.ContainsType(ConstSharedFragmentType))
1767 Объявляет — FMassArchetypeSharedFragmentValues NewSharedFragmentValues(OldSharedFragmentValues);
1769 Объявляет — const FMassConstSharedFragmentBitSet ToRemove(ConstSharedFragmentType);
1770 Вызывает NewSharedFragmentValues.Remove(ToRemove)
1771 Вызывает NewSharedFragmentValues.Sort()
1773 Вызывает ObserverManager.OnPreCompositionRemoved(Entity, FMassElementBitSet(ToRemove))
1776 Вызывает CurrentArchetype->MoveEntityToAnotherArchetype(Entity, *NewArchetype, &NewSharedFragmentValues)
1779 Вызывает GetEntityStorageInterface().SetArchetypeFromShared(Entity.Index, NewArchetypeHandle.DataPtr)
1781 Возвращает true
```

<a id="sym-1458823"></a>

## FMassEntityManager::AddSharedFragmentToEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1784 · function

```
bool FMassEntityManager::AddSharedFragmentToEntity(const FMassEntityHandle Entity,const FSharedStruct & InSharedFragment)
```

AST с фрагментами · строки 1784–1841

```
1786 Фрагмент с неоднозначным синтаксисом — CHECK_SYNC_API_RETURN(return false)
1786 Операция — ;
1788 Если (!ensureMsgf(InSharedFragment.IsValid(), TEXT("%hs parameter Fragment is expected to be valid"), __FUNCTION__))
1790   Возвращает false
1793 Вызывает testableCheckfReturn(SharedFragmentsContainer.Find(InSharedFragment.GetScriptStruct()) != nullptr , return false , TEXT("Provided shared struct requires to be registered first (i.e., GetGetOrCreateSharedFragment)"))
1797 Вызывает CheckIfEntityIsActive(Entity)
1799 Объявляет — FMassArchetypeData* CurrentArchetype = GetEntityStorageInterface().GetArchetypeAsShared(Entity.Index).Get();
1800 Вызывает check(CurrentArchetype)
1802 Объявляет — const UScriptStruct* StructType = InSharedFragment.GetScriptStruct();
1803 Вызывает CA_ASSUME(StructType)
1804 Если (CurrentArchetype->GetCompositionBitSet().Contains(StructType))
1806   Объявляет — const FMassArchetypeSharedFragmentValues& SharedFragmentValues = CurrentArchetype->GetSharedFragmentValues(Entity);
1807   Объявляет — FConstSharedStruct ExistingSharedStruct = SharedFragmentValues.GetSharedFragmentStruct(StructType);
1808   Если (ExistingSharedStruct == InSharedFragment || ExistingSharedStruct.CompareStructValues(InSharedFragment))
1811     Возвращает true
1813   Вызывает UE_LOGF(LogMass, Warning, "Changing shared fragment value of entities is not supported")
1814   Возвращает false
1817 Объявляет — FMassArchetypeCompositionDescriptor NewComposition(CurrentArchetype->GetCompositionDescriptor());
1818 Вызывает NewComposition.GetElementsBitSet().Add(StructType)
1819 Объявляет — const FMassArchetypeHandle NewArchetypeHandle = CreateArchetype(NewComposition, FMassArchetypeCreationParams(*CurrentArchetype));
1820 Вызывает check(NewArchetypeHandle.IsValid())
1821 Объявляет — FMassArchetypeData* NewArchetype = NewArchetypeHandle.DataPtr.Get();
1822 Вызывает check(NewArchetype)
1824 Вызывает NewArchetype->CopyDebugNamesFrom(*CurrentArchetype)
1826 Объявляет — const FMassArchetypeSharedFragmentValues& OldSharedFragmentValues = CurrentArchetype->GetSharedFragmentValues(Entity.Index);
1827 Вызывает check(!OldSharedFragmentValues.ContainsType(StructType))
1828 Объявляет — FMassArchetypeSharedFragmentValues NewSharedFragmentValues(OldSharedFragmentValues);
1829 Вызывает NewSharedFragmentValues.Add(InSharedFragment)
1830 Вызывает NewSharedFragmentValues.Sort()
1833 Вызывает CurrentArchetype->MoveEntityToAnotherArchetype(Entity, *NewArchetype, &NewSharedFragmentValues)
1836 Вызывает GetEntityStorageInterface().SetArchetypeFromShared(Entity.Index, NewArchetypeHandle.DataPtr)
1838 Вызывает ObserverManager.OnPostCompositionAdded(Entity, FMassElementBitSet(StructType))
1840 Возвращает true
```

<a id="sym-1458824"></a>

## FMassEntityManager::RemoveSharedFragmentFromEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1843 · function

```
bool FMassEntityManager::RemoveSharedFragmentFromEntity(const FMassEntityHandle Entity,TNotNull<const UScriptStruct * > SharedFragmentType)
```

AST с фрагментами · строки 1843–1889

```
1845 Фрагмент с неоднозначным синтаксисом — CHECK_SYNC_API_RETURN(return false)
1845 Операция — ;
1847 Если (!ensureMsgf(UE::Mass::IsA<FMassSharedFragment>(SharedFragmentType), TEXT("%hs parameter SharedFragmentType is expected to be a FMassSharedFragment"), __FUNCTION__))
1849   Возвращает false
1852 Вызывает CheckIfEntityIsActive(Entity)
1854 Объявляет — FMassArchetypeData* CurrentArchetype = GetEntityStorageInterface().GetArchetypeAsShared(Entity.Index).Get();
1855 Вызывает check(CurrentArchetype)
1857 Если (!CurrentArchetype->GetCompositionBitSet().Contains(SharedFragmentType))
1860   Возвращает false
1863 Объявляет — FMassArchetypeCompositionDescriptor NewComposition(CurrentArchetype->GetCompositionDescriptor());
1864 Вызывает NewComposition.GetElementsBitSet().Remove(SharedFragmentType)
1865 Объявляет — const FMassArchetypeHandle NewArchetypeHandle = CreateArchetype(NewComposition);
1866 Вызывает check(NewArchetypeHandle.IsValid())
1867 Объявляет — FMassArchetypeData* NewArchetype = NewArchetypeHandle.DataPtr.Get();
1868 Вызывает check(NewArchetype)
1870 Вызывает NewArchetype->CopyDebugNamesFrom(*CurrentArchetype)
1872 Объявляет — const FMassArchetypeSharedFragmentValues& OldSharedFragmentValues = CurrentArchetype->GetSharedFragmentValues(Entity.Index);
1873 Вызывает check(OldSharedFragmentValues.ContainsType(SharedFragmentType))
1874 Объявляет — FMassArchetypeSharedFragmentValues NewSharedFragmentValues(OldSharedFragmentValues);
1876 Объявляет — const FMassSharedFragmentBitSet ToRemove(SharedFragmentType);
1877 Вызывает NewSharedFragmentValues.Remove(ToRemove)
1878 Вызывает NewSharedFragmentValues.Sort()
1880 Вызывает ObserverManager.OnPreCompositionRemoved(Entity, FMassElementBitSet(ToRemove))
1883 Вызывает CurrentArchetype->MoveEntityToAnotherArchetype(Entity, *NewArchetype, &NewSharedFragmentValues)
1886 Вызывает GetEntityStorageInterface().SetArchetypeFromShared(Entity.Index, NewArchetypeHandle.DataPtr)
1888 Возвращает true
```

<a id="sym-1458825"></a>

## FMassEntityManager::BatchChangeCompositionForEntities

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1891 · function

```
void FMassEntityManager::BatchChangeCompositionForEntities(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,const FMassElementBitSet & ElementsToAdd,const FMassElementBitSet & ElementsToRemove)
```

AST · строки 1891–1905

```
1897 Вызывает testableCheckfReturn(ElementsToAdd.ContainsOnlyTagsAndFragments() && ElementsToAdd.GetSparseElements().IsEmpty() , return , TEXT("%hs: ElementsToAdd contains shared, chunk, or sparse element types." " Only non-sparse tags and fragments can be added via this API.") , __FUNCTION__)
1903 Объявляет — static const FMassArchetypeSharedFragmentValues EmptySharedValues;
1904 Вызывает BatchChangeCompositionForEntities(EntityCollections, ElementsToAdd, ElementsToRemove, EmptySharedValues)
```

<a id="sym-1458826"></a>

## FMassEntityManager::BatchChangeCompositionForEntities

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1907 · function

```
void FMassEntityManager::BatchChangeCompositionForEntities(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,const FMassElementBitSet & ElementsToAdd,const FMassElementBitSet & ElementsToRemove,const FMassArchetypeSharedFragmentValues & SharedFragmentValuesToAdd)
```

AST · строки 1907–1991

```
1913 Вызывает CHECK_SYNC_API()
1915 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Mass_BatchChangeCompositionForEntitiesWithSharedFragments)
1917 Вызывает testableCheckfReturn(ElementsToAdd.GetSparseElements().IsEmpty() , return , TEXT("%hs: ElementsToAdd contains sparse element types." " Sparse elements have separate storage and cannot be added via composition change.") , __FUNCTION__)
1924 Объявляет — const FMassSharedFragmentBitSet SharedToRemove = ElementsToRemove.Get<FMassSharedFragmentBitSet>();
1925 Объявляет — const FMassConstSharedFragmentBitSet ConstSharedToRemove = ElementsToRemove.Get<FMassConstSharedFragmentBitSet>();
1926 Объявляет — const bool bRemoveSharedFragments = !SharedToRemove.IsEmpty() || !ConstSharedToRemove.IsEmpty();
1928 Объявляет — const bool bElementsAddedAreObserved = ObserverManager.HasObserversForBitSet(ElementsToAdd, EMassObservedOperation::AddElement);
1929 Объявляет — const bool bElementsRemovedAreObserved = ObserverManager.HasObserversForBitSet(ElementsToRemove, EMassObservedOperation::RemoveElement);
1931 Перебор — for (const FMassArchetypeEntityCollection& Collection : EntityCollections)
1933   Если (FMassArchetypeData* CurrentArchetype = Collection.GetArchetype().DataPtr.Get())
1935     Объявляет — FMassElementBitSet ElementsAdded;
1936     Объявляет — FMassElementBitSet NewComposition = CurrentArchetype->GetCompositionBitSet() + ElementsToAdd - ElementsToRemove;
1937     Вызывает check(NewComposition.IsEmpty() == false)
1938     Если (UNLIKELY(CurrentArchetype->GetCompositionBitSet().IsEquivalent(NewComposition)))
1940       Переходит к следующей итерации — continue;
1943     Если (bElementsAddedAreObserved)
1945       Записывает в ElementsAdded значение ElementsToAdd - CurrentArchetype->GetCompositionBitSet()
1948     Если (bElementsRemovedAreObserved)
1950       Объявляет — FMassElementBitSet ElementsRemoved = ElementsToRemove.GetOverlap(CurrentArchetype->GetCompositionBitSet());
1951       Если (ElementsRemoved.IsEmpty() == false)
1953         Вызывает ObserverManager.OnCompositionChanged(Collection, MoveTemp(ElementsRemoved), EMassObservedOperation::RemoveElement)
1957     Объявляет — FMassArchetypeHandle NewArchetypeHandle = InternalCreateSimilarArchetype(Collection.GetArchetype().DataPtr, MoveTemp(NewComposition));
1958     Вызывает checkSlow(NewArchetypeHandle.IsValid())
1961     Объявляет — FMassArchetypeEntityCollection::FEntityRangeArray NewArchetypeEntityRanges;
1962     Объявляет — TArray<FMassEntityHandle> EntitiesBeingMoved;
1963     Объявляет — const bool bAddSharedFragments = !SharedFragmentValuesToAdd.IsEmpty();
1964     Вызывает CurrentArchetype->BatchMoveEntitiesToAnotherArchetype(Collection, *NewArchetypeHandle.DataPtr.Get(), EntitiesBeingMoved , bElementsAddedAreObserved && (ElementsAdded.IsEmpty() == false) ? &NewArchetypeEntityRanges : nullptr , bAddSharedFragments ? &SharedFragmentValuesToAdd : nullptr , bRemoveSharedFragments ? &SharedToRemove : nullptr , bRemoveSharedFragments ? &ConstSharedToRemove : nullptr)
1970     Перебор — for (const FMassEntityHandle& Entity : EntitiesBeingMoved)
1972       Вызывает check(GetEntityStorageInterface().IsValidIndex(Entity.Index))
1974       Вызывает GetEntityStorageInterface().SetArchetypeFromShared(Entity.Index, NewArchetypeHandle.DataPtr)
1977     Если (ElementsAdded.IsEmpty() == false)
1979       Вызывает ObserverManager.OnCompositionChanged( FMassArchetypeEntityCollection(NewArchetypeHandle, MoveTemp(NewArchetypeEntityRanges)) , MoveTemp(ElementsAdded) , EMassObservedOperation::AddElement)
1985   Иначе
1987     Объявляет — FMassElementBitSet NewComposition = (ElementsToAdd - ElementsToRemove);
1988     Вызывает BatchBuildEntities(FMassArchetypeEntityCollectionWithPayload(Collection), MoveTemp(NewComposition), SharedFragmentValuesToAdd)
```

<a id="sym-1458827"></a>

## FMassEntityManager::BatchAddFragmentInstancesForEntities

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1993 · function

```
void FMassEntityManager::BatchAddFragmentInstancesForEntities(TConstArrayView<FMassArchetypeEntityCollectionWithPayload> EntityCollections,const FMassFragmentBitSet & FragmentsAffected)
```

AST · строки 1993–1997

```
1995 Объявляет — static const FMassArchetypeSharedFragmentValues EmptySharedValues;
1996 Вызывает BatchAddFragmentInstancesForEntities(EntityCollections, FragmentsAffected, FMassTagBitSet(), EmptySharedValues)
```

<a id="sym-1458828"></a>

## FMassEntityManager::BatchAddFragmentInstancesForEntities

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 1999 · function

```
void FMassEntityManager::BatchAddFragmentInstancesForEntities(TConstArrayView<FMassArchetypeEntityCollectionWithPayload> EntityCollections,const FMassFragmentBitSet & FragmentsAffected,const FMassTagBitSet & TagsToAdd)
```

AST · строки 1999–2004

```
2002 Объявляет — static const FMassArchetypeSharedFragmentValues EmptySharedValues;
2003 Вызывает BatchAddFragmentInstancesForEntities(EntityCollections, FragmentsAffected, TagsToAdd, EmptySharedValues)
```

<a id="sym-1458829"></a>

## FMassEntityManager::BatchAddFragmentInstancesForEntities

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2006 · function

```
void FMassEntityManager::BatchAddFragmentInstancesForEntities(TConstArrayView<FMassArchetypeEntityCollectionWithPayload> EntityCollections,const FMassFragmentBitSet & FragmentsAffected,const FMassArchetypeSharedFragmentValues & SharedFragmentValuesToAdd)
```

AST · строки 2006–2010

```
2009 Вызывает BatchAddFragmentInstancesForEntities(EntityCollections, FragmentsAffected, FMassTagBitSet(), SharedFragmentValuesToAdd)
```

<a id="sym-1458830"></a>

## FMassEntityManager::BatchAddFragmentInstancesForEntities

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2012 · function

```
void FMassEntityManager::BatchAddFragmentInstancesForEntities(TConstArrayView<FMassArchetypeEntityCollectionWithPayload> EntityCollections,const FMassFragmentBitSet & FragmentsAffected,const FMassTagBitSet & TagsToAdd,const FMassArchetypeSharedFragmentValues & SharedFragmentValuesToAdd)
```

AST · строки 2012–2120

```
2015 Вызывает CHECK_SYNC_API()
2017 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Mass_BatchAddFragmentInstancesForEntities)
2019 Вызывает testableCheckfReturn(FMassElementBitSet(TagsToAdd).GetSparseElements().IsEmpty() , return , TEXT("%hs: TagsToAdd contains sparse tag types." " Sparse elements must be handled at the command level via BatchAddSparseElementToEntities before calling this function.") , __FUNCTION__)
2026 Объявляет — const FMassElementBitSet SparseElementsAffected = FragmentsAffected & FMassElementBitSet::GetAllSparseElements();
2027 Объявляет — FMassElementBitSet RegularFragmentsBits = FragmentsAffected;
2028 Если (SparseElementsAffected.IsEmpty() == false)
2030   Обновляет RegularFragmentsBits операцией -= с SparseElementsAffected
2043 Объявляет — const FMassElementBitSet AllRegularElementsToAdd = RegularFragmentsBits + TagsToAdd + SharedFragmentValuesToAdd.GetBitSet();
2044 Объявляет — const bool bElementsAddedAreObserved = ObserverManager.HasObserversForBitSet(AllRegularElementsToAdd, EMassObservedOperation::AddElement);
2046 Перебор — for (const FMassArchetypeEntityCollectionWithPayload& EntityRangesWithPayload : EntityCollections)
2048   Объявляет — FMassArchetypeHandle TargetArchetypeHandle = EntityRangesWithPayload.GetEntityCollection().GetArchetype();
2049   Объявляет — FMassArchetypeData* CurrentArchetype = TargetArchetypeHandle.DataPtr.Get();
2051   Если (CurrentArchetype)
2053     Объявляет — FMassArchetypeEntityCollection::FEntityRangeArray TargetArchetypeEntityRanges;
2054     Объявляет — FMassElementBitSet ElementsAdded;
2057     Объявляет — FMassElementBitSet NewComposition = AllRegularElementsToAdd + CurrentArchetype->GetCompositionBitSet();
2059     Если (CurrentArchetype->GetCompositionBitSet().IsEquivalent(NewComposition) == false)
2061       Если (bElementsAddedAreObserved)
2063         Записывает в ElementsAdded значение AllRegularElementsToAdd - CurrentArchetype->GetCompositionBitSet()
2066       Объявляет — FMassArchetypeHandle NewArchetypeHandle = InternalCreateSimilarArchetype(TargetArchetypeHandle.DataPtr, MoveTemp(NewComposition));
2067       Вызывает checkSlow(NewArchetypeHandle.IsValid())
2069       Объявляет — TArray<FMassEntityHandle> EntitiesBeingMoved;
2070       Объявляет — const bool bAddSharedFragments = !SharedFragmentValuesToAdd.IsEmpty();
2071       Вызывает CurrentArchetype->BatchMoveEntitiesToAnotherArchetype(EntityRangesWithPayload.GetEntityCollection(), *NewArchetypeHandle.DataPtr.Get() , EntitiesBeingMoved, &TargetArchetypeEntityRanges, bAddSharedFragments ? &SharedFragmentValuesToAdd : nullptr)
2074       Перебор — for (const FMassEntityHandle& Entity : EntitiesBeingMoved)
2076         Вызывает check(GetEntityStorageInterface().IsValidIndex(Entity.Index))
2077         Вызывает GetEntityStorageInterface().SetArchetypeFromShared(Entity.Index, NewArchetypeHandle.DataPtr)
2080       Записывает в TargetArchetypeHandle значение NewArchetypeHandle
2082     Иначе
2085       Записывает в TargetArchetypeEntityRanges значение EntityRangesWithPayload.GetEntityCollection().GetRanges()
2090       Вызывает testableCheckfReturn(SharedFragmentValuesToAdd.IsEmpty() , continue , TEXT("%hs: SharedFragmentValuesToAdd is non-empty but the entity composition is unchanged." " Updating shared fragment values for already-present types is not supported via this API.") , __FUNCTION__)
2102     Вызывает TargetArchetypeHandle.DataPtr->BatchSetFragmentValues(TargetArchetypeEntityRanges, EntityRangesWithPayload.GetPayload())
2104     Если (bElementsAddedAreObserved && (ElementsAdded.IsEmpty() == false))
2106       Вызывает ObserverManager.OnCompositionChanged( FMassArchetypeEntityCollection(TargetArchetypeHandle, MoveTemp(TargetArchetypeEntityRanges)) , MoveTemp(ElementsAdded) , EMassObservedOperation::AddElement)
2112   Иначе
2117     Вызывает BatchBuildEntities(EntityRangesWithPayload, AllRegularElementsToAdd, SharedFragmentValuesToAdd)
```

<a id="sym-1458831"></a>

## FMassEntityManager::BatchAddSharedFragmentsForEntities

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2122 · function

```
void FMassEntityManager::BatchAddSharedFragmentsForEntities(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,const FMassArchetypeSharedFragmentValues & AddedFragmentValues)
```

AST · строки 2122–2181

```
2125 Вызывает CHECK_SYNC_API()
2127 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Mass_BatchAddConstSharedFragmentForEntities)
2129 Объявляет — const FMassElementBitSet ElementsToAddBitSet = AddedFragmentValues.GetBitSet();
2130 Объявляет — const bool bElementsAddedAreObserved = ObserverManager.HasObserversForBitSet(ElementsToAddBitSet, EMassObservedOperation::AddElement);
2132 Перебор — for (const FMassArchetypeEntityCollection& Collection : EntityCollections)
2134   Объявляет — FMassArchetypeData* CurrentArchetype = Collection.GetArchetype().DataPtr.Get();
2135   Вызывает testableCheckfReturn(CurrentArchetype, continue, TEXT("Adding shared fragments to archetype-less entities is not supported"))
2137   Объявляет — FMassElementBitSet NewComposition(CurrentArchetype->GetCompositionBitSet());
2138   Обновляет NewComposition операцией += с ElementsToAddBitSet
2140   Объявляет — const FMassArchetypeHandle NewArchetypeHandle = CreateArchetype(NewComposition, FMassArchetypeCreationParams(*CurrentArchetype));
2141   Вызывает check(NewArchetypeHandle.IsValid())
2142   Объявляет — FMassArchetypeData* NewArchetype = NewArchetypeHandle.DataPtr.Get();
2143   Вызывает check(NewArchetype)
2144   Если (!testableEnsureMsgf(CurrentArchetype != NewArchetype, TEXT("Setting shared fragment values without archetype change is not supported")))
2146     Вызывает UE_LOGF(LogMass, Warning, "Trying to set shared fragment values, without adding new shared fragments, is not supported.")
2147     Переходит к следующей итерации — continue;
2151   Объявляет — FMassElementBitSet ElementsAdded;
2152   Если (bElementsAddedAreObserved)
2154     Записывает в ElementsAdded значение ElementsToAddBitSet - CurrentArchetype->GetCompositionBitSet()
2157   Объявляет — TArray<FMassEntityHandle> EntitiesBeingMoved;
2158   Объявляет — FMassArchetypeEntityCollection::FEntityRangeArray NewArchetypeEntityRanges;
2160   Вызывает CurrentArchetype->BatchMoveEntitiesToAnotherArchetype(Collection , *NewArchetype , EntitiesBeingMoved , !ElementsAdded.IsEmpty() ? &NewArchetypeEntityRanges : nullptr , &AddedFragmentValues)
2166   Перебор — for (const FMassEntityHandle& Entity : EntitiesBeingMoved)
2168     Вызывает check(GetEntityStorageInterface().IsValidIndex(Entity.Index))
2170     Вызывает GetEntityStorageInterface().SetArchetypeFromShared(Entity.Index, NewArchetypeHandle.DataPtr)
2173   Если (!NewArchetypeEntityRanges.IsEmpty())
2175     Вызывает ObserverManager.OnCompositionChanged( FMassArchetypeEntityCollection(NewArchetypeHandle, MoveTemp(NewArchetypeEntityRanges)) , MoveTemp(ElementsAdded) , EMassObservedOperation::AddElement)
```

<a id="sym-1458832"></a>

## FMassEntityManager::BatchAddSparseElementToEntities

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2183 · function

```
void FMassEntityManager::BatchAddSparseElementToEntities(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,TNotNull<const UScriptStruct * > ElementType)
```

AST · строки 2183–2195

```
2185 Вызывает CHECK_SPARSE_ELEMENT(ElementType)
2186 Вызывает CHECK_SYNC_API()
2188 Перебор — for (const FMassArchetypeEntityCollection& Collection : EntityCollections)
2190   Если (FMassArchetypeData* CurrentArchetype = Collection.GetArchetype().DataPtr.Get())
2192     Вызывает CurrentArchetype->BatchAddSparseElementToEntities(Collection, ElementType)
```

<a id="sym-1458833"></a>

## FMassEntityManager::BatchRemoveSparseElementFromEntities

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2197 · function

```
void FMassEntityManager::BatchRemoveSparseElementFromEntities(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,TNotNull<const UScriptStruct * > ElementType)
```

AST · строки 2197–2209

```
2199 Вызывает CHECK_SPARSE_ELEMENT(ElementType)
2200 Вызывает CHECK_SYNC_API()
2202 Перебор — for (const FMassArchetypeEntityCollection& Collection : EntityCollections)
2204   Если (FMassArchetypeData* CurrentArchetype = Collection.GetArchetype().DataPtr.Get())
2206     Вызывает CurrentArchetype->BatchRemoveSparseElementFromEntities(Collection, ElementType)
```

<a id="sym-1458834"></a>

## FMassEntityManager::BatchRemoveSharedFragmentFromEntities

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2211 · function

```
void FMassEntityManager::BatchRemoveSharedFragmentFromEntities(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,const FMassSharedFragmentBitSet & ToRemove)
```

AST · строки 2211–2218

```
2215 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Mass_BatchRemoveSharedFragmentFromEntities)
2216 Вызывает InternalBatchRemoveSharedFragmentsFromEntities(EntityCollections, FMassElementBitSet(ToRemove) , &ToRemove, /*ConstSharedFragmentToRemoveBitSet=*/nullptr)
```

<a id="sym-1458835"></a>

## FMassEntityManager::BatchRemoveConstSharedFragmentFromEntities

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2220 · function

```
void FMassEntityManager::BatchRemoveConstSharedFragmentFromEntities(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,const FMassConstSharedFragmentBitSet & ToRemove)
```

AST · строки 2220–2227

```
2224 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Mass_BatchRemoveConstSharedFragmentFromEntities)
2225 Вызывает InternalBatchRemoveSharedFragmentsFromEntities(EntityCollections, FMassElementBitSet(ToRemove) , /*SharedFragmentToRemoveBitSet=*/nullptr, &ToRemove)
```

<a id="sym-1458836"></a>

## FMassEntityManager::InternalBatchRemoveSharedFragmentsFromEntities

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2229 · function

```
void FMassEntityManager::InternalBatchRemoveSharedFragmentsFromEntities(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,const FMassElementBitSet & ElementsToRemoveBitSet,const FMassSharedFragmentBitSet * SharedFragmentToRemoveBitSet,const FMassConstSharedFragmentBitSet * ConstSharedFragmentToRemoveBitSet)
```

AST · строки 2229–2284

```
2235 Вызывает CHECK_SYNC_API()
2237 Объявляет — const bool bElementsRemovedAreObserved = ObserverManager.HasObserversForBitSet( ElementsToRemoveBitSet, EMassObservedOperation::RemoveElement);
2240 Перебор — for (const FMassArchetypeEntityCollection& Collection : EntityCollections)
2242   Объявляет — FMassArchetypeData* CurrentArchetype = Collection.GetArchetype().DataPtr.Get();
2243   Если (!CurrentArchetype)
2245     Переходит к следующей итерации — continue;
2248   Если (!CurrentArchetype->GetCompositionBitSet().HasAny(ElementsToRemoveBitSet))
2250     Переходит к следующей итерации — continue;
2253   Если (bElementsRemovedAreObserved)
2255     Объявляет — FMassElementBitSet ElementsRemoved = ElementsToRemoveBitSet.GetOverlap(CurrentArchetype->GetCompositionBitSet());
2256     Если (ElementsRemoved.IsEmpty() == false)
2258       Вызывает ObserverManager.OnCompositionChanged(Collection, MoveTemp(ElementsRemoved), EMassObservedOperation::RemoveElement)
2262   Объявляет — FMassArchetypeCompositionDescriptor NewComposition(CurrentArchetype->GetCompositionDescriptor());
2263   Вызывает NewComposition.GetElementsBitSet().Remove(ElementsToRemoveBitSet)
2264   Объявляет — const FMassArchetypeHandle NewArchetypeHandle = CreateArchetype(NewComposition);
2265   Вызывает check(NewArchetypeHandle.IsValid())
2266   Объявляет — FMassArchetypeData* NewArchetype = NewArchetypeHandle.DataPtr.Get();
2267   Вызывает check(NewArchetype)
2269   Вызывает NewArchetype->CopyDebugNamesFrom(*CurrentArchetype)
2271   Объявляет — TArray<FMassEntityHandle> EntitiesBeingMoved;
2272   Вызывает CurrentArchetype->BatchMoveEntitiesToAnotherArchetype(Collection, *NewArchetype, EntitiesBeingMoved, /*OutNewRanges=*/nullptr, /*SharedFragmentValuesToAdd=*/nullptr, SharedFragmentToRemoveBitSet, ConstSharedFragmentToRemoveBitSet)
2278   Перебор — for (const FMassEntityHandle& Entity : EntitiesBeingMoved)
2280     Вызывает check(GetEntityStorageInterface().IsValidIndex(Entity.Index))
2281     Вызывает GetEntityStorageInterface().SetArchetypeFromShared(Entity.Index, NewArchetypeHandle.DataPtr)
```

<a id="sym-1458837"></a>

## FMassEntityManager::MoveEntityToAnotherArchetype

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2286 · function

```
void FMassEntityManager::MoveEntityToAnotherArchetype(FMassEntityHandle Entity,FMassArchetypeHandle NewArchetypeHandle,const FMassArchetypeSharedFragmentValues * SharedFragmentValuesOverride)
```

AST · строки 2286–2307

```
2289 Вызывает CHECK_SYNC_API()
2291 Вызывает CheckIfEntityIsActive(Entity)
2293 Объявляет — FMassArchetypeData& NewArchetype = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(NewArchetypeHandle);
2296 Объявляет — FMassArchetypeData* CurrentArchetype = GetEntityStorageInterface().GetArchetype(Entity.Index);
2297 Вызывает check(CurrentArchetype)
2299 Объявляет — FMassArchetypeCompositionDescriptor CompositionRemoved = CurrentArchetype->GetCompositionDescriptor().CalculateDifference(NewArchetype.GetCompositionDescriptor());
2300 Вызывает ObserverManager.OnCompositionChanged(Entity, MoveTemp(CompositionRemoved), EMassObservedOperation::RemoveElement)
2302 Вызывает CurrentArchetype->MoveEntityToAnotherArchetype(Entity, NewArchetype, SharedFragmentValuesOverride)
2303 Вызывает GetEntityStorageInterface().SetArchetypeFromShared(Entity.Index, NewArchetypeHandle.DataPtr)
2305 Объявляет — FMassArchetypeCompositionDescriptor CompositionAdded = NewArchetype.GetCompositionDescriptor().CalculateDifference(CurrentArchetype->GetCompositionDescriptor());
2306 Вызывает ObserverManager.OnCompositionChanged(Entity, MoveTemp(CompositionAdded), EMassObservedOperation::AddElement)
```

<a id="sym-1458838"></a>

## FMassEntityManager::SetEntityFragmentValues

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2310 · function

```
void FMassEntityManager::SetEntityFragmentValues(FMassEntityHandle Entity,TConstArrayView<TStruct> FragmentInstanceList)
```

AST · строки 2310–2317

```
2312 Вызывает CheckIfEntityIsActive(Entity)
2314 Объявляет — FMassArchetypeData* CurrentArchetype = GetEntityStorageInterface().GetArchetype(Entity.Index);
2315 Вызывает check(CurrentArchetype)
2316 Вызывает CurrentArchetype->SetFragmentsData(Entity, FragmentInstanceList)
```

<a id="sym-1458839"></a>

## FMassEntityManager::BatchSetEntityFragmentValues

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2320 · function

```
void FMassEntityManager::BatchSetEntityFragmentValues(const FMassArchetypeEntityCollection & SparseEntities,TConstArrayView<TStruct> FragmentInstanceList)
```

AST · строки 2320–2326

```
2322 Если (FragmentInstanceList.Num())
2324   Вызывает BatchSetEntityFragmentValues(MakeArrayView(&SparseEntities, 1), FragmentInstanceList)
```

<a id="sym-1458840"></a>

## FMassEntityManager::BatchSetEntityFragmentValues

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2329 · function

```
void FMassEntityManager::BatchSetEntityFragmentValues(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,TConstArrayView<TStruct> FragmentInstanceList)
```

AST · строки 2329–2350

```
2331 Вызывает CHECK_SYNC_API()
2333 Если (FragmentInstanceList.IsEmpty())
2335   Завершает вызов без значения
2338 Перебор — for (const FMassArchetypeEntityCollection& SparseEntities : EntityCollections)
2340   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Mass_BatchSetEntityFragmentValues)
2342   Объявляет — FMassArchetypeData* Archetype = SparseEntities.GetArchetype().DataPtr.Get();
2343   Вызывает check(Archetype)
2345   Перебор — for (const TStruct& FragmentTemplate : FragmentInstanceList)
2347     Вызывает Archetype->SetFragmentData(SparseEntities.GetRanges(), FragmentTemplate)
```

<a id="sym-1458841"></a>

## FMassEntityManager::InternalGetFragmentDataChecked

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2352 · function

```
void * FMassEntityManager::InternalGetFragmentDataChecked(FMassEntityHandle Entity,const UScriptStruct * FragmentType) const
```

AST · строки 2352–2360

```
2356 Вызывает CheckIfEntityIsActive(Entity)
2357 Объявляет — FMassArchetypeData* CurrentArchetype = GetEntityStorageInterface().GetArchetype(Entity.Index);
2358 Вызывает check(CurrentArchetype)
2359 Возвращает CurrentArchetype->GetMutableFragmentDataForEntityChecked(FragmentType, Entity)
```

<a id="sym-1458842"></a>

## FMassEntityManager::InternalGetFragmentDataPtr

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2362 · function

```
void * FMassEntityManager::InternalGetFragmentDataPtr(FMassEntityHandle Entity,const UScriptStruct * FragmentType) const
```

AST · строки 2362–2369

```
2366 Объявляет — FMassArchetypeData* CurrentArchetype = GetEntityStorageInterface().GetArchetype(Entity.Index);
2367 Вызывает check(CurrentArchetype)
2368 Возвращает CurrentArchetype->GetMutableFragmentDataForEntity(FragmentType, Entity)
```

<a id="sym-1458843"></a>

## FMassEntityManager::InternalGetConstSharedFragmentPtr

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2371 · function

```
const FConstSharedStruct * FMassEntityManager::InternalGetConstSharedFragmentPtr(FMassEntityHandle Entity,const UScriptStruct * ConstSharedFragmentType) const
```

AST · строки 2371–2379

```
2375 Объявляет — const FMassArchetypeData* CurrentArchetype = GetEntityStorageInterface().GetArchetype(Entity.Index);
2376 Вызывает check(CurrentArchetype)
2377 Объявляет — const FConstSharedStruct* SharedFragment = CurrentArchetype->GetSharedFragmentValues(Entity).GetConstSharedFragments().FindByPredicate(FStructTypeEqualOperator(ConstSharedFragmentType));
2378 Возвращает SharedFragment
```

<a id="sym-1458844"></a>

## FMassEntityManager::InternalGetSharedFragmentPtr

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2381 · function

```
const FSharedStruct * FMassEntityManager::InternalGetSharedFragmentPtr(FMassEntityHandle Entity,const UScriptStruct * SharedFragmentType) const
```

AST · строки 2381–2389

```
2385 Объявляет — const FMassArchetypeData* CurrentArchetype = GetEntityStorageInterface().GetArchetype(Entity.Index);
2386 Вызывает check(CurrentArchetype)
2387 Объявляет — const FSharedStruct* SharedFragment = CurrentArchetype->GetSharedFragmentValues(Entity).GetSharedFragments().FindByPredicate(FStructTypeEqualOperator(SharedFragmentType));
2388 Возвращает SharedFragment
```

<a id="sym-1458845"></a>

## FMassEntityManager::IsEntityActive

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2391 · function

```
bool FMassEntityManager::IsEntityActive(FMassEntityHandle Entity) const
```

AST · строки 2391–2399

```
2393 Если (Entity.Index != UE::Mass::Private::InvalidEntityIndex)
2395   Объявляет — const UE::Mass::FStorageType& EntityStorageInterface = GetEntityStorageInterface();
2396   Возвращает EntityStorageInterface.IsEntityActive(Entity)
2398 Возвращает false
```

<a id="sym-1458846"></a>

## FMassEntityManager::IsEntityValid

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2401 · function

```
bool FMassEntityManager::IsEntityValid(FMassEntityHandle Entity) const
```

AST · строки 2401–2406

```
2403 Возвращает (Entity.Index != UE::Mass::Private::InvalidEntityIndex) && GetEntityStorageInterface().IsValidIndex(Entity.Index) && (GetEntityStorageInterface().GetSerialNumber(Entity.Index) == Entity.SerialNumber)
```

<a id="sym-1458847"></a>

## FMassEntityManager::IsEntityBuilt

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2408 · function

```
bool FMassEntityManager::IsEntityBuilt(FMassEntityHandle Entity) const
```

AST · строки 2408–2413

```
2410 Вызывает CheckIfEntityIsValid(Entity)
2411 Объявляет — const UE::Mass::IEntityStorageInterface::EEntityState CurrentState = GetEntityStorageInterface().GetEntityState(Entity.Index);
2412 Возвращает CurrentState == UE::Mass::IEntityStorageInterface::EEntityState::Created
```

<a id="sym-1458848"></a>

## FMassEntityManager::IsEntityReserved

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2415 · function

```
bool FMassEntityManager::IsEntityReserved(FMassEntityHandle EntityHandle) const
```

AST · строки 2415–2419

```
2417 Вызывает CheckIfEntityIsValid(EntityHandle)
2418 Возвращает GetEntityStorageInterface().GetEntityState(EntityHandle.Index) == UE::Mass::IEntityStorageInterface::EEntityState::Reserved
```

<a id="sym-1458849"></a>

## FMassEntityManager::CreateEntityIndexHandle

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2421 · function

```
FMassEntityHandle FMassEntityManager::CreateEntityIndexHandle(const int32 EntityIndex) const
```

AST · строки 2421–2427

```
2423 Возвращает (GetEntityStorageInterface().IsValidIndex(EntityIndex) && GetEntityStorageInterface().GetEntityState(EntityIndex) == UE::Mass::IEntityStorageInterface::EEntityState::Created) ? FMassEntityHandle(EntityIndex, GetEntityStorageInterface().GetSerialNumber(EntityIndex)) : FMassEntityHandle()
```

<a id="sym-1458850"></a>

## FMassEntityManager::GetMatchingArchetypes

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2429 · function

```
void FMassEntityManager::GetMatchingArchetypes(const FMassFragmentRequirements & Requirements,TArray<FMassArchetypeHandle> & OutValidArchetypes,const uint32 FromArchetypeDataVersion) const
```

AST с фрагментами · строки 2429–2453

```
2431 Цикл — for (int32 ArchetypeIndex = FromArchetypeDataVersion; ArchetypeIndex < AllArchetypes.Num(); ++ArchetypeIndex)
2433   Вызывает checkf(AllArchetypes[ArchetypeIndex].IsValid(), TEXT("We never expect to get any invalid shared ptrs in AllArchetypes"))
2435   Объявляет — FMassArchetypeData& Archetype = *(AllArchetypes[ArchetypeIndex].Get());
2438   Вызывает ensureMsgf(Archetype.GetCreatedArchetypeDataVersion() > FromArchetypeDataVersion , TEXT("There's a stron assumption that archetype's data version corresponds to its index in AllArchetypes"))
2441   Если (Requirements.DoesArchetypeMatchRequirements(Archetype.GetCompositionDescriptor()))
2443     Вызывает OutValidArchetypes.Add(AllArchetypes[ArchetypeIndex])
2445   Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
2446     Операция — else { UE_VLOG_UELOG(GetOwner(), LogMass, VeryVerbose, TEXT("%s") , *FMassDebugger::GetArchetypeRequirementCompatibilityDescription(Requirements, Archetype.GetCompositionDescriptor())); }
```

<a id="sym-1458851"></a>

## FMassEntityManager::GetMutableSparseElementDataForEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2455 · function

```
FStructView FMassEntityManager::GetMutableSparseElementDataForEntity(TNotNull<const UScriptStruct * > ElementType,const FMassEntityHandle EntityHandle)
```

AST · строки 2455–2459

```
2457 Вызывает check(UE::Mass::IsA<FMassTag>(ElementType) == false)
2458 Возвращает SparseElementsStorage.GetMutableElementDataForEntity(EntityHandle, ElementType)
```

<a id="sym-1458852"></a>

## FMassEntityManager::GetSparseElementDataForEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2461 · function

```
FConstStructView FMassEntityManager::GetSparseElementDataForEntity(TNotNull<const UScriptStruct * > ElementType,const FMassEntityHandle EntityHandle) const
```

AST · строки 2461–2465

```
2463 Вызывает check(UE::Mass::IsA<FMassTag>(ElementType) == false)
2464 Возвращает SparseElementsStorage.GetElementDataForEntity(EntityHandle, ElementType)
```

<a id="sym-1458853"></a>

## FMassEntityManager::GetSparseElementsBitSetForEntity

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2467 · function

```
FMassElementBitSet FMassEntityManager::GetSparseElementsBitSetForEntity(const FMassEntityHandle EntityHandle) const
```

AST · строки 2467–2473

```
2469 Объявляет — FMassArchetypeHandle ArchetypeHandle = GetArchetypeForEntity(EntityHandle);
2470 Возвращает ArchetypeHandle.IsValid() ? ArchetypeHandle.DataPtr->GetSparseElementsBitSetForEntity(EntityHandle) : FMassElementBitSet()
```

<a id="sym-1458854"></a>

## FMassEntityManager::CreateExecutionContext

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2475 · function

```
FMassExecutionContext FMassEntityManager::CreateExecutionContext(const float DeltaSeconds)
```

AST · строки 2475–2480

```
2477 Объявляет — FMassExecutionContext ExecutionContext(*this, DeltaSeconds);
2478 Вызывает ExecutionContext.SetDeferredCommandBuffer(DeferredCommandBuffers[OpenedCommandBufferIndex])
2479 Возвращает MoveTemp(ExecutionContext)
```

<a id="sym-1458855"></a>

## FMassEntityManager::FlushCommands

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2482 · function

```
void FMassEntityManager::FlushCommands(const TSharedPtr<FMassCommandBuffer> & InCommandBuffer)
```

AST · строки 2482–2510

```
2484 Если (!ensureMsgf(IsInGameThread(), TEXT("Calling %hs is supported only on the Game Tread"), __FUNCTION__))
2486   Завершает вызов без значения
2489 Если (!ensureMsgf(IsProcessing() == false, TEXT("Calling %hs is not supported while Mass Processing is active. Call FMassEntityManager::AppendCommands instead."), __FUNCTION__))
2491   Завершает вызов без значения
2494 Если (UNLIKELY(InitializationState != EInitializationState::Initialized))
2496   Вызывает UE_CVLOG_UELOG(InitializationState == EInitializationState::Uninitialized, GetOwner(), LogMass, Warning , TEXT("FlushCommands called before Initialize call, which means this FMassEntityManager instance is not ready to process commands and will cancel them."))
2498   Вызывает UE_CVLOG_UELOG(InitializationState == EInitializationState::Deinitialized, GetOwner(), LogMass, Log , TEXT("FlushCommands called after Deinitialize call, which means this FMassEntityManager instance is going away, can't process commands and will cancel them."))
2500   Вызывает InCommandBuffer->CancelCommands()
2501   Завершает вызов без значения
2504 Если (InCommandBuffer && InCommandBuffer->HasPendingCommands() && (Algo::Find(DeferredCommandBuffers, InCommandBuffer) == nullptr))
2507   Вызывает AppendCommands(InCommandBuffer)
2509 Вызывает FlushCommands()
```

<a id="sym-1458856"></a>

## FMassEntityManager::FlushCommands

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2512 · function

```
void FMassEntityManager::FlushCommands()
```

AST с фрагментами · строки 2512–2550

```
2514 Объявляет — constexpr int32 MaxIterations = 5;
2516 Если (!ensureMsgf(IsInGameThread(), TEXT("Calling %hs is supported only on the Game Tread"), __FUNCTION__))
2518   Завершает вызов без значения
2520 Если (!ensureMsgf(IsProcessing() == false, TEXT("Calling %hs is not supported while Mass Processing is active. Call FMassEntityManager::AppendCommands instead."), __FUNCTION__))
2522   Завершает вызов без значения
2525 Если (bCommandBufferFlushingInProgress == false && IsProcessing() == false)
2527   Операция — ON_SCOPE_EXIT { bCommandBufferFlushingInProgress = false; }
2531   Записывает в bCommandBufferFlushingInProgress значение true
2533   Объявляет — int32 IterationCount = 0;
2534   Тело цикла — do
2536     Объявляет — const int32 CommandBufferIndexToFlush = OpenedCommandBufferIndex;
2539     Записывает в OpenedCommandBufferIndex значение (OpenedCommandBufferIndex + 1) % DeferredCommandBuffers.Num()
2540     Вызывает ensureMsgf(DeferredCommandBuffers[OpenedCommandBufferIndex]->HasPendingCommands() == false , TEXT("The freshly opened command buffer is expected to be empty upon switching"))
2543     Вызывает DeferredCommandBuffers[CommandBufferIndexToFlush]->Flush(*this)
2534   Условие продолжения — (DeferredCommandBuffers[OpenedCommandBufferIndex]->HasPendingCommands() && ++IterationCount < MaxIterations)
2548   Вызывает UE_CVLOG_UELOG(IterationCount >= MaxIterations, GetOwner(), LogMass, Error, TEXT("Reached loop count limit while flushing commands. Limiting the number of commands pushed during commands flushing could help."))
```

<a id="sym-1458857"></a>

## FMassEntityManager::AppendCommands

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2552 · function

```
void FMassEntityManager::AppendCommands(const TSharedPtr<FMassCommandBuffer> & InOutCommandBuffer)
```

AST · строки 2552–2561

```
2554 Если (!ensureMsgf(Algo::Find(DeferredCommandBuffers, InOutCommandBuffer) == nullptr , TEXT("We don't expect AppendCommands to be called with EntityManager's command buffer as the input parameter")))
2557   Завершает вызов без значения
2559 Вызывает LLM_SCOPE_BYNAME(TEXT("Mass/EntityManager"))
2560 Вызывает Defer().MoveAppend(*InOutCommandBuffer.Get())
```

<a id="sym-1458858"></a>

## FMassEntityManager::GetOrMakeCreationContext

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2563 · function

```
TSharedRef<FMassEntityManager::FEntityCreationContext> FMassEntityManager::GetOrMakeCreationContext()
```

Возвращает результат ObserverManager.GetOrMakeCreationContext без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2563–2566

```
2565 Возвращает ObserverManager.GetOrMakeCreationContext()
```

<a id="sym-1458859"></a>

## FMassEntityManager::MakeEntityBuilder

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2568 · function

```
UE::Mass::FEntityBuilder FMassEntityManager::MakeEntityBuilder()
```

AST · строки 2568–2571

```
2570 Возвращает UE::Mass::FEntityBuilder(AsShared())
```

<a id="sym-1458860"></a>

## FMassEntityManager::OnNewTypeRegistered

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2573 · function

```
void FMassEntityManager::OnNewTypeRegistered(UE::Mass::FTypeHandle RegisteredTypeHandle)
```

AST · строки 2573–2583

```
2575 Объявляет — const UE::Mass::FTypeInfo* NewTypeInfo = TypeManager->GetTypeInfo(RegisteredTypeHandle);
2576 Если (testableEnsureMsgf(NewTypeInfo, TEXT("%hs input handle doesn't represent a registered type"), __FUNCTION__))
2578   Если (const UE::Mass::FRelationTypeTraits* RelationTypeTraits = NewTypeInfo->GetAsRelationTraits())
2580     Вызывает OnRelationTypeRegistered(RegisteredTypeHandle, *RelationTypeTraits)
```

<a id="sym-1458861"></a>

## FMassEntityManager::OnRelationTypeRegistered

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2585 · function

```
void FMassEntityManager::OnRelationTypeRegistered(UE::Mass::FTypeHandle RegisteredTypeHandle,const UE::Mass::FRelationTypeTraits & RelationTypeTraits)
```

AST · строки 2585–2592

```
2587 Если (RelationTypeTraits.RegisterObserversDelegate.IsSet() == false || RelationTypeTraits.RegisterObserversDelegate(*this) == true)
2590   Вызывает RelationManager.OnRelationTypeRegistered(RegisteredTypeHandle, RelationTypeTraits)
```

<a id="sym-1458862"></a>

## FMassEntityManager::BatchCreateRelations

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2594 · function

```
bool FMassEntityManager::BatchCreateRelations(const UE::Mass::FTypeHandle RelationTypeHandle,TArrayView<FMassEntityHandle> Subjects,TArrayView<FMassEntityHandle> Objects)
```

AST · строки 2594–2597

```
2596 Возвращает RelationManager.CreateRelationInstances(RelationTypeHandle, Subjects, Objects).Num() > 0
```

<a id="sym-1458863"></a>

## FMassEntityManager::DebugDoCollectionsOverlapCreationContext

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2602 · function

```
bool FMassEntityManager::DebugDoCollectionsOverlapCreationContext(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections) const
```

AST · строки 2602–2612

```
2604 Если (TSharedPtr<FMassObserverManager::FCreationContext> AsSharedPtr = ObserverManager.GetCreationContext())
2606   Объявляет — TArray<FMassArchetypeEntityCollection> CreationCollections = AsSharedPtr->GetEntityCollections(*this);
2607   Возвращает CreationCollections.GetData() <= EntityCollections.GetData() && EntityCollections.GetData() <= CreationCollections.GetData() + CreationCollections.Num()
2611 Возвращает false
```

<a id="sym-1458864"></a>

## FMassEntityManager::SetDebugName

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2614 · function

```
void FMassEntityManager::SetDebugName(const FString & NewDebugGame)
```

AST · строки 2614–2619

```
2616 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
2617   Записывает в DebugName значение NewDebugGame
```

<a id="sym-1458865"></a>

## FMassEntityManager::DebugPrintArchetypes

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2622 · function

```
void FMassEntityManager::DebugPrintArchetypes(FOutputDevice & Ar,const bool bIncludeEmpty) const
```

AST · строки 2622–2647

```
2624 Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("Listing archetypes contained in EntityManager owned by %s"), *GetPathNameSafe(GetOwner()))
2626 Объявляет — int32 NumBuckets = 0;
2627 Объявляет — int32 NumArchetypes = 0;
2628 Объявляет — int32 LongestArchetypeBucket = 0;
2629 Перебор — for (const auto& KVP : FragmentHashToArchetypeMap)
2631   Перебор — for (const TSharedPtr<FMassArchetypeData>& ArchetypePtr : KVP.Value)
2633     Если (ArchetypePtr.IsValid() && (bIncludeEmpty == true || ArchetypePtr->GetChunkCount() > 0))
2635       Вызывает ArchetypePtr->DebugPrintArchetype(Ar)
2639   Объявляет — const int32 NumArchetypesInBucket = KVP.Value.Num();
2640   Записывает в LongestArchetypeBucket значение FMath::Max(LongestArchetypeBucket, NumArchetypesInBucket)
2641   Обновляет NumArchetypes операцией += с NumArchetypesInBucket
2642   Операция — ++NumBuckets
2645 Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("FragmentHashToArchetypeMap: %d archetypes across %d buckets, longest bucket is %d"), NumArchetypes, NumBuckets, LongestArchetypeBucket)
```

<a id="sym-1458866"></a>

## FMassEntityManager::DebugGetArchetypesStringDetails

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2649 · function

```
void FMassEntityManager::DebugGetArchetypesStringDetails(FOutputDevice & Ar,const bool bIncludeEmpty) const
```

AST · строки 2649–2664

```
2651 Вызывает Ar.SetAutoEmitLineTerminator(true)
2652 Перебор — for (auto Pair : FragmentHashToArchetypeMap)
2654   Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("\n-----------------------------------\nHash: %u"), Pair.Key)
2655   Перебор — for (TSharedPtr<FMassArchetypeData> Archetype : Pair.Value)
2657     Если (Archetype.IsValid() && (bIncludeEmpty == true || Archetype->GetChunkCount() > 0))
2659       Вызывает Archetype->DebugPrintArchetype(Ar)
2660       Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("+++++++++++++++++++++++++\n"))
```

<a id="sym-1458867"></a>

## FMassEntityManager::DebugGetArchetypeFragmentTypes

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2666 · function

```
void FMassEntityManager::DebugGetArchetypeFragmentTypes(const FMassArchetypeHandle & Archetype,TArray<const UScriptStruct * > & InOutFragmentList) const
```

AST · строки 2666–2673

```
2668 Если (Archetype.IsValid())
2670   Объявляет — const FMassArchetypeData& ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(Archetype);
2671   Вызывает ArchetypeData.GetCompositionDescriptor().Get<FMassFragmentBitSet>().ExportTypes(InOutFragmentList)
```

<a id="sym-1458868"></a>

## FMassEntityManager::DebugGetArchetypeEntitiesCount

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2675 · function

```
int32 FMassEntityManager::DebugGetArchetypeEntitiesCount(const FMassArchetypeHandle & Archetype) const
```

AST · строки 2675–2678

```
2677 Возвращает Archetype.IsValid() ? FMassArchetypeHelper::ArchetypeDataFromHandleChecked(Archetype).GetNumEntities() : 0
```

<a id="sym-1458869"></a>

## FMassEntityManager::DebugGetArchetypeEntitiesCountPerChunk

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2680 · function

```
int32 FMassEntityManager::DebugGetArchetypeEntitiesCountPerChunk(const FMassArchetypeHandle & Archetype) const
```

AST · строки 2680–2683

```
2682 Возвращает Archetype.IsValid() ? FMassArchetypeHelper::ArchetypeDataFromHandleChecked(Archetype).GetNumEntitiesPerChunk() : 0
```

<a id="sym-1458870"></a>

## FMassEntityManager::DebugGetEntityCount

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2685 · function

```
int32 FMassEntityManager::DebugGetEntityCount() const
```

AST · строки 2685–2688

```
2687 Возвращает GetEntityStorageInterface().Num() - NumReservedEntities - GetEntityStorageInterface().ComputeFreeSize()
```

<a id="sym-1458871"></a>

## FMassEntityManager::DebugGetArchetypesCount

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2690 · function

```
int32 FMassEntityManager::DebugGetArchetypesCount() const
```

Возвращает результат AllArchetypes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2690–2693

```
2692 Возвращает AllArchetypes.Num()
```

<a id="sym-1458872"></a>

## FMassEntityManager::DebugRemoveAllEntities

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2695 · function

```
void FMassEntityManager::DebugRemoveAllEntities()
```

AST · строки 2695–2713

```
2697 Цикл — for (int EntityIndex = NumReservedEntities, EndIndex = GetEntityStorageInterface().Num(); EntityIndex < EndIndex; ++EntityIndex)
2699   Если (GetEntityStorageInterface().IsValid(EntityIndex) == false)
2702     Переходит к следующей итерации — continue;
2704   Объявляет — FMassArchetypeData* Archetype = GetEntityStorageInterface().GetArchetype(EntityIndex);
2705   Вызывает check(Archetype)
2706   Объявляет — FMassEntityHandle Entity;
2707   Записывает в Entity.Index значение EntityIndex
2708   Записывает в Entity.SerialNumber значение GetEntityStorageInterface().GetSerialNumber(EntityIndex)
2709   Вызывает Archetype->RemoveEntity(Entity)
2711   Вызывает GetEntityStorageInterface().ForceReleaseOne(Entity)
```

<a id="sym-1458873"></a>

## FMassEntityManager::DebugForceArchetypeDataVersionBump

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2715 · function

```
void FMassEntityManager::DebugForceArchetypeDataVersionBump()
```

AST · строки 2715–2718

```
2717 Операция — ++ArchetypeDataVersion
```

<a id="sym-1458874"></a>

## FMassEntityManager::DebugGetArchetypeStrings

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2720 · function

```
void FMassEntityManager::DebugGetArchetypeStrings(const FMassArchetypeHandle & Archetype,TArray<FName> & OutFragmentNames,TArray<FName> & OutTagNames)
```

AST · строки 2720–2737

```
2722 Если (Archetype.IsValid() == false)
2724   Завершает вызов без значения
2727 Объявляет — const FMassArchetypeData& ArchetypeRef = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(Archetype);
2729 Вызывает OutFragmentNames.Reserve(ArchetypeRef.GetFragmentConfigs().Num())
2730 Перебор — for (const FMassArchetypeFragmentConfig& FragmentConfig : ArchetypeRef.GetFragmentConfigs())
2732   Вызывает checkSlow(FragmentConfig.FragmentType)
2733   Вызывает OutFragmentNames.Add(FragmentConfig.FragmentType->GetFName())
2736 Вызывает ArchetypeRef.GetCompositionBitSet().Get<FMassTagBitSet>().DebugGetIndividualNames(OutTagNames)
```

<a id="sym-1458875"></a>

## FMassEntityManager::DebugGetEntityIndexHandle

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2739 · function

```
FMassEntityHandle FMassEntityManager::DebugGetEntityIndexHandle(const int32 EntityIndex) const
```

Возвращает результат CreateEntityIndexHandle с аргументами EntityIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2739–2742

```
2741 Возвращает CreateEntityIndexHandle(EntityIndex)
```

<a id="sym-1458876"></a>

## FMassEntityManager::DebugGetName

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2744 · function

```
const FString & FMassEntityManager::DebugGetName() const
```

Границы Ctags · строки 2744–2747

```
2746 Возвращает DebugName
```

<a id="sym-1458877"></a>

## FMassEntityManager::DebugEnableDebugFeature

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2749 · function

```
void FMassEntityManager::DebugEnableDebugFeature(EDebugFeatures Features)
```

Передаёт управление EnumAddFlags с аргументами EnabledDebugFeatures, Features. Сам вызов записан как отдельная инструкция.

AST · строки 2749–2752

```
2751 Вызывает EnumAddFlags(EnabledDebugFeatures, Features)
```

<a id="sym-1458878"></a>

## FMassEntityManager::DebugDisableDebugFeature

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2754 · function

```
void FMassEntityManager::DebugDisableDebugFeature(EDebugFeatures Features)
```

Передаёт управление EnumRemoveFlags с аргументами EnabledDebugFeatures, Features. Сам вызов записан как отдельная инструкция.

AST · строки 2754–2757

```
2756 Вызывает EnumRemoveFlags(EnabledDebugFeatures, Features)
```

<a id="sym-1458879"></a>

## FMassEntityManager::DebugHasAllDebugFeatures

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2759 · function

```
bool FMassEntityManager::DebugHasAllDebugFeatures(EDebugFeatures Features) const
```

Возвращает результат EnumHasAllFlags с аргументами EnabledDebugFeatures, Features. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2759–2762

```
2761 Возвращает EnumHasAllFlags(EnabledDebugFeatures, Features)
```

<a id="sym-1458880"></a>

## FMassEntityManager::GetRequirementAccessDetector

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2764 · function

```
FMassRequirementAccessDetector & FMassEntityManager::GetRequirementAccessDetector()
```

Границы Ctags · строки 2764–2767

```
2766 Возвращает RequirementAccessDetector
```

<a id="sym-1458881"></a>

## FMassEntityManager::DebugGetEntityStorageInterface

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2769 · function

```
UE::Mass::FStorageType & FMassEntityManager::DebugGetEntityStorageInterface()
```

Возвращает результат GetEntityStorageInterface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2769–2772

```
2771 Возвращает GetEntityStorageInterface()
```

<a id="sym-1458882"></a>

## FMassEntityManager::DebugGetEntityStorageInterface

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2774 · function

```
const UE::Mass::FStorageType & FMassEntityManager::DebugGetEntityStorageInterface() const
```

Возвращает результат GetEntityStorageInterface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2774–2777

```
2776 Возвращает GetEntityStorageInterface()
```

<a id="sym-1458883"></a>

## FMassEntityManager::DebugHasCommandsToFlush

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2779 · function

```
bool FMassEntityManager::DebugHasCommandsToFlush() const
```

AST · строки 2779–2783

```
2781 Вызывает checkfSlow(NumCommandBuffers == 2, TEXT("This check relies on there being two command buffers."))
2782 Возвращает DeferredCommandBuffers[0]->HasPendingCommands() || DeferredCommandBuffers[1]->HasPendingCommands()
```

<a id="sym-1458884"></a>

## FMassEntityManager::DebugGetSparseElementsStorage

Source/Runtime/MassEntity/Private/MassEntityManager.cpp, строка 2785 · function

```
UE::Mass::FSparseElementsStorage & FMassEntityManager::DebugGetSparseElementsStorage()
```

Границы Ctags · строки 2785–2788

```
2787 Возвращает SparseElementsStorage
```

<a id="sym-1458885"></a>

## UE::Mass::IEntityStorageInterface::Acquire

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 15 · function

```
int32 UE::Mass::IEntityStorageInterface::Acquire(const int32 Count,TArray<FMassEntityHandle> & OutEntityHandles)
```

AST · строки 15–30

```
17 Если (Count)
19   Объявляет — const int32 StartingIndex = OutEntityHandles.Num();
20   Вызывает OutEntityHandles.AddZeroed(Count)
21   Объявляет — const int32 NumberAdded = Acquire(MakeArrayView(&OutEntityHandles[StartingIndex], Count));
22   Если (UNLIKELY(NumberAdded < Count))
25     Вызывает OutEntityHandles.RemoveAt(StartingIndex + NumberAdded, Count - NumberAdded, EAllowShrinking::No)
27   Возвращает NumberAdded
29 Возвращает 0
```

<a id="sym-1458886"></a>

## UE::Mass::FSingleThreadedEntityStorage::Initialize

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 36 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UE::Mass::FSingleThreadedEntityStorage::Initialize(const FMassEntityManager_InitParams_SingleThreaded &)
```

AST · строки 36–41

```
39 Объявляет — const FMassEntityHandle SentinelEntity = AcquireOne();
40 Вызывает check(SentinelEntity.Index == UE::Mass::Private::InvalidEntityIndex)
```

<a id="sym-1458887"></a>

## UE::Mass::FSingleThreadedEntityStorage::GetArchetype

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 43 · function

```
FMassArchetypeData * UE::Mass::FSingleThreadedEntityStorage::GetArchetype(int32 Index)
```

AST · строки 43–46

```
45 Возвращает Entities[Index].CurrentArchetype.Get()
```

<a id="sym-1458888"></a>

## UE::Mass::FSingleThreadedEntityStorage::GetArchetype

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 48 · function

```
const FMassArchetypeData * UE::Mass::FSingleThreadedEntityStorage::GetArchetype(int32 Index) const
```

AST · строки 48–51

```
50 Возвращает Entities[Index].CurrentArchetype.Get()
```

<a id="sym-1458889"></a>

## UE::Mass::FSingleThreadedEntityStorage::GetArchetypeAsShared

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 53 · function

```
TSharedPtr<FMassArchetypeData> & UE::Mass::FSingleThreadedEntityStorage::GetArchetypeAsShared(int32 Index)
```

Границы Ctags · строки 53–56

```
55 Возвращает Entities[Index].CurrentArchetype
```

<a id="sym-1458890"></a>

## UE::Mass::FSingleThreadedEntityStorage::GetArchetypeAsShared

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 58 · function

```
const TSharedPtr<FMassArchetypeData> & UE::Mass::FSingleThreadedEntityStorage::GetArchetypeAsShared(int32 Index) const
```

Границы Ctags · строки 58–61

```
60 Возвращает Entities[Index].CurrentArchetype
```

<a id="sym-1458891"></a>

## UE::Mass::FSingleThreadedEntityStorage::SetArchetypeFromShared

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 63 · function

```
void UE::Mass::FSingleThreadedEntityStorage::SetArchetypeFromShared(int32 Index,TSharedPtr<FMassArchetypeData> & Archetype)
```

AST · строки 63–66

```
65 Записывает в Entities[Index].CurrentArchetype значение Archetype
```

<a id="sym-1458892"></a>

## UE::Mass::FSingleThreadedEntityStorage::SetArchetypeFromShared

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 68 · function

```
void UE::Mass::FSingleThreadedEntityStorage::SetArchetypeFromShared(int32 Index,const TSharedPtr<FMassArchetypeData> & Archetype)
```

AST · строки 68–71

```
70 Записывает в Entities[Index].CurrentArchetype значение Archetype
```

<a id="sym-1458893"></a>

## UE::Mass::FSingleThreadedEntityStorage::GetEntityState

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 73 · function

```
IEntityStorageInterface::EEntityState UE::Mass::FSingleThreadedEntityStorage::GetEntityState(int32 Index) const
```

AST · строки 73–85

```
75 Объявляет — const uint32 CurrentSerialNumber = Entities[Index].SerialNumber;
77 Если (CurrentSerialNumber != 0)
79   Возвращает Entities[Index].CurrentArchetype.Get() ? EEntityState::Created : EEntityState::Reserved
84 Возвращает EEntityState::Free
```

<a id="sym-1458894"></a>

## UE::Mass::FSingleThreadedEntityStorage::GetSerialNumber

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 87 · function

```
int32 UE::Mass::FSingleThreadedEntityStorage::GetSerialNumber(int32 Index) const
```

AST · строки 87–90

```
89 Возвращает Entities[Index].SerialNumber
```

<a id="sym-1458895"></a>

## UE::Mass::FSingleThreadedEntityStorage::IsValidIndex

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 92 · function

```
bool UE::Mass::FSingleThreadedEntityStorage::IsValidIndex(int32 Index) const
```

Возвращает результат Entities.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает Entities.IsValidIndex(Index)
```

<a id="sym-1458896"></a>

## UE::Mass::FSingleThreadedEntityStorage::IsValidHandle

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 97 · function

```
bool UE::Mass::FSingleThreadedEntityStorage::IsValidHandle(FMassEntityHandle EntityHandle) const
```

AST · строки 97–101

```
99 Возвращает Entities.IsValidIndex(EntityHandle.Index) && Entities[EntityHandle.Index].SerialNumber == EntityHandle.SerialNumber
```

<a id="sym-1458897"></a>

## UE::Mass::FSingleThreadedEntityStorage::IsEntityActive

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 103 · function

```
bool UE::Mass::FSingleThreadedEntityStorage::IsEntityActive(FMassEntityHandle EntityHandle) const
```

AST · строки 103–108

```
105 Возвращает IsValidIndex(EntityHandle.Index) && GetSerialNumber(EntityHandle.Index) == EntityHandle.SerialNumber && GetEntityState(EntityHandle.Index) == UE::Mass::IEntityStorageInterface::EEntityState::Created
```

<a id="sym-1458898"></a>

## UE::Mass::FSingleThreadedEntityStorage::GetAllocatedSize

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 110 · function

```
SIZE_T UE::Mass::FSingleThreadedEntityStorage::GetAllocatedSize() const
```

AST · строки 110–113

```
112 Возвращает Entities.GetAllocatedSize() + EntityFreeIndexList.GetAllocatedSize()
```

<a id="sym-1458899"></a>

## UE::Mass::FSingleThreadedEntityStorage::IsValid

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 115 · function

```
bool UE::Mass::FSingleThreadedEntityStorage::IsValid(int32 Index) const
```

AST · строки 115–118

```
117 Возвращает Entities[Index].IsValid()
```

<a id="sym-1458900"></a>

## UE::Mass::FSingleThreadedEntityStorage::AcquireOne

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 120 · function

```
FMassEntityHandle UE::Mass::FSingleThreadedEntityStorage::AcquireOne()
```

AST · строки 120–131

```
122 Вызывает LLM_SCOPE_BYNAME(TEXT("Mass/SingleThreadedStorage"))
123 Объявляет — const int32 SerialNumber = GenerateSerialNumber();
124 Объявляет — const int32 Index = (EntityFreeIndexList.Num() > 0) ? EntityFreeIndexList.Pop(EAllowShrinking::No) : Entities.Add();
125 Записывает в Entities[Index].SerialNumber значение SerialNumber
127 Объявляет — FMassEntityHandle Handle;
128 Записывает в Handle.SerialNumber значение SerialNumber
129 Записывает в Handle.Index значение Index
130 Возвращает Handle
```

<a id="sym-1458901"></a>

## UE::Mass::FSingleThreadedEntityStorage::Acquire

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 133 · function

```
int32 UE::Mass::FSingleThreadedEntityStorage::Acquire(TArrayView<FMassEntityHandle> OutEntityHandles)
```

AST · строки 133–171

```
135 Вызывает LLM_SCOPE_BYNAME(TEXT("Mass/SingleThreadedStorage"))
136 Объявляет — const int32 NumToAdd = OutEntityHandles.Num();
138 Объявляет — const int32 SerialNumber = GenerateSerialNumber();
140 Объявляет — int32 NumAdded = 0;
141 Объявляет — int32 CurrentEntityHandleIndex = 0;
143 Объявляет — const int32 NumAvailableFromFreeList = FMath::Min(NumToAdd, EntityFreeIndexList.Num());
144 Если (NumAvailableFromFreeList > 0)
146   Объявляет — const int32 FirstIndexToUse = EntityFreeIndexList.Num() - NumAvailableFromFreeList;
147   Цикл — for (int32 Index = FirstIndexToUse; Index < EntityFreeIndexList.Num(); ++Index)
149     Объявляет — const int32 EntityIndex = EntityFreeIndexList[Index];
150     Записывает в Entities[EntityIndex].SerialNumber значение SerialNumber
151     Записывает в OutEntityHandles[CurrentEntityHandleIndex++] значение { EntityIndex, SerialNumber }
153   Вызывает EntityFreeIndexList.RemoveAt(FirstIndexToUse, NumAvailableFromFreeList, EAllowShrinking::No)
154   Записывает в NumAdded значение NumAvailableFromFreeList
157 Если (NumAdded < NumToAdd)
159   Объявляет — const int32 RemainingCount = NumToAdd - NumAdded;
160   Объявляет — const int32 StartingIndex = Entities.Num();
161   Вызывает Entities.Add(RemainingCount)
162   Цикл — for (int32 EntityIndex = StartingIndex; EntityIndex < Entities.Num(); ++EntityIndex)
164     Записывает в Entities[EntityIndex].SerialNumber значение SerialNumber
165     Записывает в OutEntityHandles[CurrentEntityHandleIndex++] значение { EntityIndex, SerialNumber }
167   Обновляет NumAdded операцией += с RemainingCount
170 Возвращает NumAdded
```

<a id="sym-1458902"></a>

## UE::Mass::FSingleThreadedEntityStorage::Release

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 173 · function

```
int32 UE::Mass::FSingleThreadedEntityStorage::Release(TConstArrayView<FMassEntityHandle> Handles)
```

AST · строки 173–192

```
175 Вызывает LLM_SCOPE_BYNAME(TEXT("Mass/SingleThreadedStorage"))
176 Объявляет — int DeallocateCount = 0;
178 Вызывает EntityFreeIndexList.Reserve(EntityFreeIndexList.Num() + Handles.Num())
180 Перебор — for (const FMassEntityHandle& Handle : Handles)
182   Объявляет — FEntityData& EntityData = Entities[Handle.Index];
183   Если (EntityData.SerialNumber == Handle.SerialNumber)
185     Вызывает EntityData.Reset()
186     Вызывает EntityFreeIndexList.Add(Handle.Index)
187     Операция — ++DeallocateCount
191 Возвращает DeallocateCount
```

<a id="sym-1458903"></a>

## UE::Mass::FSingleThreadedEntityStorage::ReleaseOne

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 194 · function

```
int32 UE::Mass::FSingleThreadedEntityStorage::ReleaseOne(FMassEntityHandle Handle)
```

AST · строки 194–197

```
196 Возвращает Release(MakeArrayView(&Handle, 1))
```

<a id="sym-1458904"></a>

## UE::Mass::FSingleThreadedEntityStorage::ForceRelease

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 199 · function

```
int32 UE::Mass::FSingleThreadedEntityStorage::ForceRelease(TConstArrayView<FMassEntityHandle> Handles)
```

AST · строки 199–210

```
201 Вызывает LLM_SCOPE_BYNAME(TEXT("Mass/SingleThreadedStorage"))
202 Вызывает EntityFreeIndexList.Reserve(EntityFreeIndexList.Num() + Handles.Num())
203 Перебор — for (const FMassEntityHandle& Handle : Handles)
205   Объявляет — FEntityData& EntityData = Entities[Handle.Index];
206   Вызывает EntityData.Reset()
207   Вызывает EntityFreeIndexList.Add(Handle.Index)
209 Возвращает Handles.Num()
```

<a id="sym-1458905"></a>

## UE::Mass::FSingleThreadedEntityStorage::ForceReleaseOne

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 212 · function

```
int32 UE::Mass::FSingleThreadedEntityStorage::ForceReleaseOne(FMassEntityHandle Handle)
```

AST · строки 212–215

```
214 Возвращает ForceRelease(MakeArrayView(&Handle, 1))
```

<a id="sym-1458906"></a>

## UE::Mass::FSingleThreadedEntityStorage::Num

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 217 · function

```
int32 UE::Mass::FSingleThreadedEntityStorage::Num() const
```

Возвращает результат Entities.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает Entities.Num()
```

<a id="sym-1458907"></a>

## UE::Mass::FSingleThreadedEntityStorage::ComputeFreeSize

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 222 · function

```
int32 UE::Mass::FSingleThreadedEntityStorage::ComputeFreeSize() const
```

Возвращает результат EntityFreeIndexList.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает EntityFreeIndexList.Num()
```

<a id="sym-1458908"></a>

## UE::Mass::FSingleThreadedEntityStorage::FEntityData::~FEntityData

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 231 · prototype

```
UE::Mass::FSingleThreadedEntityStorage::FEntityData::~FEntityData()
```

Явное объявление · строки 231–231

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1458909"></a>

## UE::Mass::FSingleThreadedEntityStorage::FEntityData::Reset

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 233 · function

```
void UE::Mass::FSingleThreadedEntityStorage::FEntityData::Reset()
```

Границы Ctags · строки 233–237

```
235 Вызывает CurrentArchetype.Reset()
236 Записывает в SerialNumber значение 0
```

<a id="sym-1458910"></a>

## UE::Mass::FSingleThreadedEntityStorage::FEntityData::IsValid

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 239 · function

```
bool UE::Mass::FSingleThreadedEntityStorage::FEntityData::IsValid() const
```

Границы Ctags · строки 239–242

```
241 Возвращает SerialNumber != 0 && CurrentArchetype.IsValid()
```

<a id="sym-1458911"></a>

## UE::Mass::FConcurrentEntityStorage::Initialize

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 250 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UE::Mass::FConcurrentEntityStorage::Initialize(const FMassEntityManager_InitParams_Concurrent & InInitializationParams)
```

AST · строки 250–266

```
252 Вызывает LLM_SCOPE_BYNAME(TEXT("Mass/ConcurrentStorage"))
254 Вызывает check(FMath::IsPowerOfTwo(InInitializationParams.MaxEntitiesPerPage))
255 Вызывает check(FMath::IsPowerOfTwo(InInitializationParams.MaxEntityCount))
256 Записывает в MaxEntitiesPerPage значение InInitializationParams.MaxEntitiesPerPage
257 Записывает в MaxEntitiesPerPageShift значение FMath::FloorLog2(InInitializationParams.MaxEntitiesPerPage)
258 Записывает в MaximumEntityCountShift значение FMath::FloorLog2(InInitializationParams.MaxEntityCount)
259 Вызывает checkf(MaximumEntityCountShift < 32, TEXT("Invalid maximum entity count, cannot exceed 31 bits"))
261 Объявляет — const uint64 PagePointerCount = InInitializationParams.MaxEntityCount / InInitializationParams.MaxEntitiesPerPage;
263 Объявляет — const uint64 EntityPageSize = sizeof(void*) * PagePointerCount;
264 Записывает в EntityPages значение static_cast<FEntityData**>(FMemory::Malloc(EntityPageSize, alignof(FEntityData**)))
265 Вызывает FMemory::Memzero(EntityPages, EntityPageSize)
```

<a id="sym-1458912"></a>

## UE::Mass::FConcurrentEntityStorage::~FConcurrentEntityStorage

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 268 · function

```
UE::Mass::FConcurrentEntityStorage::~FConcurrentEntityStorage()
```

AST · строки 268–280

```
270 Если (EntityPages != nullptr)
272   Цикл — for (uint32 Index = 0; Index < PageCount; ++Index)
274     Вызывает FMemory::Free(EntityPages[Index])
275     Записывает в EntityPages[Index] значение nullptr
277   Вызывает FMemory::Free(EntityPages)
278   Записывает в EntityPages значение nullptr
```

<a id="sym-1458913"></a>

## UE::Mass::FConcurrentEntityStorage::GetArchetype

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 282 · function

```
FMassArchetypeData * UE::Mass::FConcurrentEntityStorage::GetArchetype(int32 Index)
```

AST · строки 282–285

```
284 Возвращает LookupEntity(Index).CurrentArchetype.Get()
```

<a id="sym-1458914"></a>

## UE::Mass::FConcurrentEntityStorage::GetArchetype

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 287 · function

```
const FMassArchetypeData * UE::Mass::FConcurrentEntityStorage::GetArchetype(int32 Index) const
```

AST · строки 287–290

```
289 Возвращает LookupEntity(Index).CurrentArchetype.Get()
```

<a id="sym-1458915"></a>

## UE::Mass::FConcurrentEntityStorage::GetArchetypeAsShared

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 292 · function

```
TSharedPtr<FMassArchetypeData> & UE::Mass::FConcurrentEntityStorage::GetArchetypeAsShared(int32 Index)
```

Границы Ctags · строки 292–295

```
294 Возвращает LookupEntity(Index).CurrentArchetype
```

<a id="sym-1458916"></a>

## UE::Mass::FConcurrentEntityStorage::GetArchetypeAsShared

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 297 · function

```
const TSharedPtr<FMassArchetypeData> & UE::Mass::FConcurrentEntityStorage::GetArchetypeAsShared(int32 Index) const
```

Границы Ctags · строки 297–300

```
299 Возвращает LookupEntity(Index).CurrentArchetype
```

<a id="sym-1458917"></a>

## UE::Mass::FConcurrentEntityStorage::SetArchetypeFromShared

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 302 · function

```
void UE::Mass::FConcurrentEntityStorage::SetArchetypeFromShared(int32 Index,TSharedPtr<FMassArchetypeData> & Archetype)
```

AST · строки 302–305

```
304 Записывает в LookupEntity(Index).CurrentArchetype значение Archetype
```

<a id="sym-1458918"></a>

## UE::Mass::FConcurrentEntityStorage::SetArchetypeFromShared

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 307 · function

```
void UE::Mass::FConcurrentEntityStorage::SetArchetypeFromShared(int32 Index,const TSharedPtr<FMassArchetypeData> & Archetype)
```

AST · строки 307–310

```
309 Записывает в LookupEntity(Index).CurrentArchetype значение Archetype
```

<a id="sym-1458919"></a>

## UE::Mass::FConcurrentEntityStorage::GetEntityStateInternal

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 312 · function

```
IEntityStorageInterface::EEntityState UE::Mass::FConcurrentEntityStorage::GetEntityStateInternal(const FEntityData & EntityData) const
```

AST · строки 312–328

```
320 Если (EntityData.CurrentArchetype != nullptr)
322   Возвращает EEntityState::Created
325 Возвращает EntityData.bIsAllocated ? EEntityState::Reserved : EEntityState::Free
```

<a id="sym-1458920"></a>

## UE::Mass::FConcurrentEntityStorage::GetEntityState

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 330 · function

```
IEntityStorageInterface::EEntityState UE::Mass::FConcurrentEntityStorage::GetEntityState(int32 Index) const
```

AST · строки 330–333

```
332 Возвращает GetEntityStateInternal(LookupEntity(Index))
```

<a id="sym-1458921"></a>

## UE::Mass::FConcurrentEntityStorage::GetSerialNumber

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 335 · function

```
int32 UE::Mass::FConcurrentEntityStorage::GetSerialNumber(int32 Index) const
```

AST · строки 335–338

```
337 Возвращает LookupEntity(Index).GenerationId
```

<a id="sym-1458922"></a>

## UE::Mass::FConcurrentEntityStorage::IsValidIndex

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 340 · function

```
bool UE::Mass::FConcurrentEntityStorage::IsValidIndex(int32 Index) const
```

AST · строки 340–349

```
343 Если (Index >= 0)
345   Объявляет — const uint32 PageIndex = static_cast<uint32>(Index) >> MaxEntitiesPerPageShift;
346   Возвращает PageIndex < PageCount
348 Возвращает false
```

<a id="sym-1458923"></a>

## UE::Mass::FConcurrentEntityStorage::IsValidHandle

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 351 · function

```
bool UE::Mass::FConcurrentEntityStorage::IsValidHandle(FMassEntityHandle EntityHandle) const
```

AST · строки 351–355

```
353 Возвращает IsValidIndex(EntityHandle.Index) && LookupEntity(EntityHandle.Index).GetSerialNumber() == EntityHandle.SerialNumber
```

<a id="sym-1458924"></a>

## UE::Mass::FConcurrentEntityStorage::IsEntityActive

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 357 · function

```
bool UE::Mass::FConcurrentEntityStorage::IsEntityActive(FMassEntityHandle EntityHandle) const
```

AST · строки 357–366

```
359 Если (IsValidIndex(EntityHandle.Index))
361   Объявляет — const FEntityData& EntityData = LookupEntity(EntityHandle.Index);
362   Возвращает EntityData.GetSerialNumber() == EntityHandle.SerialNumber && GetEntityStateInternal(EntityData) == UE::Mass::IEntityStorageInterface::EEntityState::Created
365 Возвращает false
```

<a id="sym-1458925"></a>

## UE::Mass::FConcurrentEntityStorage::GetAllocatedSize

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 368 · function

```
SIZE_T UE::Mass::FConcurrentEntityStorage::GetAllocatedSize() const
```

AST · строки 368–382

```
370 Объявляет — const SIZE_T EntityFreeListSizeBytes = EntityFreeIndexList.GetAllocatedSize();
373 Объявляет — const SIZE_T PageSizeBytes = ComputePageSize();
374 Объявляет — const SIZE_T PageAllocatedSizeBytes = PageCount * PageSizeBytes;
377 Объявляет — const uint32 MaxEntities = 1 << MaximumEntityCountShift;
378 Объявляет — const uint32 MaxPageCount = (MaxEntities / MaxEntitiesPerPage);
379 Объявляет — const SIZE_T PagePointerArraySizeBytes = MaxPageCount * sizeof(FEntityData**);
381 Возвращает PageAllocatedSizeBytes + PagePointerArraySizeBytes + EntityFreeListSizeBytes
```

<a id="sym-1458926"></a>

## UE::Mass::FConcurrentEntityStorage::IsValid

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 384 · function

```
bool UE::Mass::FConcurrentEntityStorage::IsValid(int32 Index) const
```

AST · строки 384–387

```
386 Возвращает LookupEntity(Index).CurrentArchetype != nullptr
```

<a id="sym-1458927"></a>

## UE::Mass::FConcurrentEntityStorage::AddPage

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 389 · function

```
bool UE::Mass::FConcurrentEntityStorage::AddPage()
```

AST · строки 389–445

```
391 Вызывает LLM_SCOPE_BYNAME(TEXT("Mass/ConcurrentStorage"))
392 Вызывает check(FreeListMutex.IsLocked())
393 Объявляет — UE::TUniqueLock PageAllocateLock(PageAllocateMutex);
396 Объявляет — const uint32 NewPageIndex = PageCount;
397 Вызывает checkf(((NewPageIndex + 1) << MaxEntitiesPerPageShift) < (1u << MaximumEntityCountShift), TEXT("Exhausted number of entities"))
399 Объявляет — const uint64 PageSize = ComputePageSize();
400 Объявляет — FEntityData* Page = static_cast<FEntityData*>(FMemory::Malloc(PageSize, alignof(FEntityData)));
402 Если (Page == nullptr)
404   Возвращает false
411 Вызывает FMemory::Memzero(Page, PageSize)
413 Записывает в EntityPages[PageCount] значение Page
414 Операция — ++PageCount
418 Операция — static_assert(UE::Mass::Private::InvalidEntityIndex == 0, "Free Entity list algorithm depends on InvalidEntityIndex being 0");
419 Объявляет — int32 NewEntityIndexStart;
420 Если (LIKELY(NewPageIndex != 0))
422   Записывает в NewEntityIndexStart значение NewPageIndex << MaxEntitiesPerPageShift
424 Иначе
426   Записывает в NewEntityIndexStart значение 1
428   Объявляет — FEntityData* SentinelEntity = new (Page + UE::Mass::Private::InvalidEntityIndex) FEntityData();
429   Записывает в SentinelEntity->bIsAllocated значение 1
430   Операция — ++SentinelEntity->GenerationId
433 Объявляет — const int32 NewEntityIndexEnd = (NewPageIndex + 1) << MaxEntitiesPerPageShift;
435 Вызывает EntityFreeIndexList.Reserve(NewEntityIndexEnd - NewEntityIndexStart)
438 Цикл — for (int32 NewEntityIndex = NewEntityIndexEnd - 1; NewEntityIndex >= NewEntityIndexStart; --NewEntityIndex)
441   Вызывает EntityFreeIndexList.Push(NewEntityIndex)
444 Возвращает true
```

<a id="sym-1458928"></a>

## UE::Mass::FConcurrentEntityStorage::AcquireOne

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 447 · function

```
FMassEntityHandle UE::Mass::FConcurrentEntityStorage::AcquireOne()
```

AST · строки 447–475

```
449 Объявляет — int32 EntityIndex;
451 Объявляет — UE::TUniqueLock FreeListLock(FreeListMutex);
453 Если (UNLIKELY(EntityFreeIndexList.IsEmpty()))
455   Вызывает AddPage()
458 Записывает в EntityIndex значение EntityFreeIndexList.Pop(EAllowShrinking::No)
460 Операция — ++EntityCount
463 Объявляет — FEntityData& EntityData = LookupEntity(EntityIndex);
467 Операция — ++EntityData.GenerationId
468 Записывает в EntityData.bIsAllocated значение 1
469 Объявляет — int32 SerialNumber = EntityData.GetSerialNumber();
471 Объявляет — FMassEntityHandle Handle;
472 Записывает в Handle.SerialNumber значение SerialNumber
473 Записывает в Handle.Index значение EntityIndex
474 Возвращает Handle
```

<a id="sym-1458929"></a>

## UE::Mass::FConcurrentEntityStorage::Acquire

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 477 · function

```
int32 UE::Mass::FConcurrentEntityStorage::Acquire(TArrayView<FMassEntityHandle> OutEntityHandles)
```

AST · строки 477–520

```
479 Объявляет — const int32 NumberToAdd = OutEntityHandles.Num();
481 Объявляет — int32 CountAdded = 0;
482 Объявляет — int32 CountLeft = NumberToAdd;
483 Объявляет — int32 CurrentEntityHandleIndex = 0;
485 Цикл с условием — while (CountLeft > 0)
487   Объявляет — UE::TUniqueLock FreeListLock(FreeListMutex);
489   Если (UNLIKELY(EntityFreeIndexList.IsEmpty()))
491     Если (AddPage() == false)
493       Выходит из ближайшего цикла или switch — break;
497   Объявляет — const int32 CountToProcess = FMath::Min(CountLeft, EntityFreeIndexList.Num());
499   Цикл — for (int32 Iteration = 0; Iteration < CountToProcess; ++Iteration)
501     Объявляет — const int32 EntityIndex = EntityFreeIndexList.Pop(EAllowShrinking::No);
503     Объявляет — FEntityData& EntityData = LookupEntity(EntityIndex);
507     Операция — ++EntityData.GenerationId
508     Записывает в EntityData.bIsAllocated значение 1
509     Объявляет — const int32 SerialNumber = EntityData.GetSerialNumber();
511     Записывает в OutEntityHandles[CurrentEntityHandleIndex++] значение { EntityIndex, SerialNumber }
514   Обновляет CountAdded операцией += с CountToProcess
515   Обновляет EntityCount операцией += с CountToProcess
516   Обновляет CountLeft операцией -= с CountToProcess
519 Возвращает CountAdded
```

<a id="sym-1458930"></a>

## UE::Mass::FConcurrentEntityStorage::Release

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 522 · function

```
int32 UE::Mass::FConcurrentEntityStorage::Release(TConstArrayView<FMassEntityHandle> Handles)
```

AST · строки 522–579

```
524 Вызывает LLM_SCOPE_BYNAME(TEXT("Mass/ConcurrentStorage"))
525 Объявляет — int32 DeallocateCount = 0;
527 Объявляет — int32 BeginHandlesIndexToFree = 0;
528 Объявляет — int32 AllocatedRunLength = 0;
531 Объявляет — auto FreeRunOfHandles = [this, &BeginHandlesIndexToFree, &AllocatedRunLength, Handles]() { if (AllocatedRunLength > 0) // Cheaper than taking the lock for each in case of runs of unallocated handles { UE::TUniqueLock FreeListLock(FreeListMutex); EntityFreeIndexList.Reserve(EntityFreeIndexList.Num() + AllocatedRunLength); for (int32 IndexToFree = BeginHandlesIndexToFree; IndexToFree < BeginHandlesIndexToFree + AllocatedRunLength; ++IndexToFree) { const FMassEntityHandle& HandleToFree = Handles[IndexToFree]; EntityFreeIndexList.Add(HandleToFree.Index); } } BeginHandlesIndexToFree += (AllocatedRunLength + 1); // +1 to skip to next iteration AllocatedRunLength = 0; };
547 Цикл — for (int32 Index = 0, End = Handles.Num(); Index < End; ++Index)
549   Объявляет — const FMassEntityHandle& Handle = Handles[Index];
550   Объявляет — FEntityData& EntityData = LookupEntity(Handle.Index);
551   Если (EntityData.GetSerialNumber() == Handle.SerialNumber)
553     Операция — ++AllocatedRunLength
555     Операция — ++EntityData.GenerationId
556     Записывает в EntityData.bIsAllocated значение 0
557     Вызывает EntityData.CurrentArchetype.Reset()
559     Операция — ++DeallocateCount
561   Иначе
566     Вызывает FreeRunOfHandles()
571 Вызывает FreeRunOfHandles()
574 Объявляет — UE::TUniqueLock FreeListLock(FreeListMutex);
575 Обновляет EntityCount операцией -= с DeallocateCount
578 Возвращает DeallocateCount
```

<a id="sym-1458931"></a>

## UE::Mass::FConcurrentEntityStorage::Release::__anonbc2a30540102

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 532 · function

```
UE::Mass::FConcurrentEntityStorage::Release::__anonbc2a30540102()
```

Лямбда AST · строки 532–545

```
531 Захват лямбды — [this, &BeginHandlesIndexToFree, &AllocatedRunLength, Handles]
533 Если (AllocatedRunLength > 0)
535   Объявляет — UE::TUniqueLock FreeListLock(FreeListMutex);
536   Вызывает EntityFreeIndexList.Reserve(EntityFreeIndexList.Num() + AllocatedRunLength)
537   Цикл — for (int32 IndexToFree = BeginHandlesIndexToFree; IndexToFree < BeginHandlesIndexToFree + AllocatedRunLength; ++IndexToFree)
539     Объявляет — const FMassEntityHandle& HandleToFree = Handles[IndexToFree];
540     Вызывает EntityFreeIndexList.Add(HandleToFree.Index)
543 Обновляет BeginHandlesIndexToFree операцией += с (AllocatedRunLength + 1)
544 Записывает в AllocatedRunLength значение 0
```

<a id="sym-1458932"></a>

## UE::Mass::FConcurrentEntityStorage::ReleaseOne

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 581 · function

```
int32 UE::Mass::FConcurrentEntityStorage::ReleaseOne(FMassEntityHandle Handle)
```

AST · строки 581–584

```
583 Возвращает Release(MakeArrayView(&Handle, 1))
```

<a id="sym-1458933"></a>

## UE::Mass::FConcurrentEntityStorage::ForceRelease

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 586 · function

```
int32 UE::Mass::FConcurrentEntityStorage::ForceRelease(TConstArrayView<FMassEntityHandle> Handles)
```

AST · строки 586–612

```
588 Вызывает LLM_SCOPE_BYNAME(TEXT("Mass/ConcurrentStorage"))
591 Перебор — for (const FMassEntityHandle& Handle : Handles)
593   Объявляет — FEntityData& EntityData = LookupEntity(Handle.Index);
595   Операция — ++EntityData.GenerationId
596   Записывает в EntityData.bIsAllocated значение 0
597   Вызывает EntityData.CurrentArchetype.Reset()
601 Объявляет — UE::TUniqueLock FreeListLock(FreeListMutex);
602 Вызывает EntityFreeIndexList.Reserve(EntityFreeIndexList.Num() + Handles.Num())
603 Перебор — for (const FMassEntityHandle& Handle : Handles)
605   Вызывает EntityFreeIndexList.Add(Handle.Index)
608 Обновляет EntityCount операцией -= с Handles.Num()
611 Возвращает Handles.Num()
```

<a id="sym-1458934"></a>

## UE::Mass::FConcurrentEntityStorage::ForceReleaseOne

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 614 · function

```
int32 UE::Mass::FConcurrentEntityStorage::ForceReleaseOne(FMassEntityHandle Handle)
```

AST · строки 614–617

```
616 Возвращает ForceRelease(MakeArrayView(&Handle, 1))
```

<a id="sym-1458935"></a>

## UE::Mass::FConcurrentEntityStorage::Num

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 619 · function

```
int32 UE::Mass::FConcurrentEntityStorage::Num() const
```

AST · строки 619–622

```
621 Возвращает MaxEntitiesPerPage * PageCount
```

<a id="sym-1458936"></a>

## UE::Mass::FConcurrentEntityStorage::ComputeFreeSize

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 624 · function

```
int32 UE::Mass::FConcurrentEntityStorage::ComputeFreeSize() const
```

Возвращает результат EntityFreeIndexList.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 624–627

```
626 Возвращает EntityFreeIndexList.Num()
```

<a id="sym-1458937"></a>

## UE::Mass::FConcurrentEntityStorage::LookupEntity

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 629 · function

```
FConcurrentEntityStorage::FEntityData & UE::Mass::FConcurrentEntityStorage::LookupEntity(int32 Index)
```

Границы Ctags · строки 629–644

```
632 Объявляет — const uint32 PageIndex = static_cast<uint32>(Index) >> MaxEntitiesPerPageShift;
635 Объявляет — const uint32 EntityOffset = (PageIndex << MaxEntitiesPerPageShift);
636 Объявляет — const uint32 InternalPageIndex = static_cast<uint32>(Index) - EntityOffset;
638 Вызывает check((Index >= 0) && (Index >= static_cast<int32>(EntityOffset)))
641 Объявляет — FEntityData* PageStart = EntityPages[PageIndex];
642 Объявляет — FEntityData& EntityData = PageStart[InternalPageIndex];
643 Возвращает EntityData
```

<a id="sym-1458938"></a>

## UE::Mass::FConcurrentEntityStorage::LookupEntity

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 646 · function

```
const FConcurrentEntityStorage::FEntityData & UE::Mass::FConcurrentEntityStorage::LookupEntity(int32 Index) const
```

Границы Ctags · строки 646–649

```
648 Возвращает const_cast<FConcurrentEntityStorage*>(this)->LookupEntity(Index)
```

<a id="sym-1458939"></a>

## UE::Mass::FConcurrentEntityStorage::ComputePageSize

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 651 · function

```
uint64 UE::Mass::FConcurrentEntityStorage::ComputePageSize() const
```

AST · строки 651–654

```
653 Возвращает sizeof(FEntityData) << MaxEntitiesPerPageShift
```

<a id="sym-1458940"></a>

## UE::Mass::FConcurrentEntityStorage::DebugAssumptionsSelfTest

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 657 · function

```
bool UE::Mass::FConcurrentEntityStorage::DebugAssumptionsSelfTest()
```

AST · строки 657–672

```
661 Объявляет — FEntityData DefaultData;
662 Объявляет — FEntityData ZeroedData;
663 Вызывает FMemory::Memzero(&ZeroedData, sizeof(FEntityData))
665 Если (DefaultData != ZeroedData)
667   Вызывает UE_LOGF(LogMass, Error, "%s assumption about default FEntityData values is no longer true.", __FUNCTION__)
668   Возвращает false
671 Возвращает true
```

<a id="sym-1458941"></a>

## UE::Mass::FConcurrentEntityStorage::FEntityData::~FEntityData

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 678 · prototype

```
UE::Mass::FConcurrentEntityStorage::FEntityData::~FEntityData()
```

Явное объявление · строки 678–678

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1458942"></a>

## UE::Mass::FConcurrentEntityStorage::FEntityData::GetSerialNumber

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 680 · function

```
int32 UE::Mass::FConcurrentEntityStorage::FEntityData::GetSerialNumber() const
```

Границы Ctags · строки 680–683

```
682 Возвращает static_cast<int32>(GenerationId)
```

<a id="sym-1458943"></a>

## UE::Mass::FConcurrentEntityStorage::FEntityData::operator ==

Source/Runtime/MassEntity/Private/MassEntityManagerStorage.cpp, строка 685 · function

```
bool UE::Mass::FConcurrentEntityStorage::FEntityData::operator ==(const FEntityData & Other) const
```

Границы Ctags · строки 685–690

```
687 Возвращает CurrentArchetype == Other.CurrentArchetype && GenerationId == Other.GenerationId && bIsAllocated == Other.bIsAllocated
```

<a id="sym-1458944"></a>

## FMassEntityModule::StartupModule

Source/Runtime/MassEntity/Private/MassEntityModule.cpp, строка 16 · prototype

```
void FMassEntityModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-1458945"></a>

## FMassEntityModule::ShutdownModule

Source/Runtime/MassEntity/Private/MassEntityModule.cpp, строка 17 · prototype

```
void FMassEntityModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458947)

<a id="sym-1458946"></a>

## IMPLEMENT_MODULE

Source/Runtime/MassEntity/Private/MassEntityModule.cpp, строка 20 · function

```
IMPLEMENT_MODULE(FMassEntityModule,MassEntity)
```

Границы Ctags · строки 20–36

```
24 Ветка препроцессора — #if WITH_UNREAL_DEVELOPER_TOOLS
25   Вызывает FModuleManager::Get().LoadModule("MassEntityTestSuite")
28 Ветка препроцессора — #if MASS_DO_PARALLEL
29   Вызывает UE_LOGF(LogMass, Log, "MassEntity running with MULTITHREADING support.")
30   Ветка препроцессора — #else
31     Вызывает UE_LOGF(LogMass, Log, "MassEntity running in game thread.")
34 Вызывает UE::Mass::Relations::RegisterChildOfRelation()
35 Вызывает UE::Mass::FElementBitSet::OnModuleInitialized()
```

<a id="sym-1458947"></a>

## FMassEntityModule::ShutdownModule

Source/Runtime/MassEntity/Private/MassEntityModule.cpp, строка 38 · function

```
void FMassEntityModule::ShutdownModule()
```

AST · строки 38–44

```
40 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
41   Вызывает FMassDebugger::ShutdownDebugger()
43 Вызывает UE::Mass::FElementBitSet::OnModuleShutdown()
```

<a id="sym-1458948"></a>

## FScopedEntityQueryContext::FScopedEntityQueryContext

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 41 · function

```
FScopedEntityQueryContext::FScopedEntityQueryContext(FMassEntityQuery & InQuery,FMassExecutionContext & ExecutionContext)
```

AST · строки 41–66

```
42 Инициализирует — : Query(InQuery), CachedExecutionContext(ExecutionContext) , ScopedAccessDetector(InQuery)
46 Вызывает ExecutionContext.PreQueryCallback(&InQuery)
48 Вызывает CachedExecutionContext.PushQuery(InQuery)
51 Объявляет — FStringOutputDevice ErrorOutput;
52 Объявляет — UE::Mass::ErrorReporting::FScopedOutputDevice ScopedOutput(ErrorOutput);
53 Записывает в bSubsystemRequirementsCached значение CachedExecutionContext.CacheSubsystemRequirements(InQuery)
54 Если (!bSubsystemRequirementsCached)
56   Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
57     Вызывает UE_VLOG_UELOG(ExecutionContext.GetSharedEntityManager().Get().GetOwner(), LogMass, Log , TEXT("Mass query '%s' can't be successfully set up due to subsystem requirements not being met: %s") , *ExecutionContext.DebugGetExecutionDesc() , *ErrorOutput)
61     Ветка препроцессора — #else
62       Вызывает UE_VLOG_UELOG(ExecutionContext.GetSharedEntityManager().Get().GetOwner(), LogMass, Log , TEXT("Mass query can't be successfully set up due to subsystem requirements not being met: %s"), *ErrorOutput)
```

<a id="sym-1458949"></a>

## FScopedEntityQueryContext::~FScopedEntityQueryContext

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 68 · function

```
FScopedEntityQueryContext::~FScopedEntityQueryContext()
```

AST · строки 68–79

```
71 Вызывает CachedExecutionContext.PostQueryCallback(&Query)
73 Если (IsSuccessfullySetUp())
75   Вызывает CachedExecutionContext.ClearExecutionData()
76   Вызывает CachedExecutionContext.FlushDeferred()
78 Вызывает CachedExecutionContext.PopQuery(Query)
```

<a id="sym-1458950"></a>

## FScopedEntityQueryContext::IsSuccessfullySetUp

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 81 · function

```
bool FScopedEntityQueryContext::IsSuccessfullySetUp() const
```

AST · строки 81–84

```
83 Возвращает bSubsystemRequirementsCached
```

<a id="sym-1458951"></a>

## FMassEntityQuery::FMassEntityQuery

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 95 · function

```
FMassEntityQuery::FMassEntityQuery(UMassProcessor & Owner)
```

AST с фрагментами · строки 95–99

```
97 Вызывает UE_TRACE_MASS_QUERY_CREATED()
98 Вызывает RegisterWithProcessor(Owner)
```

<a id="sym-1458952"></a>

## FMassEntityQuery::FMassEntityQuery

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 101 · function

```
FMassEntityQuery::FMassEntityQuery(const TSharedPtr<FMassEntityManager> & EntityManager)
```

AST с фрагментами · строки 101–105

```
102 Инициализирует — : FMassFragmentRequirements(EntityManager)
104 Вызывает UE_TRACE_MASS_QUERY_CREATED()
```

<a id="sym-1458953"></a>

## FMassEntityQuery::FMassEntityQuery

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 107 · function

```
FMassEntityQuery::FMassEntityQuery(const TSharedRef<FMassEntityManager> & EntityManager,std::initializer_list<UScriptStruct * > InitList)
```

AST с фрагментами · строки 107–115

```
108 Инициализирует — : FMassFragmentRequirements(EntityManager)
110 Вызывает UE_TRACE_MASS_QUERY_CREATED()
111 Перебор — for (const UScriptStruct* FragmentType : InitList)
113   Вызывает AddRequirement(FragmentType, EMassFragmentAccess::ReadWrite, EMassFragmentPresence::All)
```

<a id="sym-1458954"></a>

## FMassEntityQuery::FMassEntityQuery

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 117 · function

```
FMassEntityQuery::FMassEntityQuery(const TSharedRef<FMassEntityManager> & EntityManager,TConstArrayView<const UScriptStruct * > InitList)
```

AST с фрагментами · строки 117–125

```
118 Инициализирует — : FMassFragmentRequirements(EntityManager)
120 Вызывает UE_TRACE_MASS_QUERY_CREATED()
121 Перебор — for (const UScriptStruct* FragmentType : InitList)
123   Вызывает AddRequirement(FragmentType, EMassFragmentAccess::ReadWrite, EMassFragmentPresence::All)
```

<a id="sym-1458955"></a>

## FMassEntityQuery::RegisterWithProcessor

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 127 · function

```
void FMassEntityQuery::RegisterWithProcessor(UMassProcessor & Owner)
```

AST с фрагментами · строки 127–136

```
129 Объявляет — UE_TRACE_MASS_QUERY_REGISTERED_TO_PROCESSOR(&Owner) ExpectedContextType = EMassExecutionContextType::Processor;
132 Вызывает Owner.RegisterQuery(*this)
133 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
134   Записывает в bRegistered значение true
```

<a id="sym-1458956"></a>

## FMassEntityQuery::CacheArchetypes

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 138 · function

```
void FMassEntityQuery::CacheArchetypes()
```

AST с фрагментами · строки 138–231

```
140 Вызывает check(CachedEntityManager)
142 Объявляет — const uint32 InEntityManagerHash = PointerHash(CachedEntityManager.Get());
145 Объявляет — bool bUpdateArchetypes = CachedEntityManager->GetArchetypeDataVersion() != LastUpdatedArchetypeDataVersion;
148 Если (EntitySubsystemHash != InEntityManagerHash || HasIncrementalChanges())
150   Записывает в bUpdateArchetypes значение true
151   Записывает в EntitySubsystemHash значение InEntityManagerHash
152   Вызывает ValidArchetypes.Reset()
153   Вызывает OrderedArchetypeIndices.Reset()
154   Вызывает CachedGroupIDs.Reset()
155   Записывает в LastUpdatedArchetypeDataVersion значение 0
156   Вызывает ArchetypeFragmentMapping.Reset()
158   Если (HasIncrementalChanges())
160     Вызывает ConsumeIncrementalChangesCount()
161     Если (CheckValidity())
163       Вызывает SortRequirements()
165     Иначе
167       Записывает в bUpdateArchetypes значение false
168       Вызывает UE_VLOG_UELOG(CachedEntityManager->GetOwner(), LogMass, Error, TEXT("FMassEntityQuery::CacheArchetypes: requirements not valid: %s"), *FMassDebugger::GetRequirementsDescription(*this))
174 Если (bUpdateArchetypes)
176   Объявляет — TArray<FMassArchetypeHandle> NewValidArchetypes;
177   Ветка препроцессора — #if WITH_EDITOR
178     Если (bHasArchetypeMatchOverride)
180       Вызывает CachedEntityManager->ForEachArchetype(static_cast<int32>(LastUpdatedArchetypeDataVersion), TNumericLimits<int32>::Max() /*last*/, [this, &NewValidArchetypes](const FMassEntityManager& EntityManager, const FMassArchetypeHandle& Handle) { const FMassArchetypeCompositionDescriptor& Composition = EntityManager.GetArchetypeComposition(Handle); if (ArchetypeMatchOverride.Match(&ArchetypeMatchOverride.Data, Composition)) { NewValidArchetypes.Add(Handle); } })
189     Фрагмент с неоднозначным синтаксисом — else
192   Вызывает CachedEntityManager->GetMatchingArchetypes(*this, NewValidArchetypes, LastUpdatedArchetypeDataVersion)
194   Записывает в LastUpdatedArchetypeDataVersion значение CachedEntityManager->GetArchetypeDataVersion()
195   Если (NewValidArchetypes.Num())
197     Объявляет — const int32 FirstNewArchetype = ValidArchetypes.Num();
198     Вызывает ValidArchetypes.Append(NewValidArchetypes)
200     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("Mass RequirementsBinding")
201     Объявляет — const TConstArrayView<FMassFragmentRequirementDescription> LocalRequirements = GetFragmentRequirements();
202     Вызывает ArchetypeFragmentMapping.AddDefaulted(NewValidArchetypes.Num())
203     Цикл — for (int i = FirstNewArchetype; i < ValidArchetypes.Num(); ++i)
205       Объявляет — FMassArchetypeData& ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(ValidArchetypes[i]);
206       Вызывает ArchetypeData.GetRequirementsFragmentMapping(LocalRequirements, ArchetypeFragmentMapping[i].EntityFragments)
207       Если (ChunkFragmentRequirements.Num())
209         Вызывает ArchetypeData.GetRequirementsChunkFragmentMapping(ChunkFragmentRequirements, ArchetypeFragmentMapping[i].ChunkFragments)
211       Если (ConstSharedFragmentRequirements.Num())
213         Вызывает ArchetypeData.GetRequirementsConstSharedFragmentMapping(ConstSharedFragmentRequirements, ArchetypeFragmentMapping[i].ConstSharedFragments)
215       Если (SharedFragmentRequirements.Num())
217         Вызывает ArchetypeData.GetRequirementsSharedFragmentMapping(SharedFragmentRequirements, ArchetypeFragmentMapping[i].SharedFragments)
221     Если (IsGrouping())
223       Вызывает SortArchetypes(FirstNewArchetype)
225     Иначе
227       Вызывает BuildOrderedArchetypeIndices(FirstNewArchetype)
```

<a id="sym-1458957"></a>

## FMassEntityQuery::CacheArchetypes::__anon80b4387a0202

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 181 · function

```
FMassEntityQuery::CacheArchetypes::__anon80b4387a0202(const FMassEntityManager& EntityManager, const FMassArchetypeHandle& Handle)
```

Лямбда AST · строки 181–187

```
180 Захват лямбды — [this, &NewValidArchetypes]
182 Объявляет — const FMassArchetypeCompositionDescriptor& Composition = EntityManager.GetArchetypeComposition(Handle);
183 Если (ArchetypeMatchOverride.Match(&ArchetypeMatchOverride.Data, Composition))
185   Вызывает NewValidArchetypes.Add(Handle)
```

<a id="sym-1458958"></a>

## FMassEntityQuery::ForEachEntityChunkInCollections

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 233 · function

```
void FMassEntityQuery::ForEachEntityChunkInCollections(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,FMassExecutionContext & ExecutionContext,const FMassExecuteFunction & ExecuteFunction)
```

AST · строки 233–240

```
236 Перебор — for (const FMassArchetypeEntityCollection& EntityCollection : EntityCollections)
238   Вызывает ForEachEntityChunk(EntityCollection, ExecutionContext, ExecuteFunction)
```

<a id="sym-1458959"></a>

## FMassEntityQuery::ForEachEntityChunk

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 242 · function

```
void FMassEntityQuery::ForEachEntityChunk(const FMassArchetypeEntityCollection & EntityCollection,FMassExecutionContext & ExecutionContext,const FMassExecuteFunction & ExecuteFunction)
```

AST · строки 242–248

```
245 Вызывает ExecutionContext.SetEntityCollection(EntityCollection)
246 Вызывает ForEachEntityChunk(ExecutionContext, ExecuteFunction)
247 Вызывает ExecutionContext.ClearEntityCollection()
```

<a id="sym-1458960"></a>

## FMassEntityQuery::ForEachEntityChunk

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 250 · function

```
void FMassEntityQuery::ForEachEntityChunk(FMassArchetypeEntityCollection && EntityCollection,FMassExecutionContext & ExecutionContext,const FMassExecuteFunction & ExecuteFunction)
```

AST · строки 250–256

```
253 Вызывает ExecutionContext.SetEntityCollection(Forward<FMassArchetypeEntityCollection>(EntityCollection))
254 Вызывает ForEachEntityChunk(ExecutionContext, ExecuteFunction)
255 Вызывает ExecutionContext.ClearEntityCollection()
```

<a id="sym-1458961"></a>

## FMassEntityQuery::ForEachEntityChunk

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 258 · function

```
void FMassEntityQuery::ForEachEntityChunk(FMassExecutionContext & ExecutionContext,const FMassExecuteFunction & ExecuteFunction)
```

AST с фрагментами · строки 258–396

```
260 Вызывает UE_TRACE_SCOPED_MASS_QUERY_FOR_EACH()
262 Вызывает checkf(CachedEntityManager == ExecutionContext.GetSharedEntityManager() && CachedEntityManager.IsValid() , TEXT("FMassEntityQuery needs to be initialized with a valid EntityManager and the execution context has to come from the same manager"))
265 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
266   Вызывает checkf(ExecutionContext.GetExecutionType() == ExpectedContextType && (ExpectedContextType == EMassExecutionContextType::Local || bRegistered) , TEXT("ExecutionContextType mismatch, make sure all the queries run as part of processor execution are registered with some processor with a FMassEntityQuery::RegisterWithProcessor call"))
270 Объявляет — FScopedEntityQueryContext ScopedQueryContext(*this, ExecutionContext);
272 Если (ScopedQueryContext.IsSuccessfullySetUp() == false)
275   Завершает вызов без значения
278 Если (FMassFragmentRequirements::IsEmpty())
280   Если (ensureMsgf(ExecutionContext.GetEntityCollection().IsEmpty() == false, TEXT("Using empty queries is only supported in combination with Entity Collections that explicitly indicate entities to process")))
282     Объявляет — static const FMassQueryRequirementIndicesMapping EmptyMapping;
284     Объявляет — const FMassArchetypeHandle& ArchetypeHandle = ExecutionContext.GetEntityCollection().GetArchetype();
285     Объявляет — FMassArchetypeData& ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(ArchetypeHandle);
287     Если (ExecutionContext.HasChunkQueueFunc())
289       Перебор — for (const FMassArchetypeEntityCollection::FArchetypeEntityRange& Range : ExecutionContext.GetEntityCollection().GetRanges())
291         Вызывает ExecutionContext.QueueChunkChecked({ .SourceQuery = this, .Archetype = &ArchetypeData, .EntityRange = Range, .ExecuteFunction = &ExecuteFunction, .ChunkCondition = &ChunkCondition, .RequirementMapping = nullptr, .bParallelExecution = false})
301     Иначе
303       Вызывает ArchetypeData.ExecuteFunction(ExecutionContext, ExecuteFunction , EmptyMapping , ExecutionContext.GetEntityCollection().GetRanges() , ChunkCondition)
310 Иначе
315   Вызывает CacheArchetypes()
318   Если (ExecutionContext.GetEntityCollection().IsEmpty() == false)
320     Объявляет — const FMassArchetypeHandle& ArchetypeHandle = ExecutionContext.GetEntityCollection().GetArchetype();
321     Объявляет — const int32 ArchetypeIndex = ValidArchetypes.Find(ArchetypeHandle);
324     Если (ArchetypeIndex == INDEX_NONE)
326       Вызывает UE_VLOG_UELOG(CachedEntityManager->GetOwner(), LogMass, Verbose, TEXT("Attempted to execute FMassEntityQuery with an incompatible Archetype: %s. Note that this is fine for observers.") , *FMassDebugger::GetArchetypeRequirementCompatibilityDescription(*this, ArchetypeHandle))
329       Завершает вызов без значения
332     Вызывает ExecutionContext.ApplyFragmentRequirements(*this)
334     Объявляет — FMassArchetypeData& ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(ArchetypeHandle);
336     Вызывает UE_TRACE_SCOPED_MASS_QUERY_FOR_EACH_REPORT_ARCHETYPE(ArchetypeData)
338     Если (ExecutionContext.HasChunkQueueFunc())
340       Перебор — for (const FMassArchetypeEntityCollection::FArchetypeEntityRange& Range : ExecutionContext.GetEntityCollection().GetRanges())
342         Вызывает ExecutionContext.QueueChunkChecked({ .SourceQuery = this, .Archetype = &ArchetypeData, .EntityRange = Range, .ExecuteFunction = &ExecuteFunction, .ChunkCondition = &ChunkCondition, .RequirementMapping = &GetRequirementsMappingForArchetype(ArchetypeHandle), .bParallelExecution = false })
352     Иначе
354       Вызывает ArchetypeData.ExecuteFunction(ExecutionContext, ExecuteFunction , GetRequirementsMappingForArchetype(ArchetypeHandle) , ExecutionContext.GetEntityCollection().GetRanges() , ChunkCondition)
361   Иначе
364     Вызывает ExecutionContext.ApplyFragmentRequirements(*this)
367     Вызывает checkSlow(OrderedArchetypeIndices.Num() == ValidArchetypes.Num())
368     Перебор — for (const int32 ArchetypeIndex : OrderedArchetypeIndices)
370       Объявляет — const FMassArchetypeHandle& ArchetypeHandle = ValidArchetypes[ArchetypeIndex];
371       Объявляет — FMassArchetypeData& ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(ArchetypeHandle);
373       Если (ExecutionContext.HasChunkQueueFunc())
375         Цикл — for (int32 ChunkIndex = 0; ChunkIndex < ArchetypeData.GetChunkCount(); ChunkIndex++)
377           Вызывает ExecutionContext.QueueChunkChecked({ .SourceQuery = this, .Archetype = &ArchetypeData, .EntityRange = FMassArchetypeEntityCollection::FArchetypeEntityRange(ChunkIndex), .ExecuteFunction = &ExecuteFunction, .ChunkCondition = &ChunkCondition, .RequirementMapping = &ArchetypeFragmentMapping[ArchetypeIndex] })
386       Иначе
388         Вызывает UE_TRACE_SCOPED_MASS_QUERY_FOR_EACH_REPORT_ARCHETYPE(ArchetypeData)
390         Вызывает ArchetypeData.ExecuteFunction(ExecutionContext, ExecuteFunction, ArchetypeFragmentMapping[ArchetypeIndex], ChunkCondition)
391         Вызывает ExecutionContext.ClearFragmentViews(*this)
```

<a id="sym-1458962"></a>

## FMassEntityQuery::ForEachEntityChunk

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 398 · function

```
void FMassEntityQuery::ForEachEntityChunk(FMassExecutionContext & ExecutionContext,UE::Mass::FExecutionLimiter & Limiter,const FMassExecuteFunction & ExecuteFunction)
```

AST с фрагментами · строки 398–510

```
400 Вызывает UE_TRACE_SCOPED_MASS_QUERY_FOR_EACH()
402 Вызывает checkf(CachedEntityManager == ExecutionContext.GetSharedEntityManager() && CachedEntityManager.IsValid() , TEXT("FMassEntityQuery needs to be initialized with a valid EntityManager and the execution context has to come from the same manager"))
405 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
406   Вызывает checkf(ExecutionContext.GetExecutionType() == ExpectedContextType && (ExpectedContextType == EMassExecutionContextType::Local || bRegistered) , TEXT("ExecutionContextType mismatch, make sure all the queries run as part of processor execution are registered with some processor with a FMassEntityQuery::RegisterWithProcessor call"))
410 Объявляет — FScopedEntityQueryContext ScopedQueryContext(*this, ExecutionContext);
412 Если (ScopedQueryContext.IsSuccessfullySetUp() == false)
415   Завершает вызов без значения
419 Вызывает checkf(FMassFragmentRequirements::IsEmpty() == false, TEXT("FExecutionLimiter is not supported for use with manually set entity collections."))
420 Вызывает checkf(ExecutionContext.GetEntityCollection().IsEmpty(), TEXT("FExecutionLimiter is not supported for use with manually set entity collections."))
425 Вызывает CacheArchetypes()
428 Вызывает ExecutionContext.ApplyFragmentRequirements(*this)
431 Объявляет — const int32 NumArchetypes = ValidArchetypes.Num();
432 Вызывает checkSlow(OrderedArchetypeIndices.Num() == NumArchetypes)
434 Если (NumArchetypes == 0)
436   Завершает вызов без значения
439 Если (Limiter.ChunkIndex < 0 || Limiter.ArchetypeIndex < 0 || Limiter.ArchetypeIndex >= NumArchetypes)
441   Записывает в Limiter.ArchetypeIndex значение 0
442   Записывает в Limiter.ChunkIndex значение 0
444 Объявляет — const int32 StartingChunkIndex = Limiter.ChunkIndex;
445 Объявляет — const int32 StartingArchetypeIndex = Limiter.ArchetypeIndex;
446 Записывает в Limiter.EntityCountRemaining значение Limiter.EntityLimit
447 Записывает в Limiter.MaxChunkIndex значение TNumericLimits<int32>::Max()
448 Объявляет — bool bLooped = false;
449 Объявляет — bool bDone = false;
451 Тело цикла — do
453   Объявляет — const int32 ArchetypeIndex = OrderedArchetypeIndices[Limiter.ArchetypeIndex];
454   Объявляет — const FMassArchetypeHandle& ArchetypeHandle = ValidArchetypes[ArchetypeIndex];
455   Объявляет — FMassArchetypeData& ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(ArchetypeHandle);
457   Если (bLooped && StartingChunkIndex != 0)
461     Записывает в Limiter.MaxChunkIndex значение StartingChunkIndex
462     Записывает в bDone значение true
465   Если (ExecutionContext.HasChunkQueueFunc())
467     Объявляет — const int32 MaxChunkIndex = FMath::Min(ArchetypeData.GetChunkCount(), Limiter.MaxChunkIndex);
468     Записывает в Limiter.ChunkIndex значение Limiter.ChunkIndex >= MaxChunkIndex ? 0 : FMath::Max(0, Limiter.ChunkIndex)
469     Цикл — for (; Limiter.ChunkIndex < MaxChunkIndex && Limiter.EntityCountRemaining > 0; Limiter.ChunkIndex++)
471       Объявляет — const FMassArchetypeEntityCollection::FArchetypeEntityRange Range = FMassArchetypeEntityCollection::FArchetypeEntityRange(Limiter.ChunkIndex);
472       Обновляет Limiter.EntityCountRemaining операцией -= с ArchetypeData.CalculateRangeLength(Range)
473       Вызывает ExecutionContext.QueueChunkChecked({ .SourceQuery = this, .Archetype = &ArchetypeData, .EntityRange = Range, .ExecuteFunction = &ExecuteFunction, .ChunkCondition = &ChunkCondition, .RequirementMapping = &ArchetypeFragmentMapping[ArchetypeIndex] })
482   Иначе
484     Вызывает UE_TRACE_SCOPED_MASS_QUERY_FOR_EACH_REPORT_ARCHETYPE(ArchetypeData)
486     Вызывает ArchetypeData.ExecuteFunction(ExecutionContext, ExecuteFunction, ArchetypeFragmentMapping[ArchetypeIndex], ChunkCondition, &Limiter)
487     Вызывает ExecutionContext.ClearFragmentViews(*this)
490   Если (Limiter.ChunkIndex >= ArchetypeData.GetChunkCount())
493     Записывает в Limiter.ChunkIndex значение 0
494     Если (++Limiter.ArchetypeIndex >= NumArchetypes)
496       Записывает в Limiter.ArchetypeIndex значение 0
498     Если (Limiter.ArchetypeIndex == StartingArchetypeIndex)
500       Если (StartingChunkIndex == 0)
503         Записывает в bDone значение true
505       Записывает в bLooped значение true
451 Условие продолжения — (Limiter.EntityCountRemaining > 0 && !bDone)
```

<a id="sym-1458963"></a>

## FMassEntityQuery::ParallelForEachEntityChunkInCollection

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 512 · function

```
void FMassEntityQuery::ParallelForEachEntityChunkInCollection(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,FMassExecutionContext & ExecutionContext,const FMassExecuteFunction & ExecuteFunction,const EParallelExecutionFlags Flags)
```

AST · строки 512–528

```
516 Если (UE::Mass::Tweakables::bAllowParallelExecution == false && !EnumHasAnyFlags(Flags, EParallelExecutionFlags::Force))
518   Вызывает ForEachEntityChunkInCollections(EntityCollections, ExecutionContext, ExecuteFunction)
519   Завершает вызов без значения
522 Вызывает ParallelFor(EntityCollections.Num(), [this, &ExecutionContext, &ExecuteFunction, &EntityCollections, Flags](const int32 JobIndex) { FMassExecutionContext LocalExecutionContext = ExecutionContext; LocalExecutionContext.SetEntityCollection(EntityCollections[JobIndex]); ParallelForEachEntityChunk(LocalExecutionContext, ExecuteFunction, Flags); })
```

<a id="sym-1458964"></a>

## FMassEntityQuery::ParallelForEachEntityChunkInCollection::__anon80b4387a0302

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 523 · function

```
FMassEntityQuery::ParallelForEachEntityChunkInCollection::__anon80b4387a0302(const int32 JobIndex)
```

Лямбда AST · строки 523–527

```
522 Захват лямбды — [this, &ExecutionContext, &ExecuteFunction, &EntityCollections, Flags]
524 Объявляет — FMassExecutionContext LocalExecutionContext = ExecutionContext;
525 Вызывает LocalExecutionContext.SetEntityCollection(EntityCollections[JobIndex])
526 Вызывает ParallelForEachEntityChunk(LocalExecutionContext, ExecuteFunction, Flags)
```

<a id="sym-1458965"></a>

## FMassEntityQuery::ParallelForEachEntityChunk

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 530 · function

```
void FMassEntityQuery::ParallelForEachEntityChunk(FMassExecutionContext & ExecutionContext,const FMassExecuteFunction & ExecuteFunction,const EParallelExecutionFlags Flags)
```

AST · строки 530–703

```
533 Если (UE::Mass::Tweakables::bAllowParallelExecution == false && !EnumHasAnyFlags(Flags, EParallelExecutionFlags::Force))
535   Вызывает ForEachEntityChunk(ExecutionContext, ExecuteFunction)
536   Завершает вызов без значения
538 Иначе
538   Если (IsGrouping())
540     Вызывает UE_VLOG_UELOG(CachedEntityManager->GetOwner(), LogMass, Warning, TEXT("Calling %hs is not supported for grouping queries yet. Calling regular ForEachEntityChunk instead."), __FUNCTION__)
541     Вызывает ForEachEntityChunk(ExecutionContext, ExecuteFunction)
542     Завершает вызов без значения
545 Вызывает checkf(CachedEntityManager == ExecutionContext.GetSharedEntityManager() && CachedEntityManager.IsValid() , TEXT("FMassEntityQuery needs to be initialized with a valid EntityManager and the execution context has to come from the same manager"))
548 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
549   Вызывает checkf(ExecutionContext.GetExecutionType() == ExpectedContextType && (ExpectedContextType == EMassExecutionContextType::Local || bRegistered) , TEXT("ExecutionContextType mismatch, make sure all the queries run as part of processor execution are registered with some processor with a FMassEntityQuery::RegisterWithProcessor call"))
553 Объявляет — FScopedEntityQueryContext ScopedQueryContext(*this, ExecutionContext);
555 Если (ScopedQueryContext.IsSuccessfullySetUp() == false)
558   Завершает вызов без значения
561 Операция — struct FChunkJob { FMassArchetypeData& Archetype; const int32 ArchetypeIndex; const FMassArchetypeEntityCollection::FArchetypeEntityRange EntityRange; }
567 Объявляет — TArray<FChunkJob> Jobs;
569 Если (FMassFragmentRequirements::IsEmpty())
571   Если (ensureMsgf(ExecutionContext.GetEntityCollection().IsEmpty() == false, TEXT("Using empty queries is only supported in combination with Entity Collections that explicitly indicate entities to process")))
573     Объявляет — const FMassArchetypeHandle& ArchetypeHandle = ExecutionContext.GetEntityCollection().GetArchetype();
574     Объявляет — FMassArchetypeData& ArchetypeRef = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(ArchetypeHandle);
575     Перебор — for (const FMassArchetypeEntityCollection::FArchetypeEntityRange& EntityRange : ExecutionContext.GetEntityCollection().GetRanges())
577       Вызывает Jobs.Add({ ArchetypeRef, INDEX_NONE, EntityRange })
581 Иначе
587   Вызывает CacheArchetypes()
590   Если (ExecutionContext.GetEntityCollection().IsEmpty() == false)
592     Объявляет — const FMassArchetypeHandle& ArchetypeHandle = ExecutionContext.GetEntityCollection().GetArchetype();
593     Объявляет — const int32 ArchetypeIndex = ValidArchetypes.Find(ArchetypeHandle);
596     Если (ArchetypeIndex == INDEX_NONE)
598       Вызывает UE_VLOG_UELOG(CachedEntityManager->GetOwner(), LogMass, Verbose, TEXT("Attempted to execute FMassEntityQuery with an incompatible Archetype: %s. Note that this is fine for observers.") , *FMassDebugger::GetArchetypeRequirementCompatibilityDescription(*this, ExecutionContext.GetEntityCollection().GetArchetype()))
601       Завершает вызов без значения
604     Вызывает ExecutionContext.ApplyFragmentRequirements(*this)
606     Объявляет — FMassArchetypeData& ArchetypeRef = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(ArchetypeHandle);
607     Перебор — for (const FMassArchetypeEntityCollection::FArchetypeEntityRange& EntityRange : ExecutionContext.GetEntityCollection().GetRanges())
609       Вызывает Jobs.Add({ ArchetypeRef, ArchetypeIndex, EntityRange })
612   Иначе
614     Вызывает ExecutionContext.ApplyFragmentRequirements(*this)
615     Цикл — for (int ArchetypeIndex = 0; ArchetypeIndex < ValidArchetypes.Num(); ++ArchetypeIndex)
617       Объявляет — FMassArchetypeHandle& ArchetypeHandle = ValidArchetypes[ArchetypeIndex];
618       Объявляет — FMassArchetypeData& ArchetypeRef = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(ArchetypeHandle);
619       Объявляет — const FMassArchetypeEntityCollection AsEntityCollection(ArchetypeHandle);
620       Перебор — for (const FMassArchetypeEntityCollection::FArchetypeEntityRange& EntityRange : AsEntityCollection.GetRanges())
622         Вызывает Jobs.Add({ ArchetypeRef, ArchetypeIndex, EntityRange })
628 Если (Jobs.Num())
630   Объявляет — const EParallelForFlags ParallelForFlags = EnumHasAnyFlags(Flags, EParallelExecutionFlags::AutoBalance) ? EParallelForFlags::Unbalanced : EParallelForFlags::None;
633   Если (ExecutionContext.HasChunkQueueFunc())
635     Перебор — for (FChunkJob& Job : Jobs)
637       Объявляет — const FMassQueryRequirementIndicesMapping* RequirementMapping = Job.ArchetypeIndex != INDEX_NONE ? &ArchetypeFragmentMapping[Job.ArchetypeIndex] : nullptr;
638       Вызывает ExecutionContext.QueueChunkChecked({ .SourceQuery = this, .Archetype = &Job.Archetype, .EntityRange = Job.EntityRange, .ExecuteFunction = &ExecuteFunction, .ChunkCondition = &ChunkCondition, .RequirementMapping = RequirementMapping, .bParallelExecution = true})
648   Иначе
648     Если (bAllowParallelCommands)
650       Операция — struct FTaskContext { FTaskContext() = default; TSharedPtr<FMassCommandBuffer> GetCommandBuffer() { if (!CommandBuffer) { // lazily creating the command buffer to ensure we create it in the same thread it's going to be used in CommandBuffer = MakeShared<FMassCommandBuffer>(); } else { // force-updating the thread ID because ParallelFor can move workers between threads. CommandBuffer->ForceUpdateCurrentThreadID(); } return CommandBuffer; } private: TSharedPtr<FMassCommandBuffer> CommandBuffer; }
672       Объявляет — TArray<FTaskContext> TaskContext;
674       Вызывает ParallelForWithTaskContext(TaskContext, Jobs.Num(), [this, &ExecutionContext, &ExecuteFunction, &Jobs](FTaskContext& TaskContext, const int32 JobIndex) { FMassExecutionContext LocalExecutionContext(ExecutionContext, *this, TaskContext.GetCommandBuffer()); Jobs[JobIndex].Archetype.ExecutionFunctionForChunk(LocalExecutionContext, ExecuteFunction , Jobs[JobIndex].ArchetypeIndex != INDEX_NONE ? ArchetypeFragmentMapping[Jobs[JobIndex].ArchetypeIndex] : FMassQueryRequirementIndicesMapping() , Jobs[JobIndex].EntityRange , ChunkCondition); LocalExecutionContext.PopQuery(*this); }, ParallelForFlags)
685       Перебор — for (FTaskContext& CommandContext : TaskContext)
687         Вызывает ExecutionContext.Defer().MoveAppend(*CommandContext.GetCommandBuffer())
690     Иначе
692       Вызывает ParallelFor(Jobs.Num(), [this, &ExecutionContext, &ExecuteFunction, &Jobs](const int32 JobIndex) { FMassExecutionContext LocalExecutionContext(ExecutionContext, *this); Jobs[JobIndex].Archetype.ExecutionFunctionForChunk(LocalExecutionContext, ExecuteFunction , Jobs[JobIndex].ArchetypeIndex != INDEX_NONE ? ArchetypeFragmentMapping[Jobs[JobIndex].ArchetypeIndex] : FMassQueryRequirementIndicesMapping() , Jobs[JobIndex].EntityRange , ChunkCondition); LocalExecutionContext.PopQuery(*this); }, ParallelForFlags)
```

<a id="sym-1458966"></a>

## FMassEntityQuery::ParallelForEachEntityChunk::FTaskContext::FTaskContext

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 652 · prototype

```
FMassEntityQuery::ParallelForEachEntityChunk::FTaskContext::FTaskContext()
```

Явное объявление · строки 652–652

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1458967"></a>

## FMassEntityQuery::ParallelForEachEntityChunk::FTaskContext::GetCommandBuffer

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 654 · function

```
TSharedPtr<FMassCommandBuffer> FMassEntityQuery::ParallelForEachEntityChunk::FTaskContext::GetCommandBuffer()
```

AST · строки 654–667

```
656 Если (!CommandBuffer)
659   Записывает в CommandBuffer значение MakeShared<FMassCommandBuffer>()
661 Иначе
664   Вызывает CommandBuffer->ForceUpdateCurrentThreadID()
666 Возвращает CommandBuffer
```

<a id="sym-1458968"></a>

## FMassEntityQuery::ParallelForEachEntityChunk::__anon80b4387a0402

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 675 · function

```
FMassEntityQuery::ParallelForEachEntityChunk::__anon80b4387a0402(FTaskContext& TaskContext, const int32 JobIndex)
```

Лямбда AST · строки 675–682

```
674 Захват лямбды — [this, &ExecutionContext, &ExecuteFunction, &Jobs]
676 Объявляет — FMassExecutionContext LocalExecutionContext(ExecutionContext, *this, TaskContext.GetCommandBuffer());
677 Вызывает Jobs[JobIndex].Archetype.ExecutionFunctionForChunk(LocalExecutionContext, ExecuteFunction , Jobs[JobIndex].ArchetypeIndex != INDEX_NONE ? ArchetypeFragmentMapping[Jobs[JobIndex].ArchetypeIndex] : FMassQueryRequirementIndicesMapping() , Jobs[JobIndex].EntityRange , ChunkCondition)
681 Вызывает LocalExecutionContext.PopQuery(*this)
```

<a id="sym-1458969"></a>

## FMassEntityQuery::ParallelForEachEntityChunk::__anon80b4387a0502

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 693 · function

```
FMassEntityQuery::ParallelForEachEntityChunk::__anon80b4387a0502(const int32 JobIndex)
```

Лямбда AST · строки 693–700

```
692 Захват лямбды — [this, &ExecutionContext, &ExecuteFunction, &Jobs]
694 Объявляет — FMassExecutionContext LocalExecutionContext(ExecutionContext, *this);
695 Вызывает Jobs[JobIndex].Archetype.ExecutionFunctionForChunk(LocalExecutionContext, ExecuteFunction , Jobs[JobIndex].ArchetypeIndex != INDEX_NONE ? ArchetypeFragmentMapping[Jobs[JobIndex].ArchetypeIndex] : FMassQueryRequirementIndicesMapping() , Jobs[JobIndex].EntityRange , ChunkCondition)
699 Вызывает LocalExecutionContext.PopQuery(*this)
```

<a id="sym-1458970"></a>

## FMassEntityQuery::CalculateArchetypeEntityOrderHash

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 705 · function

```
uint64 FMassEntityQuery::CalculateArchetypeEntityOrderHash()
```

AST · строки 705–711

```
707 Возвращает CalculateArchetypeHash_Internal([](const FMassArchetypeData* ArchetypeData) { return ArchetypeData->GetEntityOrderVersion(); })
```

<a id="sym-1458971"></a>

## FMassEntityQuery::CalculateArchetypeEntityOrderHash::__anon80b4387a0602

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 708 · function

```
FMassEntityQuery::CalculateArchetypeEntityOrderHash::__anon80b4387a0602(const FMassArchetypeData* ArchetypeData)
```

Лямбда AST · строки 708–710

```
707 Захват лямбды — []
709 Возвращает ArchetypeData->GetEntityOrderVersion()
```

<a id="sym-1458972"></a>

## FMassEntityQuery::CalculateArchetypeVersionHash

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 713 · function

```
uint64 FMassEntityQuery::CalculateArchetypeVersionHash()
```

AST · строки 713–719

```
715 Возвращает CalculateArchetypeHash_Internal([](const FMassArchetypeData* ArchetypeData) { return ArchetypeData->GetArchetypeVersion(); })
```

<a id="sym-1458973"></a>

## FMassEntityQuery::CalculateArchetypeVersionHash::__anon80b4387a0702

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 716 · function

```
FMassEntityQuery::CalculateArchetypeVersionHash::__anon80b4387a0702(const FMassArchetypeData* ArchetypeData)
```

Лямбда AST · строки 716–718

```
715 Захват лямбды — []
717 Возвращает ArchetypeData->GetArchetypeVersion()
```

<a id="sym-1458974"></a>

## FMassEntityQuery::GetNumMatchingEntities

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 721 · function

```
int32 FMassEntityQuery::GetNumMatchingEntities()
```

AST · строки 721–733

```
723 Вызывает CacheArchetypes()
724 Объявляет — int32 TotalEntities = 0;
725 Перебор — for (FMassArchetypeHandle& ArchetypeHandle : ValidArchetypes)
727   Если (const FMassArchetypeData* Archetype = FMassArchetypeHelper::ArchetypeDataFromHandle(ArchetypeHandle))
729     Обновляет TotalEntities операцией += с Archetype->GetNumEntities()
732 Возвращает TotalEntities
```

<a id="sym-1458975"></a>

## FMassEntityQuery::GetNumMatchingEntities

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 735 · function

```
int32 FMassEntityQuery::GetNumMatchingEntities(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections)
```

AST · строки 735–749

```
737 Объявляет — int32 TotalEntities = 0;
738 Перебор — for (const FMassArchetypeEntityCollection& EntityCollection : EntityCollections)
740   Если (DoesArchetypeMatchRequirements(EntityCollection.GetArchetype()))
742     Перебор — for (const FMassArchetypeEntityCollection::FArchetypeEntityRange& EntityRange : EntityCollection.GetRanges())
744       Обновляет TotalEntities операцией += с EntityRange.Length
748 Возвращает TotalEntities
```

<a id="sym-1458976"></a>

## FMassEntityQuery::HasMatchingEntities

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 751 · function

```
bool FMassEntityQuery::HasMatchingEntities()
```

AST · строки 751–764

```
753 Вызывает CacheArchetypes()
755 Перебор — for (FMassArchetypeHandle& ArchetypeHandle : ValidArchetypes)
757   Объявляет — const FMassArchetypeData* Archetype = FMassArchetypeHelper::ArchetypeDataFromHandle(ArchetypeHandle);
758   Если (Archetype && Archetype->GetNumEntities() > 0)
760     Возвращает true
763 Возвращает false
```

<a id="sym-1458977"></a>

## FMassEntityQuery::CreateMatchingEntitiesCollection

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 766 · function

```
TArray<FMassArchetypeEntityCollection> FMassEntityQuery::CreateMatchingEntitiesCollection()
```

AST · строки 766–778

```
768 Объявляет — TArray<FMassArchetypeEntityCollection> Collections;
769 Вызывает CacheArchetypes()
771 Вызывает Collections.Reserve(ValidArchetypes.Num())
772 Перебор — for (FMassArchetypeHandle& ArchetypeHandle : ValidArchetypes)
774   Вызывает Collections.Emplace(ArchetypeHandle)
777 Возвращает Collections
```

<a id="sym-1458978"></a>

## FMassEntityQuery::GetMatchingEntityHandles

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 780 · function

```
TArray<FMassEntityHandle> FMassEntityQuery::GetMatchingEntityHandles()
```

AST · строки 780–792

```
782 Объявляет — TArray<FMassEntityHandle> Handles;
783 Вызывает CacheArchetypes()
785 Перебор — for (FMassArchetypeHandle& ArchetypeHandle : ValidArchetypes)
787   Объявляет — FMassArchetypeData& ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(ArchetypeHandle);
788   Вызывает ArchetypeData.ExportEntityHandles(Handles)
791 Возвращает Handles
```

<a id="sym-1458979"></a>

## FMassEntityQuery::GroupBy

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 794 · function

```
void FMassEntityQuery::GroupBy(UE::Mass::FArchetypeGroupType GroupType)
```

AST · строки 794–800

```
796 Вызывает GroupBy(GroupType, [](const UE::Mass::FArchetypeGroupID A, const UE::Mass::FArchetypeGroupID B) { return A < B; })
```

<a id="sym-1458980"></a>

## FMassEntityQuery::GroupBy::__anon80b4387a0802

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 797 · function

```
FMassEntityQuery::GroupBy::__anon80b4387a0802(const UE::Mass::FArchetypeGroupID A, const UE::Mass::FArchetypeGroupID B)
```

Лямбда AST · строки 797–799

```
796 Захват лямбды — []
798 Возвращает A < B
```

<a id="sym-1458981"></a>

## FMassEntityQuery::GroupBy

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 802 · function

```
void FMassEntityQuery::GroupBy(UE::Mass::FArchetypeGroupType GroupType,const TFunction<bool (const UE::Mass::FArchetypeGroupID,const UE::Mass::FArchetypeGroupID)> & Predicate)
```

AST · строки 802–806

```
804 Вызывает GroupSortingSteps.Emplace(GroupType, Predicate)
805 Вызывает IncrementChangeCounter()
```

<a id="sym-1458982"></a>

## FMassEntityQuery::ResetGrouping

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 808 · function

```
void FMassEntityQuery::ResetGrouping()
```

AST · строки 808–812

```
810 Вызывает GroupSortingSteps.Reset()
811 Вызывает IncrementChangeCounter()
```

<a id="sym-1458983"></a>

## FMassEntityQuery::BuildOrderedArchetypeIndices

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 814 · function

```
void FMassEntityQuery::BuildOrderedArchetypeIndices(const int32 FirstNewArchetypeIndex)
```

AST · строки 814–821

```
816 Вызывает OrderedArchetypeIndices.SetNumUninitialized(ValidArchetypes.Num())
817 Цикл — for (int32 ArchetypeIndex = FirstNewArchetypeIndex; ArchetypeIndex < ValidArchetypes.Num(); ++ArchetypeIndex)
819   Записывает в OrderedArchetypeIndices[ArchetypeIndex] значение ArchetypeIndex
```

<a id="sym-1458984"></a>

## FMassEntityQuery::CalculateArchetypeHash_Internal

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 823 · function

```
uint64 FMassEntityQuery::CalculateArchetypeHash_Internal(TFunctionRef<uint32 (const FMassArchetypeData *)> HashValueGetter)
```

AST · строки 823–842

```
825 Вызывает CacheArchetypes()
828 Объявляет — uint64 Hash = 0;
829 Перебор — for (const FMassArchetypeHandle& ArchetypeHandle : ValidArchetypes)
831   Если (const FMassArchetypeData* Archetype = FMassArchetypeHelper::ArchetypeDataFromHandle(ArchetypeHandle))
833     Объявляет — int32 HashValue = HashValueGetter(Archetype);
835     Обновляет Hash операцией += с FXxHash64::HashBuffer(&HashValue, sizeof(int32)).Hash
839 Объявляет — int32 ArchetypeCount = ValidArchetypes.Num();
840 Обновляет Hash операцией += с FXxHash64::HashBuffer(&ArchetypeCount, sizeof(int32)).Hash
841 Возвращает Hash
```

<a id="sym-1458985"></a>

## FMassEntityQuery::SortArchetypes

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 844 · function

```
void FMassEntityQuery::SortArchetypes(const int32 FirstNewArchetypeIndex)
```

AST · строки 844–923

```
846 Если (GroupSortingSteps.Num() == 0)
848   Вызывает BuildOrderedArchetypeIndices(FirstNewArchetypeIndex)
849   Завершает вызов без значения
852 Вызывает check(CachedEntityManager)
855 Вызывает CachedGroupIDs.SetNum(ValidArchetypes.Num())
856 Вызывает OrderedArchetypeIndices.SetNumUninitialized(ValidArchetypes.Num())
858 Цикл — for (int32 NewArchetypeIndex = FirstNewArchetypeIndex; NewArchetypeIndex < ValidArchetypes.Num(); ++NewArchetypeIndex)
860   Записывает в OrderedArchetypeIndices[NewArchetypeIndex] значение NewArchetypeIndex
862   Объявляет — TArray<UE::Mass::FArchetypeGroupID>& ArchetypeGroupIDs = CachedGroupIDs[NewArchetypeIndex];
863   Вызывает ArchetypeGroupIDs.Reserve(GroupSortingSteps.Num())
865   Объявляет — const UE::Mass::FArchetypeGroups& ArchetypeGroups = CachedEntityManager->GetGroupsForArchetype(ValidArchetypes[NewArchetypeIndex]);
867   Перебор — for (const FArchetypeGroupingStep& Step : GroupSortingSteps)
871     Вызывает ArchetypeGroupIDs.Add(ArchetypeGroups.GetID(Step.GroupType))
875 Объявляет — TConstArrayView<TArray<UE::Mass::FArchetypeGroupID>> GroupIDs = MakeConstArrayView(CachedGroupIDs);
876 Объявляет — TArray<TTuple<int32, int32>> Ranges;
877 Вызывает Ranges.Add({0, OrderedArchetypeIndices.Num()})
878 Объявляет — int32 MaxRangeSize = OrderedArchetypeIndices.Num();
879 Объявляет — int32 Step = 0;
880 Объявляет — int32 RangesProcessed = 0;
882 Цикл с условием — while (Step < GroupSortingSteps.Num() && MaxRangeSize > 1)
884   Объявляет — const bool bLastIteration = (Step == GroupSortingSteps.Num() - 1);
885   Объявляет — const int32 RangesThisIteration = Ranges.Num();
886   Записывает в MaxRangeSize значение 0
887   Цикл — for (; RangesProcessed < RangesThisIteration; ++RangesProcessed)
889     Объявляет — const TTuple<int32, int32> Range = Ranges[RangesProcessed];
890     Объявляет — const int32 RangeLength = Range.Get<1>() - Range.Get<0>();
891     Вызывает MakeArrayView(&OrderedArchetypeIndices[Range.Get<0>()], RangeLength) .Sort([Step, &GroupIDs, Sorter = GroupSortingSteps[Step].Predicate](const int32 A, const int32 B) { return Sorter(GroupIDs[A][Step], GroupIDs[B][Step]); })
898     Если (bLastIteration == false)
900       Объявляет — int32 SubRangeStart = Range.Get<0>();
901       Объявляет — UE::Mass::FArchetypeGroupID PrevValue = GroupIDs[OrderedArchetypeIndices[SubRangeStart]][Step];
902       Цикл — for (int32 Index = SubRangeStart + 1; Index < Range.Get<1>(); ++Index)
904         Объявляет — const UE::Mass::FArchetypeGroupID NewValue = GroupIDs[OrderedArchetypeIndices[Index]][Step];
905         Если (NewValue != PrevValue)
907           Записывает в PrevValue значение NewValue
908           Вызывает Ranges.Push({SubRangeStart, Index})
909           Записывает в MaxRangeSize значение FMath::Max(MaxRangeSize, Index - SubRangeStart)
910           Записывает в SubRangeStart значение Index
916       Вызывает Ranges.Push({SubRangeStart, Range.Get<1>()})
920   Вызывает check(MaxRangeSize >= 1 || bLastIteration)
921   Операция — ++Step
922 Операция — ;
```

<a id="sym-1458986"></a>

## FMassEntityQuery::SortArchetypes::__anon80b4387a0902

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 893 · function

```
FMassEntityQuery::SortArchetypes::__anon80b4387a0902(const int32 A, const int32 B)
```

Лямбда AST · строки 893–895

```
892 Захват лямбды — [Step, &GroupIDs, Sorter = GroupSortingSteps[Step].Predicate]
894 Возвращает Sorter(GroupIDs[A][Step], GroupIDs[B][Step])
```

<a id="sym-1458987"></a>

## FMassEntityQuery::GetRequirementsMappingForArchetype

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 925 · function

```
const FMassQueryRequirementIndicesMapping & FMassEntityQuery::GetRequirementsMappingForArchetype(const FMassArchetypeHandle ArchetypeHandle) const
```

Границы Ctags · строки 925–931

```
927 Объявляет — static const FMassQueryRequirementIndicesMapping FallbackEmptyMapping;
928 Вызывает checkf(HasIncrementalChanges() == false, TEXT("Fetching cached fragments mapping while the query's cached data is out of sync!"))
929 Объявляет — const int32 ArchetypeIndex = ValidArchetypes.Find(ArchetypeHandle);
930 Возвращает ArchetypeIndex != INDEX_NONE ? ArchetypeFragmentMapping[ArchetypeIndex] : FallbackEmptyMapping
```

<a id="sym-1458988"></a>

## FMassEntityQuery::ExportRequirements

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 933 · function

```
void FMassEntityQuery::ExportRequirements(FMassExecutionRequirements & OutRequirements) const
```

AST · строки 933–938

```
935 Вызывает FMassSubsystemRequirements::ExportRequirements(OutRequirements)
936 Вызывает FMassFragmentRequirements::ExportRequirements(OutRequirements)
937 Вызывает EntityCreationRequirements.ExportRequirements(OutRequirements)
```

<a id="sym-1458989"></a>

## FMassEntityQuery::DebugEnableEntityOwnerLogging

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 940 · function

```
void FMassEntityQuery::DebugEnableEntityOwnerLogging()
```

AST · строки 940–948

```
942 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
943   Если (RequiredOptionalFragments.Contains<FMassDebugLogFragment>() == false)
945     Вызывает AddRequirement<FMassDebugLogFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
```

<a id="sym-1458990"></a>

## FMassEntityQuery::FMassEntityQuery

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 954 · function

```
FMassEntityQuery::FMassEntityQuery(std::initializer_list<UScriptStruct * >)
```

AST · строки 954–957

```
955 Инициализирует — : FMassEntityQuery()
956 Пустое тело функции.
```

<a id="sym-1458991"></a>

## FMassEntityQuery::FMassEntityQuery

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 960 · function

```
FMassEntityQuery::FMassEntityQuery(TConstArrayView<const UScriptStruct * >)
```

AST · строки 960–963

```
961 Инициализирует — : FMassEntityQuery()
962 Пустое тело функции.
```

<a id="sym-1458992"></a>

## FMassEntityQuery::ForEachEntityChunk

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 966 · function

```
void FMassEntityQuery::ForEachEntityChunk(FMassEntityManager &,FMassExecutionContext & ExecutionContext,const FMassExecuteFunction & ExecuteFunction)
```

Передаёт управление ForEachEntityChunk с аргументами ExecutionContext, ExecuteFunction. Сам вызов записан как отдельная инструкция.

AST · строки 966–969

```
968 Вызывает ForEachEntityChunk(ExecutionContext, ExecuteFunction)
```

<a id="sym-1458993"></a>

## FMassEntityQuery::ForEachEntityChunk

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 972 · function

```
void FMassEntityQuery::ForEachEntityChunk(const FMassArchetypeEntityCollection & EntityCollection,FMassEntityManager &,FMassExecutionContext & ExecutionContext,const FMassExecuteFunction & ExecuteFunction)
```

Передаёт управление ForEachEntityChunk с аргументами EntityCollection, ExecutionContext, ExecuteFunction. Сам вызов записан как отдельная инструкция.

AST · строки 972–976

```
975 Вызывает ForEachEntityChunk(EntityCollection, ExecutionContext, ExecuteFunction)
```

<a id="sym-1458994"></a>

## FMassEntityQuery::ParallelForEachEntityChunk

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 979 · function

```
void FMassEntityQuery::ParallelForEachEntityChunk(FMassEntityManager &,FMassExecutionContext & ExecutionContext,const FMassExecuteFunction & ExecuteFunction,const EParallelForMode ParallelMode)
```

AST · строки 979–986

```
982 Объявляет — const EParallelExecutionFlags Flags = EnumHasAnyFlags(ParallelMode, ForceParallelExecution) ? EParallelExecutionFlags::Force : EParallelExecutionFlags::Default;
985 Вызывает ParallelForEachEntityChunk(ExecutionContext, ExecuteFunction, Flags)
```

<a id="sym-1458995"></a>

## FMassEntityQuery::ForEachEntityChunkInCollections

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 989 · function

```
void FMassEntityQuery::ForEachEntityChunkInCollections(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,FMassEntityManager &,FMassExecutionContext & ExecutionContext,const FMassExecuteFunction & ExecuteFunction)
```

Передаёт управление ForEachEntityChunkInCollections с аргументами EntityCollections, ExecutionContext, ExecuteFunction. Сам вызов записан как отдельная инструкция.

AST · строки 989–993

```
992 Вызывает ForEachEntityChunkInCollections(EntityCollections, ExecutionContext, ExecuteFunction)
```

<a id="sym-1458996"></a>

## FMassEntityQuery::ParallelForEachEntityChunkInCollection

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 996 · function

```
void FMassEntityQuery::ParallelForEachEntityChunkInCollection(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,FMassEntityManager &,FMassExecutionContext & ExecutionContext,const FMassExecuteFunction & ExecuteFunction,const EParallelForMode ParallelMode)
```

AST · строки 996–1004

```
1000 Объявляет — const EParallelExecutionFlags Flags = EnumHasAnyFlags(ParallelMode, ForceParallelExecution) ? EParallelExecutionFlags::Force : EParallelExecutionFlags::Default;
1003 Вызывает ParallelForEachEntityChunkInCollection(EntityCollections, ExecutionContext, ExecuteFunction, Flags)
```

<a id="sym-1458997"></a>

## FMassEntityQuery::CacheArchetypes

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 1007 · function

```
void FMassEntityQuery::CacheArchetypes(const FMassEntityManager &)
```

Передаёт управление CacheArchetypes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1007–1010

```
1009 Вызывает CacheArchetypes()
```

<a id="sym-1458998"></a>

## FMassEntityQuery::GetNumMatchingEntities

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 1013 · function

```
int32 FMassEntityQuery::GetNumMatchingEntities(FMassEntityManager &)
```

Возвращает результат GetNumMatchingEntities без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1013–1016

```
1015 Возвращает GetNumMatchingEntities()
```

<a id="sym-1458999"></a>

## FMassEntityQuery::HasMatchingEntities

Source/Runtime/MassEntity/Private/MassEntityQuery.cpp, строка 1019 · function

```
bool FMassEntityQuery::HasMatchingEntities(FMassEntityManager &)
```

Возвращает результат HasMatchingEntities без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1019–1022

```
1021 Возвращает HasMatchingEntities()
```

<a id="sym-1459000"></a>

## UE::Mass::FRelationTypeTraits::FRelationTypeTraits

Source/Runtime/MassEntity/Private/MassEntityRelations.cpp, строка 14 · function

```
UE::Mass::FRelationTypeTraits::FRelationTypeTraits(const TNotNull<const UScriptStruct * > InRelationTagType)
```

AST · строки 14–24

```
15 Инициализирует — : RelationTagType(InRelationTagType) , RelationFragmentType(FMassRelationFragment::StaticStruct())
20 Записывает в RelationEntityDestructionObserverClass значение UMassRelationEntityDestruction::StaticClass()
22 Записывает в SubjectEntityDestructionObserverClass значение ObjectEntityDestructionObserverClass = UMassRelationRoleDestruction::StaticClass()
```

