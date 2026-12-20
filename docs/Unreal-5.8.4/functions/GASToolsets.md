# GASToolsets

[Все модули](README.md)

## `` AbilitySystemInspectorToolset:GetActiveEffects ``

Возвращает все эффекты игрового процесса, активные в данный момент на 
AbilitySystemComponent
 актора. @param Actor Целевой актор.
@return Список сводок активных эффектов, отсортированный по названию эффекта.
  Вызывает ошибку сценария, если актор пуст или не имеет ASC.

`` /Script/GASToolsets.AbilitySystemInspectorToolset:GetActiveEffects ``

## `` AbilitySystemInspectorToolset:GetActiveTags ``

Возвращает теги игрового процесса, которыми в данный момент владеет
AbilitySystemComponent актора (включая свободные теги, теги, предоставленные эффектами, и т. д.).
@param Actor Целевой актор.
@return Отсортированный список строк с названиями тегов игрового процесса.
  Вызывает ошибку сценария, если актор пуст или не имеет ASC.

`` /Script/GASToolsets.AbilitySystemInspectorToolset:GetActiveTags ``

## `` AbilitySystemInspectorToolset:GetAttributeValues ``

Возвращает текущие базовые и изменённые значения всех атрибутов игрового процесса
в AbilitySystemComponent актора.
@param Actor  Целевой актор.
@return Список значений атрибутов, отсортированный по полному имени
  Вызывает ошибку сценария, если актор пуст или не имеет ASC.

`` /Script/GASToolsets.AbilitySystemInspectorToolset:GetAttributeValues ``

## `` AbilitySystemInspectorToolset:GetGrantedAbilities ``

Возвращает все способности, предоставленные AbilitySystemComponent актора.
@param Actor Целевой актор.
@return Список сводок предоставленных способностей, отсортированный по названию способности.
  Вызывает ошибку сценария, если актор пуст или не имеет ASC.

`` /Script/GASToolsets.AbilitySystemInspectorToolset:GetGrantedAbilities ``

## `` AttributeSetToolset:FindAttributeSetClasses ``

Возвращает все подклассы AttributeSet, найденные в проекте, включая их атрибуты.
Охватывает как исходные подклассы C++, так и подклассы Blueprint, обнаруженные через реестр ресурсов.
@return Список дескрипторов набора атрибутов, отсортированный по названию класса.

`` /Script/GASToolsets.AttributeSetToolset:FindAttributeSetClasses ``

## `` AttributeSetToolset:ListAttributes ``

Возвращает атрибуты игрового процесса, определённые в указанном классе AttributeSet.
@param ClassName Имя UClass для поиска, например "UMyHealthSet".
  Вызывает ошибку сценария, если класс не найден или не является подклассом AttributeSet.
@return Список дескрипторов атрибутов, определённых в этом классе.

`` /Script/GASToolsets.AttributeSetToolset:ListAttributes ``

## `` GameplayCueToolset:AddCueTag ``

Добавляет новый тег игровой звуковой схемы в проект.
Это следует вызывать ТОЛЬКО после получения явных указаний или разрешения от пользователя.
@param CueTag Полностью допустимый тег для добавления. Должен начинаться с "GameplayCue."
  (Например, "GameplayCue.Character.Death").
@param Comment Необязательный комментарий разработчика с описанием назначения схемы.
@return True, если тег успешно добавлен.

`` /Script/GASToolsets.GameplayCueToolset:AddCueTag ``

## `` GameplayCueToolset:CreateCueNotifyAsset ``

Создаёт новый ресурс Blueprint GameplayCueNotify в указанном месте в Каталоге ресурсов.
Этот метод следует вызывать ТОЛЬКО после получения явных указаний или разрешения от пользователя.
@param CueTag Тег игровой звуковой схемы, на который должно реагировать уведомление.
  Тег должен уже существовать; при необходимости сначала создайте его с помощью AddCueTag.
