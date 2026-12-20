# FractureEditor

[Все модули](README.md)

## `` FractureAutoUVSettings:AddUVChannel ``

Добавить канал UV-развёртки для группы геометрических объектов

Результат — `` void ``.

Категория — UVChannel.

Флаги — Final, Native, Public.

`` /Script/FractureEditor.FractureAutoUVSettings:AddUVChannel ``

## `` FractureAutoUVSettings:BakeTexture ``

Запекание новой текстуры с выбранными атрибутами, в соответствии с текущей компоновкой UV-развёртки

Результат — `` void ``.

Категория — Operations.

Флаги — Final, Native, Public.

`` /Script/FractureEditor.FractureAutoUVSettings:BakeTexture ``

## `` FractureAutoUVSettings:BoxProjectUVs ``

Немедленно выполнить проекцию на при плоскости для обновления внутренних UV-развёрток выбранной группы геометрических объектов

Результат — `` void ``.

Категория — Unwrap.

Флаги — Final, Native, Public.

`` /Script/FractureEditor.FractureAutoUVSettings:BoxProjectUVs ``

## `` FractureAutoUVSettings:DeleteUVChannel ``

Удалить последний канал UV-развёртки из группы геометрических объектов

Результат — `` void ``.

Категория — UVChannel.

Флаги — Final, Native, Public.

`` /Script/FractureEditor.FractureAutoUVSettings:DeleteUVChannel ``

## `` FractureAutoUVSettings:DisableBoneColors ``

Отключить "Показать цвета костей" для выбранных компонентов сборника геометрии, с тем чтобы текстура была видимой. Эту настройку также можно переключить напрямую на самом компоненте

Результат — `` void ``.

Категория — Operations.

Флаги — Final, Native, Public.

`` /Script/FractureEditor.FractureAutoUVSettings:DisableBoneColors ``

## `` FractureAutoUVSettings:GetUVChannelNamesFunc ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FString> ``.

Флаги — Final, Native, Public.

`` /Script/FractureEditor.FractureAutoUVSettings:GetUVChannelNamesFunc ``

## `` FractureAutoUVSettings:LayoutUVs ``

Немедленно разместить и обновить развёртки выбранного набора геометрии для граней с этими идентификаторами целевых материалов

Результат — `` void ``.

Категория — Operations.

Флаги — Final, Native, Public.

`` /Script/FractureEditor.FractureAutoUVSettings:LayoutUVs ``

## `` FractureConvexActions:SaveAsDefaults ``

Сохранить настройки как настройки проекта по умолчанию, чтобы использовать их для всех новых сборников геометрии

Результат — `` void ``.

Категория — ProjectDefaults.

Флаги — Final, Native, Public.

`` /Script/FractureEditor.FractureConvexActions:SaveAsDefaults ``

## `` FractureConvexActions:SetFromDefaults ``

Задать настройки, используемые по умолчанию в текущем проекте

Результат — `` void ``.

Категория — ProjectDefaults.

Флаги — Final, Native, Public.

`` /Script/FractureEditor.FractureConvexActions:SetFromDefaults ``

## `` FractureConvexSettings:ClearCustomConvex ``

Отменить все ручные корректировки сложных форм для выбранных костей

Результат — `` void ``.

Категория — Custom.

Флаги — Final, Native, Public.

`` /Script/FractureEditor.FractureConvexSettings:ClearCustomConvex ``

## `` FractureConvexSettings:DeleteFromSelected ``

Удалить сложные формы из выбранных кластеров.  Не влияет на формы на листьях.

Результат — `` void ``.

Категория — Custom.

Флаги — Final, Native, Public.

`` /Script/FractureEditor.FractureConvexSettings:DeleteFromSelected ``

## `` FractureCustomVoronoiSettings:ClearFrozenSites ``

Удалить все замороженные объекты

Результат — `` void ``.

Категория — CustomVoronoi.

Флаги — Final, Native, Public.

`` /Script/FractureEditor.FractureCustomVoronoiSettings:ClearFrozenSites ``

## `` FractureCustomVoronoiSettings:FreezeLiveSites ``

Заморозить текущие рабочие объекты Вороного, исходя из текущих параметров

Результат — `` void ``.

Категория — CustomVoronoi.

Флаги — Final, Native, Public.

`` /Script/FractureEditor.FractureCustomVoronoiSettings:FreezeLiveSites ``

## `` FractureCustomVoronoiSettings:RegenerateLiveSites ``

Повторно запустить генератор рабочих объектов Вороного с применением текущих настроек и границ выбора

Результат — `` void ``.

Категория — CustomVoronoi.

Флаги — Final, Native, Public.

`` /Script/FractureEditor.FractureCustomVoronoiSettings:RegenerateLiveSites ``

## `` FractureCustomVoronoiSettings:UnfreezeSites ``

Разморозить все замороженные объекты

Результат — `` void ``.

Категория — CustomVoronoi.

Флаги — Final, Native, Public.

`` /Script/FractureEditor.FractureCustomVoronoiSettings:UnfreezeSites ``

## `` FractureCutterSettings:GetMaterialNamesFunc ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FString> ``.

Флаги — Final, Native, Public.

`` /Script/FractureEditor.FractureCutterSettings:GetMaterialNamesFunc ``

## `` FractureMaterialsSettings:AddMaterialSlot ``

Добавить новую ячейку материала выбранным сборниками геометрии

Результат — `` void ``.

Категория — AssetMaterials.

Флаги — Final, Native, Public.

`` /Script/FractureEditor.FractureMaterialsSettings:AddMaterialSlot ``

## `` FractureMaterialsSettings:GetMaterialNamesFunc ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FString> ``.

Флаги — Final, Native, Public.

`` /Script/FractureEditor.FractureMaterialsSettings:GetMaterialNamesFunc ``

## `` FractureMaterialsSettings:RemoveMaterialSlot ``

Удалить последнюю ячейку материала из выбранных коллекций геометрии. (Окончательный материал не удаляется.)

Результат — `` void ``.

Категория — AssetMaterials.

Флаги — Final, Native, Public.

`` /Script/FractureEditor.FractureMaterialsSettings:RemoveMaterialSlot ``

## `` FractureMaterialsSettings:UseAssetMaterialsOnComponents ``

Очистить переопределения материала компонентов с помощью этого ресурса, чтобы можно было использовать материалы ресурса

Результат — `` void ``.

Категория — ComponentMaterials.

Флаги — Final, Native, Public.

`` /Script/FractureEditor.FractureMaterialsSettings:UseAssetMaterialsOnComponents ``

## `` FractureProximityActions:SaveAsDefaults ``

Сохранить настройки как настройки проекта по умолчанию, чтобы использовать их для всех новых сборников геометрии

Результат — `` void ``.

Категория — ProjectDefaults.

Флаги — Final, Native, Public.

`` /Script/FractureEditor.FractureProximityActions:SaveAsDefaults ``

## `` FractureProximityActions:SetFromDefaults ``

Задать настройки, используемые по умолчанию в текущем проекте

Результат — `` void ``.

Категория — ProjectDefaults.

Флаги — Final, Native, Public.

`` /Script/FractureEditor.FractureProximityActions:SetFromDefaults ``

## `` FractureRemoveOnBreakSettings:DeleteRemoveOnBreakData ``

Удаление атрибута «Удалить при разрыве» из группы геометрических объектов. Функция помогает сэкономить память для ресурса, если атрибут не используется.

Результат — `` void ``.

Категория — Actions.

Флаги — Final, Native, Public.

`` /Script/FractureEditor.FractureRemoveOnBreakSettings:DeleteRemoveOnBreakData ``

