# USDStage

[Все модули](README.md)

## `` UsdDynamicBindingResolverLibrary:ResolveWithStageActor ``

Разрешает динамическую привязку Sequencer, описанную в Params, возвращая актор или компонент,
к которому должен быть привязан Sequencer
@param WorldContextObject — некоторый объект UObject, существующий в текущем UWorld
@param Params — привязка для разрешения
@param StageActorIDNameFilter — "название идентификатора" / FName для AUsdStageActor, которыми нужно ограничить поиск актора и компонентов. Может быть
пустым.
@param RootLayerFilter — путь к файлу корневого слоя, которым нужно ограничить поиск актора и компонентов. Должен соответствовать тому,
что записано в свойстве RootLayer актора этапа. Может быть пустым.
@param PrimPath — путь к примитиву, генерирующему актор или компонент, к которому должна разрешаться данная привязка
(например, \'/cube\')
@return Результирующая структура, содержащая разрешённый UObject

`` /Script/USDStage.UsdDynamicBindingResolverLibrary:ResolveWithStageActor ``

## `` UsdStageActor:GetGeneratedAssets ``

Получает временные ресурсы, созданные для примитива с заданным путём к нему. Скорее всего, один ресурс (например, UStaticMesh), но может быть и несколько
(USkeletalMesh, USkeleton и т. д.)
@param PrimPath - Полный путь к исходному примитиву, например: "/root_prim/my_mesh"
@return Соответствующие сгенерированные ресурсы. Может быть пустым, если путь недействителен или если этот примитив не привёл к созданию ресурсов.

`` /Script/USDStage.UsdStageActor:GetGeneratedAssets ``

## `` UsdStageActor:GetGeneratedComponent ``

Получает временный компонент, созданный для примитива с заданным путём к нему.
Предупреждение: время жизни компонента управляется с помощью AUsdStageActor и может быть принудительно уничтожено в любое время (например, при закрытии
сцены)
@param PrimPath - Полный путь к исходному примитиву, например: "/root_prim/my_prim"
@return Соответствующий созданный компонент. Может соответствовать родительскому примитиву, если примитив в PrimPath был свёрнут. Принимает значение nullptr, если путь
недействителен.

`` /Script/USDStage.UsdStageActor:GetGeneratedComponent ``

## `` UsdStageActor:GetIsolatedRootLayer ``

Возвращает идентификатор корневого слоя текущего изолированного этапа при работе в изолированном режиме и пустую
строку в противном случае.

`` /Script/USDStage.UsdStageActor:GetIsolatedRootLayer ``

## `` UsdStageActor:GetSourcePrimPath ``

Получает путь к примитиву, который был проанализирован для генерации заданного Object.
@param Object — UObject для запроса. Это может быть один из временных компонентов, генерируемых при открытии этапа,
или что-то вроде UStaticMesh.
@return Путь к исходному примитиву, например: "/root_prim/some_prim". Может быть пустым, если не удалось найти исходный примитив.

`` /Script/USDStage.UsdStageActor:GetSourcePrimPath ``

## `` UsdStageActor:NewStage ``

Создаёт совершенно новую сцену USD (только в памяти) и открывает её

`` /Script/USDStage.UsdStageActor:NewStage ``

## `` UsdStageActor:SetIsolatedRootLayer ``

Если IsolatedStageRootLayer является идентификатором одного из подслоев текущей открытой сцены,
эта функция обеспечит переход в изолированный режим, создав новую сцену с IsolatedStageRootLayer в качестве корневого слоя и отобразив её.
Для выхода из изолированного режима задайте пустую строку.

`` /Script/USDStage.UsdStageActor:SetIsolatedRootLayer ``

