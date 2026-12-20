# RenderGridDeveloper

[Все модули](README.md)

## `` RenderGridBlueprint:GetRenderGrid ``

Возвращает ссылку RenderGrid, которую содержит этот ресурс RenderGrid. Это простое представление данных решётки отрисовки, т. е. не содержащее граф схемы или какой-либо пользовательский код.

`` /Script/RenderGridDeveloper.RenderGridBlueprint:GetRenderGrid ``

## `` RenderGridBlueprint:GetRenderGridClassDefaultObject ``

Возвращает ссылку RenderGrid, которую содержит этот ресурс RenderGrid. Это будет объект по умолчанию для подкласса класса Blueprint, т. е. объект, содержащий граф схемы.

`` /Script/RenderGridDeveloper.RenderGridBlueprint:GetRenderGridClassDefaultObject ``

## `` RenderGridBlueprint:GetRenderGridWithBlueprintGraph ``

Возвращает ссылку RenderGrid, которую содержит этот ресурс RenderGrid. Это будет подкласс класса Blueprint, т. е. он будет содержать граф схемы.

`` /Script/RenderGridDeveloper.RenderGridBlueprint:GetRenderGridWithBlueprintGraph ``

## `` RenderGridDeveloperLibrary:GetAllRenderGridAssets ``

Возвращает все ресурсы решётки отрисовки, которые в данный момент есть в проекте (на диске и в памяти).
Загрузит ресурсы решётки отрисовки, которые в данный момент не выгружены.

Это медленная операция, поэтому не рекомендуется выполнять её при каждом такте.

`` /Script/RenderGridDeveloper.RenderGridDeveloperLibrary:GetAllRenderGridAssets ``

## `` RenderGridDeveloperLibrary:GetRenderGridAsset ``

Возвращает указанный ресурс решётки отрисовки, находящийся по заданному пути к объекту (на диске или в памяти).
Загрузит ресурс решётки отрисовки, если он в данный момент не загружен.

Это операция может быть длительной, поэтому не рекомендуется выполнять её при каждом такте.

`` /Script/RenderGridDeveloper.RenderGridDeveloperLibrary:GetRenderGridAsset ``

