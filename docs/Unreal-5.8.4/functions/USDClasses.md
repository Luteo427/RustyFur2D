# USDClasses

[Все модули](README.md)

## `` UsdAssetCache2:AddAssetReference ``

Добавляет новый источник ссылок UObject к определённому ресурсу, возвращая true, если операция завершилась успешно.

Ресурсы не будут исключаться или удаляться из кэша во время регистрации источника ссылок.
На внутреннем уровне кэш сохраняет структуры FObjectKey, создаваемые из источников ссылок, вместо прямых
указателей на них.

`` /Script/USDClasses.UsdAssetCache2:AddAssetReference ``

## `` UsdAssetCache2:CacheAsset ``

Добавляет ресурс в кэш, прикреплённый к определённому хешу, с необязательной регистрацией источника ссылок

`` /Script/USDClasses.UsdAssetCache2:CacheAsset ``

## `` UsdAssetCache2:CanRemoveAsset ``

Возвращает значение true, если ресурс с заданным хешем можно удалить из кэша. Будет возвращать значение false, если
ресурс всё ещё используется, другим потребительским ресурсом или напрямую каким-либо источником ссылок.

`` /Script/USDClasses.UsdAssetCache2:CanRemoveAsset ``

## `` UsdAssetCache2:GetAllAssetHashes ``

Возвращает все хеши ресурсов, отслеживаемые кэшем ресурсов, для всех типов хранилищ. Сюда включены незагруженные
постоянные ресурсы

`` /Script/USDClasses.UsdAssetCache2:GetAllAssetHashes ``

## `` UsdAssetCache2:GetAllCachedAssetPaths ``

Возвращает все пути к ресурсам, отслеживаемые кэшем ресурсов, для всех типов хранилищ. (например:
"/Game/MyTextures/RedBrick.RedBrick"). Сюда включены незагруженные постоянные ресурсы

`` /Script/USDClasses.UsdAssetCache2:GetAllCachedAssetPaths ``

## `` UsdAssetCache2:GetAllLoadedAssets ``

Возвращает все ресурсы, которые в настоящее время загружаются в кэш ресурсов.
Это не будет включать постоянные ресурсы, которые пока не были загружены.

`` /Script/USDClasses.UsdAssetCache2:GetAllLoadedAssets ``

## `` UsdAssetCache2:GetCachedAsset ``

Возвращает ресурс, связанный с определённым "хешем".
Если ресурс является постоянным, выгруженным и для CVar "USD.OnDemandCachedAssetLoading" задано значение true, это может привести к считыванию
ресурса из файла кэша ресурсов на диске.

`` /Script/USDClasses.UsdAssetCache2:GetCachedAsset ``

## `` UsdAssetCache2:GetHashForAsset ``

Возвращает хеш, связанный с ресурсом, если у нас такой есть. В противном случае возвращает пустую строку.
Примечание: временная сложность здесь составляет O(1).

`` /Script/USDClasses.UsdAssetCache2:GetHashForAsset ``

## `` UsdAssetCache2:GetNumAssets ``

Возвращает общее количество ресурсов, отслеживаемых кэшем ресурсов (суммируя ресурсы, которые хранятся постоянно,
а также которые хранятся с ссылками / без ссылок)

`` /Script/USDClasses.UsdAssetCache2:GetNumAssets ``

## `` UsdAssetCache2:IsAssetOwnedByCache ``

Возвращает значение true, если ресурс по пути AssetPath отслеживается в кэше в любом виде (постоянный ресурс,
ресурс со ссылкой или без неё). Пример AssetPath: "/Game/MyTextures/RedBrick.RedBrick".

`` /Script/USDClasses.UsdAssetCache2:IsAssetOwnedByCache ``

## `` UsdAssetCache2:RefreshStorage ``

Обновляет данные о принадлежности ресурсов по всем типам хранилища. Необходимо вызвать в случае прямых операций
с кэшем ресурсов после полного их завершения.

`` /Script/USDClasses.UsdAssetCache2:RefreshStorage ``

## `` UsdAssetCache2:RemoveAllAssetReferences ``

Удаляет определённый источник ссылок на все ресурсы, отслеживаемые в кэше, если этот источник ссылался на любой из них.
Возвращает значение true, если с помощью этого метода было изменено хотя бы одно количество источников ссылок на ресурсы.

`` /Script/USDClasses.UsdAssetCache2:RemoveAllAssetReferences ``

## `` UsdAssetCache2:RemoveAsset ``

Если ресурс связан с `Hash`, он будет возвращён, и кэш ресурсов перестанет отслеживать этот ресурс
целиком. В ином случае происходит возврат значения nullptr. См. CanRemoveAsset.

ПРЕДУПРЕЖДЕНИЕ: тем не менее, ресурс по-прежнему будет являться внешним для кэша ресурсов. Вызывающий отвечает за правильное
помещение ресурса в новый внешний объект.

`` /Script/USDClasses.UsdAssetCache2:RemoveAsset ``

