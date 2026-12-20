# GameplayTagsToolset

[Все модули](README.md)

## `` GameplayTagsToolset:AddTag ``

Добавляет новый тег игрового процесса в проект.
Это следует вызывать ТОЛЬКО после получения явных указаний или разрешения от пользователя.
@param TagName Полное название добавляемого тега, например: Character.State.Dead.
@param Comment Необязательный комментарий разработчика с описанием назначения тега.
@param TagSource Источник INI для добавления тега. Использует источник по умолчанию, если пусто.

`` /Script/GameplayTagsToolset.GameplayTagsToolset:AddTag ``

## `` GameplayTagsToolset:FindReferencersByTag ``

Возвращает ресурсы, которые ссылаются на тег игрового процесса.
@param TagName Полностью определённый тег игрового процесса для поиска, например "Character.State.Dead".
@return Список путей к пакетам, которые ссылаются на тег.

`` /Script/GameplayTagsToolset.GameplayTagsToolset:FindReferencersByTag ``

## `` GameplayTagsToolset:GetTagInfo ``

Возвращает подробную информацию о конкретном теге игрового процесса.
@param TagName Полное название тега, например "Character.State.Dead".
@return Возвращает комментарий разработчика тега, исходный файл INI и непосредственные дочерние элементы.
  Вызывает ошибку сценария, если тег не существует.

`` /Script/GameplayTagsToolset.GameplayTagsToolset:GetTagInfo ``

## `` GameplayTagsToolset:ListTags ``

Возвращает теги игрового процесса, зарегистрированные в проекте.
@param ParentTag Если не пусто, возвращаются только теги, являющиеся потомками этого тега.
  Например, передача "Character.State" возвращает "Character.State.Dead",
"Character.State.Stunned" и т. д. Передайте пустую строку, чтобы получить все теги.
@return Отсортированный список полностью определённых имён тегов.

`` /Script/GameplayTagsToolset.GameplayTagsToolset:ListTags ``

## `` GameplayTagsToolset:RemoveTag ``

Удаляет тег игрового процесса из проекта.
Следует вызывать ТОЛЬКО после получения явных указаний или разрешения от пользователя.
@param TagName Полное имя удаляемого тега, например: "Character.State.Dead".

`` /Script/GameplayTagsToolset.GameplayTagsToolset:RemoveTag ``

## `` GameplayTagsToolset:RenameTag ``

Переименовывает тег игрового процесса, обновляя все ссылки в проекте.
Следует вызывать ТОЛЬКО после получения явных указаний или разрешения от пользователя.
@param OldTagName Полностью допустимое имя переименовываемого тега.
@param NewTagName Новое полное имя тега.

`` /Script/GameplayTagsToolset.GameplayTagsToolset:RenameTag ``

