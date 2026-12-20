# ContentBrowser

[Все модули](README.md)

## `` ContentBrowserAssetContextMenuContext:GetSelectedObjects ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<UObject*> ``.

Категория — Tool Menus.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ContentBrowser.ContentBrowserAssetContextMenuContext:GetSelectedObjects ``

## `` ContentBrowserAssetContextMenuContext:LoadSelectedObjects ``

Загружает все выбранные ресурсы и возвращает массив объектов.

Результат — `` TArray<UObject*> ``.

Категория — Tool Menus.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LoadTags `` | `` TSet<FName> `` | — | — |

`` /Script/ContentBrowser.ContentBrowserAssetContextMenuContext:LoadSelectedObjects ``

## `` ContentBrowserAssetContextMenuContext:LoadSelectedObjectsIfNeeded ``

Загружает (при необходимости) выбранные ресурсы в соответствии с AssetViewUtils::LoadAssetsIfNeeded. Служит в основном
для обратной совместимости.  Определять "необходимость" по чёрному прямоугольнику не рекомендуется.
Скорее всего, эта функция будет выведена из использования через несколько версий после GetSelectedObjects.

Результат — `` TArray<UObject*> ``.

Категория — Tool Menus.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ContentBrowser.ContentBrowserAssetContextMenuContext:LoadSelectedObjectsIfNeeded ``