@param PackagePath Папка каталога ресурсов для ресурса, например "/Game/Effects/Cues".
@param AssetName Имя файла для нового ресурса, например "GCN_CharacterDeath".
@param bIsActor Если true, создаётся GameplayCueNotify_Actor (созданный актор в мире).
  Если имеет значение false, создаёт GameplayCueNotify_Static (мгновенный эффект, без созданного актора).
@return Путь к объекту созданного ресурса или пустая строка в случае неудачи.

`` /Script/GASToolsets.GameplayCueToolset:CreateCueNotifyAsset ``

## `` GameplayCueToolset:ExecuteCueOnSelectedActor ``

Выполняет нереплицируемый геймплейный сигнал на выбранном в данный момент акторе в редакторе.
Полезно для предварительного просмотра эффектов сигнала без сетевой репликации.
Требуется сеанс игры в редакторе или настроенный GameplayCueManager для получения видимых результатов.
@param CueTag Полностью определённый тег сигнала для выполнения, например "GameplayCue.Character.Death".
@param NormalizedMagnitude Нормализованное (0.0–1.0) значение величины, передаваемое сигналу.
@param Location Параметр местоположения в мировом пространстве, передаваемый сигналу.
@param Normal Параметр направления в мировом пространстве, передаваемый сигналу.
@return True, если сигнал был отправлен. Вызывает ошибку сценария, если актор не выбран
 или тег не существует.

`` /Script/GASToolsets.GameplayCueToolset:ExecuteCueOnSelectedActor ``

## `` GameplayCueToolset:FindCueNotifyAssets ``

Возвращает все ресурсы GameplayCueNotify, найденные в проекте через реестр ресурсов.
@param ParentTag Если не пусто, возвращаются только уведомления, тег сигнала которых является дочерним по отношению к этому тегу.
  Передать пустую строку для возврата всех ресурсов уведомлений в проекте.
@return Список дескрипторов уведомлений, отсортированный по тегу сигнала.

`` /Script/GASToolsets.GameplayCueToolset:FindCueNotifyAssets ``

## `` GameplayCueToolset:FindCueTagsWithoutNotifies ``

Возвращает теги геймплейных сигналов, не имеющие соответствующего ресурса GameplayCueNotify в проекте.
Теги без уведомлений не производят видимого эффекта при срабатывании в среде выполнения.
@return Отсортированный список названий тегов геймплейных сигналов без связанных ресурсов уведомлений.

`` /Script/GASToolsets.GameplayCueToolset:FindCueTagsWithoutNotifies ``

## `` GameplayCueToolset:GetCueInfo ``

Возвращает информацию об определённой игровой звуковой схеме, включая её ресурс оповещения.
@param CueTag Полностью определённый тег игровой звуковой схемы, например, "GameplayCue.Character.Death".
@return Путь к ресурсу уведомления сигнала и его тип ("Static", "Actor" или "None").
  Вызывает ошибку сценария, если тег не существует.

`` /Script/GASToolsets.GameplayCueToolset:GetCueInfo ``

## `` GameplayCueToolset:ListCues ``

Возвращает теги Gameplay Cue, зарегистрированные в проекте.
@param ParentTag Если не пусто, возвращаются только сигналы, производные от этого тега.
  Например, при передаче "GameplayCue.Character" возвращаются все сигналы в этом пространстве имён.
  Передайте пустую строку, чтобы вернуть все теги под корневым тегом "GameplayCue".
@return Отсортированный список полностью определённых имён тегов Gameplay Cue.

`` /Script/GASToolsets.GameplayCueToolset:ListCues ``

## `` GameplayCueToolset:RemoveCueTag ``

Удаляет тег игровой звуковой схемы из проекта.
Следует вызывать ТОЛЬКО после получения явных указаний или разрешения от пользователя.
@param CueTag Полностью определённый тег сигнала для удаления (например, "GameplayCue.Character.Death").
@return True, если тег был успешно удалён.

`` /Script/GASToolsets.GameplayCueToolset:RemoveCueTag ``

