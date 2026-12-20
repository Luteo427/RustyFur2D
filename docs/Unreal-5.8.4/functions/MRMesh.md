# MRMesh

[Все модули](README.md)

## `` MRMeshComponent:Clear ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Mesh Reconstruction.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MRMesh.MRMeshComponent:Clear ``

## `` MRMeshComponent:ForceNavMeshUpdate ``

Принудительный запуск генерации навигационной сетки с использованием данных текущей коллизии.  Функция будет запущена даже если данные коллизии не были обновлены! Рекомендуется использовать RequestNavMeshUpdate, если только не выполняются изменения настроек навигационной сетки или аналогичные действия.

Результат — `` void ``.

Категория — Mesh Reconstruction.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MRMesh.MRMeshComponent:ForceNavMeshUpdate ``

## `` MRMeshComponent:GetEnableMeshOcclusion ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Mesh Reconstruction.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MRMesh.MRMeshComponent:GetEnableMeshOcclusion ``

## `` MRMeshComponent:GetUseWireframe ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Mesh Reconstruction.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MRMesh.MRMeshComponent:GetUseWireframe ``

## `` MRMeshComponent:GetWireframeColor ``

В метаданных движка назначение этой функции не описано.

Результат — `` FLinearColor ``.

Категория — Mesh Reconstruction.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/MRMesh.MRMeshComponent:GetWireframeColor ``

## `` MRMeshComponent:IsConnected ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Mesh Reconstruction.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MRMesh.MRMeshComponent:IsConnected ``

## `` MRMeshComponent:RequestNavMeshUpdate ``

Создаёт навигационную сетку, если данные столкновения изменились с момента последнего создания навигационной сетки.

Результат — `` void ``.

Категория — Mesh Reconstruction.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MRMesh.MRMeshComponent:RequestNavMeshUpdate ``

## `` MRMeshComponent:SetEnableMeshOcclusion ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Mesh Reconstruction.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bEnable `` | `` bool `` | — | — |

`` /Script/MRMesh.MRMeshComponent:SetEnableMeshOcclusion ``

## `` MRMeshComponent:SetUseWireframe ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Mesh Reconstruction.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bUseWireframe `` | `` bool `` | — | — |

`` /Script/MRMesh.MRMeshComponent:SetUseWireframe ``

## `` MRMeshComponent:SetWireframeColor ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Mesh Reconstruction.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InColor `` | `` FLinearColor `` | out, reference, const | — |

`` /Script/MRMesh.MRMeshComponent:SetWireframeColor ``

## `` MRMeshComponent:SetWireframeMaterial ``

Задать материал каркаса.

Результат — `` void ``.

Категория — Mesh Reconstruction.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMaterial `` | `` UMaterialInterface* `` | — | — |

`` /Script/MRMesh.MRMeshComponent:SetWireframeMaterial ``

## `` MeshReconstructorBase:ConnectMRMesh ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UMRMeshComponent* `` | — | — |

`` /Script/MRMesh.MeshReconstructorBase:ConnectMRMesh ``

## `` MeshReconstructorBase:DisconnectMRMesh ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — RequiredAPI, Native, Public.

`` /Script/MRMesh.MeshReconstructorBase:DisconnectMRMesh ``

## `` MeshReconstructorBase:IsReconstructionPaused ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Mesh Reconstruction.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MRMesh.MeshReconstructorBase:IsReconstructionPaused ``

## `` MeshReconstructorBase:IsReconstructionStarted ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Mesh Reconstruction.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MRMesh.MeshReconstructorBase:IsReconstructionStarted ``

## `` MeshReconstructorBase:PauseReconstruction ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Mesh Reconstruction.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MRMesh.MeshReconstructorBase:PauseReconstruction ``

## `` MeshReconstructorBase:StartReconstruction ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Mesh Reconstruction.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MRMesh.MeshReconstructorBase:StartReconstruction ``

## `` MeshReconstructorBase:StopReconstruction ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Mesh Reconstruction.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MRMesh.MeshReconstructorBase:StopReconstruction ``

## `` MockDataMeshTrackerComponent:ConnectMRMesh ``

Задаёт компонент процедурной сетки, который будет хранить и отображать результаты для сетки среды.
@param InMRMeshPtr Компонент процедурной сетки для хранения результата запроса.

Результат — `` void ``.

Категория — Mesh Reconstruction.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMRMeshPtr `` | `` UMRMeshComponent* `` | — | — |

`` /Script/MRMesh.MockDataMeshTrackerComponent:ConnectMRMesh ``

## `` MockDataMeshTrackerComponent:DisconnectMRMesh ``

Отвязывает текущий компонент процедурной сетки от системы отслеживания сеток.
@param InMRMeshPtr Компонент процедурной сетки для отвязки от системы отслеживания сеток.

Результат — `` void ``.

Категория — Mesh Reconstruction.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMRMeshPtr `` | `` UMRMeshComponent* `` | — | — |

`` /Script/MRMesh.MockDataMeshTrackerComponent:DisconnectMRMesh ``

## `` MockDataMeshTrackerComponent:OnMockDataMeshTrackerUpdated__DelegateSignature ``

Delegate used by OnMeshUpdated().
@param Index The index of the mesh section in the ProceduralMeshComponent that was updated.
@param Vertices List of all vertices in the updated mesh section.
@param Triangles List of all triangles in the updated mesh section.
@param Normals List of the normals of all triangles in the updated mesh section.
@param Confidence List of the confidence values per vertex in the updated mesh section. This can be used to determine if the user needs to scan more.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Index `` | `` int32 `` | — | — |
| `` Vertices `` | `` TArray<FVector> `` | out, reference, const | — |
| `` Triangles `` | `` TArray<int32> `` | out, reference, const | — |
| `` Normals `` | `` TArray<FVector> `` | out, reference, const | — |
| `` Confidence `` | `` TArray<float> `` | out, reference, const | — |

`` /Script/MRMesh.MockDataMeshTrackerComponent:OnMockDataMeshTrackerUpdated__DelegateSignature ``