## `` UsdAssetCache2:RemoveAssetReference ``

Удаляет источник ссылок UObject из определённого ресурса, возвращая значение true при успешном завершении операции.
Если конкретный источник ссылок не указан, все ссылки на ресурс будут удалены.

`` /Script/USDClasses.UsdAssetCache2:RemoveAssetReference ``

## `` UsdAssetCache2:Reset ``

Отбрасывает все отслеживаемые ресурсы для всех типов хранилища

`` /Script/USDClasses.UsdAssetCache2:Reset ``

## `` UsdAssetCache2:TouchAsset ``

Отмечает предоставленный ресурс как использованный в этот момент, при необходимости добавляя конкретный источник ссылок.
Это полезно, поскольку кэш ресурсов всегда будет отдавать приоритет недавно использованным ресурсам

`` /Script/USDClasses.UsdAssetCache2:TouchAsset ``

## `` UsdAssetCache3:AddAssetReferencer ``

Добавляет новый источник ссылок UObject к определённому ресурсу, возвращая true, если операция завершилась успешно.
Ресурсы не будут удаляться из кэша ресурса или переставать отслеживаться кэшем во время регистрации источника ссылок.

`` /Script/USDClasses.UsdAssetCache3:AddAssetReferencer ``

## `` UsdAssetCache3:CacheAsset ``

Добавляет существующий ресурс в кэш, прикреплённый к определённому хешу, с необязательной регистрацией источника ссылок

`` /Script/USDClasses.UsdAssetCache3:CacheAsset ``

## `` UsdAssetCache3:DeleteUnreferencedAssets ``

Удаляет все ресурсы, которые:
  - пока отслеживаются кэшем ресурсов;
  - отмечены как удаляемые;
  - не используются другими UObject (внешними ресурсами, компонентами, буфером отмены действия, переменными сценариев Python и т. д.).
  - не имеют ссылок;
  - не сохранены на диск.

Если для bShowConfirmation установлено значение true, это вызовет откат к использованию кода движка для удаления ресурсов с показом
диалогового окна подтверждения, в котором перечисляются удаляемые ресурсы. Если false, постарается скрыто удалить те ресурсы, которые сможет удалить.

ПРЕДУПРЕЖДЕНИЕ: при этом очищается буфер отмены действий (т. е. история транзакций) и запускается сбор мусора после удаления.

`` /Script/USDClasses.UsdAssetCache3:DeleteUnreferencedAssets ``

## `` UsdAssetCache3:DeleteUnreferencedAssetsWithConfirmation ``

То же самое, что вызов DeleteUnreferencedAssets и предоставление значения true для bShowConfirmation.
Открывается именно таким образом для автоматического появления кнопки, чтобы вызвать эту функцию на панели "Сведения"
кэша ресурса.

ПРЕДУПРЕЖДЕНИЕ: при этом очищается буфер отмены действий (т. е. история транзакций) и запускается сбор мусора после удаления.

`` /Script/USDClasses.UsdAssetCache3:DeleteUnreferencedAssetsWithConfirmation ``

## `` UsdAssetCache3:GetAllTrackedAssets ``

Возвращает копию внутреннего отображения между хешами и путями ресурсов

`` /Script/USDClasses.UsdAssetCache3:GetAllTrackedAssets ``

## `` UsdAssetCache3:GetCachedAsset ``

Возвращает ресурс, связанный с определённым хешем, если таковой имеется. Возвращает nullptr, если для этого хеша
нет связанного пути, или если связанный путь не ведёт к ресурсу.

ПРЕДУПРЕЖДЕНИЕ: поскольку при этом может произойти попытка загрузки пакета с диска, вызов можно выполнять только из потока игры!

`` /Script/USDClasses.UsdAssetCache3:GetCachedAsset ``

## `` UsdAssetCache3:GetCachedAssetPath ``

Возвращает внутренний FSoftObjectPath, связанный с хешем, без попытки загрузить ресурс.
Если с хешем нет связанных ресурсов, возвращается неверный (пустой) FSoftObjectPath.

`` /Script/USDClasses.UsdAssetCache3:GetCachedAssetPath ``

## `` UsdAssetCache3:GetHashForAsset ``

Возвращает хеш, связанный с конкретным ресурсом, или пустую строку, если его нет.
Примечание: кэш ресурсов хранит внутренние обратные ассоциативные массивы, поэтому должно быть O(1)

`` /Script/USDClasses.UsdAssetCache3:GetHashForAsset ``

## `` UsdAssetCache3:GetNumAssets ``

Возвращает общее количество кэшированных путей к ресурсам независимо от того, ведут они к ресурсам или нет

`` /Script/USDClasses.UsdAssetCache3:GetNumAssets ``

## `` UsdAssetCache3:GetOrCreateCachedAsset ``

Возвращает кэшированный UObject предоставленного класса для указанного хеша, если он существует.
В противном случае находит новый пакет для него в AssetDirectory кэша и создаёт ресурс
с помощью вызова NewObject<Class>, используя обезличенную версию нужного названия и флагов.

