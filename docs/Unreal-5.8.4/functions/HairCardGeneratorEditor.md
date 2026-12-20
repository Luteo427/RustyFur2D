# HairCardGeneratorEditor

[Все модули](README.md)

## `` HairCardGenControllerBase:ClusterTextures ``

Вычисления с сохранением. Возвращает назначение кластера текстуры через OutClusterData (логическое значение в первую очередь + выход с сохранением).

`` /Script/HairCardGeneratorEditor.HairCardGenControllerBase:ClusterTextures ``

## `` HairCardGenControllerBase:CreateCardsStaticMesh ``

Вспомогательная функция C++ для создания статичной сетки из вершин/граней и т. д.

`` /Script/HairCardGeneratorEditor.HairCardGenControllerBase:CreateCardsStaticMesh ``

## `` HairCardGenControllerBase:GenerateCardsGeometry ``

Чистые вычисления. Возвращает геометрию карточки через OutGeomData (сначала bool + чистый выход).

`` /Script/HairCardGeneratorEditor.HairCardGenControllerBase:GenerateCardsGeometry ``

## `` HairCardGenControllerBase:GenerateClumps ``

Чистые вычисления. Возвращает назначение кластера через OutClumpData (сначала bool + чистый выход).

`` /Script/HairCardGeneratorEditor.HairCardGenControllerBase:GenerateClumps ``

## `` HairCardGenControllerBase:GenerateMesh ``

Чистые вычисления. Записывает ресурс статичной сетки.

`` /Script/HairCardGeneratorEditor.HairCardGenControllerBase:GenerateMesh ``

## `` HairCardGenControllerBase:GenerateTextureAtlases ``

Чистые вычисления. Отрисовывает атласы текстур на диск.

`` /Script/HairCardGeneratorEditor.HairCardGenControllerBase:GenerateTextureAtlases ``

## `` HairCardGenControllerBase:GenerateTextureLayout ``

Чистые вычисления. Получает данные всех групп; возвращает компоновку атласа и UV-координаты атласа для каждой вершины (сначала bool + чистый выход).

`` /Script/HairCardGeneratorEditor.HairCardGenControllerBase:GenerateTextureLayout ``

## `` HairCardGenControllerBase:GetNumCardsPerClump ``

Возвращает количество подкарточек на оптимизатор группы; доступно после SetOptimizations.

`` /Script/HairCardGeneratorEditor.HairCardGenControllerBase:GetNumCardsPerClump ``

## `` HairCardGenControllerBase:SaveClumpData ``

---- Сохранить / Загрузить ufunctions ----

`` /Script/HairCardGeneratorEditor.HairCardGenControllerBase:SaveClumpData ``

## `` HairCardGenControllerBase:SetOptimizations ``

Чистые вычисления. Создаёт состояние geometry_opt в памяти из данных совокупности.

`` /Script/HairCardGeneratorEditor.HairCardGenControllerBase:SetOptimizations ``