ПРЕДУПРЕЖДЕНИЕ: поскольку это может привести к попытке загрузки пакета с диска или вызову NewObject, вызов следует выполнять только из игрового потока!

@param Hash - Строковый ключ для проверки
@param Class - Класс объекта, который мы хотим получить или создать из кэша ресурсов.
@param DesiredName - Название, которое мы хотим присвоить созданному объекту (фактическое название может иметь дополнительные суффиксы)
@param DesiredFlags - Флаги, которыми мы хотим присвоить созданному объекту (фактические применяемые флаги могут отличаться в зависимости от контекста)
@param bOutCreatedAsset - Установить значение true, если мы создали возвращаемый ресурс, и false, если мы вернули уже существующий ресурс.
@param Referencer - Ресурс не будет удалён и не перестанет отслеживаться до тех пор, пока не будет удалена эта ссылка (с помощью любой из функций-членов RemoveAssetReferencer).
@return Ресурс, который был возвращён или создан

`` /Script/USDClasses.UsdAssetCache3:GetOrCreateCachedAsset ``

## `` UsdAssetCache3:IsAssetDeletable ``

Возвращает, помечен конкретный ресурс в данный момент как удаляемый или нет

`` /Script/USDClasses.UsdAssetCache3:IsAssetDeletable ``

## `` UsdAssetCache3:IsAssetTrackedByCache ``

Возвращает значение true, если этот ресурс в настоящее время отслеживается основным хешем кэша ресурсов к картам ресурсов.

`` /Script/USDClasses.UsdAssetCache3:IsAssetTrackedByCache ``

## `` UsdAssetCache3:LoadAndGetAllTrackedAssets ``

То же самое, что и GetAllTrackedAssets, за исключением того, что перед возвратом автоматически попробует
загрузить все пути к ресурсам, что должно подходить для вызывающих элементов Python или схем.

ПРЕДУПРЕЖДЕНИЕ: поскольку при этом может произойти попытка загрузки пакета с диска, вызов можно выполнять только из потока игры!

`` /Script/USDClasses.UsdAssetCache3:LoadAndGetAllTrackedAssets ``

## `` UsdAssetCache3:RemoveAllAssetReferencers ``

Удаляет все ссылающиеся на UObject элементы из всех отслеживаемых ресурсов, возвращая true, если что-либо было удалено.

`` /Script/USDClasses.UsdAssetCache3:RemoveAllAssetReferencers ``

## `` UsdAssetCache3:RemoveAllReferencerAssets ``

Удаляет конкретный ссылающийся на UObject элемент из всех отслеживаемых ресурсов, возвращая true, если что-либо было удалено.
Ничего не делает, если ссылающийся элемент является недопустимым.

`` /Script/USDClasses.UsdAssetCache3:RemoveAllReferencerAssets ``

## `` UsdAssetCache3:RemoveAllReferencersForAsset ``

Удаляет все ссылающиеся на UObject элементы из определённого ресурса, возвращая true, если что-либо было удалено.
Ничего не делает, если ресурс является недопустимым.

`` /Script/USDClasses.UsdAssetCache3:RemoveAllReferencersForAsset ``

## `` UsdAssetCache3:RemoveAssetReferencer ``

Удаляет ссылающийся на UObject элемент из определённого ресурса, возвращая true, если что-либо было удалено.
Ничего не делает, если ресурс или ссылающийся элемент является недопустимым.

`` /Script/USDClasses.UsdAssetCache3:RemoveAssetReferencer ``

## `` UsdAssetCache3:RescanAssetDirectory ``

Проверяет текущий каталог AssetDirectory на новые ресурсы, сгенерированные из USD, и автоматически кэширует
их, если это возможно.

Примечание. При этом не перезаписывается существующая информация кэша ресурсов (т. е. если новый ресурс
связан с уже используемым хешем, он игнорируется)

`` /Script/USDClasses.UsdAssetCache3:RescanAssetDirectory ``

## `` UsdAssetCache3:SetAssetDeletable ``

Задаёт конкретный ресурс как поддерживающий или не поддерживающий удаление.
Ресурсы, не помеченные флагами для удаления, не удаляются кэшем ресурсов при вызове DeleteUnreferencedAssets.
Ресурсы, которые создаёт сам кэш с помощью команд GetOrCreateCachedAsset или GetOrCreateCustomCachedAsset, автоматически
устанавливаются как поддерживающие удаление.

`` /Script/USDClasses.UsdAssetCache3:SetAssetDeletable ``

## `` UsdAssetCache3:StopTrackingAsset ``

Удаляет всю информацию о ресурсе, связанном с кэшированной хеш-суммой, если такой ресурс есть.
Примечание. При этом ресурс не удаляется, однако кэш ресурсов может удалять только отслеживаемые ресурсы *без ссылок на них*,
и только если они были вручную созданы им или имеют флаг SetAssetDeletable

`` /Script/USDClasses.UsdAssetCache3:StopTrackingAsset ``

