# MetaHumanCharacterEditor

[Все модули](README.md)

## `` MetaHumanCharacterEditorActor:Blueprint_SetClothingVisibilityState ``

Любые компоненты одежды должны быть заданы для определённого состояния видимости.

Для состояния UseOverrideMaterial следует применять предоставленный материал.

Исходные материалы следует восстановить при следующем изменении состояния.

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorActor:Blueprint_SetClothingVisibilityState ``

## `` MetaHumanCharacterEditorActor:Blueprint_SetHairVisibilityState ``

Для любых компонентов волос следует задать указанное состояние видимости

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorActor:Blueprint_SetHairVisibilityState ``

## `` MetaHumanCharacterEditorPipelineToolProperties:GetAnimationSystemOptions ``

Получает список доступных систем анимации, в том числе зарегистрированных внешними плагинами.

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorPipelineToolProperties:GetAnimationSystemOptions ``

## `` MetaHumanCharacterEditorPipelineToolProperties:InitializeAnimationSystemNameVisibility ``

Контролирует видимость поля со списком в системе анимации.
Поле со списком отображается, если систему анимации регистрирует другой плагин.
Систему анимации пока можно выбирать только для кинематических и оптимизированных моделей MetaHuman.

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorPipelineToolProperties:InitializeAnimationSystemNameVisibility ``

## `` MetaHumanCharacterEditorSettings:AddUserRenderingQualityProfile ``

Добавляет новый профиль качества отрисовки пользователя

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSettings:AddUserRenderingQualityProfile ``

## `` MetaHumanCharacterEditorSettings:GetAllRenderingQualityProfiles ``

Возвращает все профили качества рендеринга: сначала стандартные, затем пользовательские

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSettings:GetAllRenderingQualityProfiles ``

## `` MetaHumanCharacterEditorSettings:GetRenderingQualityProfile ``

Возвращает профиль качества отрисовки по заданному комбинированному индексу

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSettings:GetRenderingQualityProfile ``

## `` MetaHumanCharacterEditorSettings:GetUserRenderingQualityProfileIndex ``

Преобразует комбинированный индекс профиля в индекс профиля пользователя. Возвращает INDEX_NONE, если индекс попадает в диапазон профилей по умолчанию

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSettings:GetUserRenderingQualityProfileIndex ``

## `` MetaHumanCharacterEditorSettings:IsValidRenderingQualityProfileIndex ``

Возвращает значение true, если заданный комбинированный индекс допустим как для профилей по умолчанию, так и для пользовательских профилей

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSettings:IsValidRenderingQualityProfileIndex ``

## `` MetaHumanCharacterEditorSettings:RemoveUserRenderingQualityProfile ``

Удаляет профиль качества отрисовки пользователя по указанному индексу. Возвращает значение false, если индекс недопустим

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSettings:RemoveUserRenderingQualityProfile ``

## `` MetaHumanCharacterEditorSettings:SetRenderingQualityProfile ``

Задаёт профиль качества отрисовки по заданному комбинированному индексу, маршрутизируя к массиву по умолчанию или пользовательскому массиву на основе bMetaHumanCharacterDefault

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSettings:SetRenderingQualityProfile ``

## `` MetaHumanCharacterEditorSubsystem:AlignToTargetMeshes ``

Синхронно выравнивает сетки тела и головы по целевым сеткам
Адаптер, совместимый с Python / схемами Blueprint, который вызывает функцию асинхронного выравнивания по целевым сеткам в блокирующем режиме.

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:AlignToTargetMeshes ``

## `` MetaHumanCharacterEditorSubsystem:BuildMetaHuman ``

@brief Сборка персонажа MetaHuman.

Типы параметров компоновки и конфигурации, которые можно задать с помощью InParams

@param InCharacter Собираемый персонаж. Персонаж должен быть открыт для редактирование, иначе сборка не будет выполнена
@param Параметр InParams, определяющий тип создаваемой сборки

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:BuildMetaHuman ``

## `` MetaHumanCharacterEditorSubsystem:CanBuildMetaHuman ``

@brief Проверяет готовность персонажа MetaHuman к компоновке.

Если персонаж не готов, сообщение с причиной
можно распечатать в журналах с использованием bInLogError.

@param InCharacter Проверяемый персонаж
@param bInLogError Задать регистрацию сообщения об ошибке в случае невозможности создать персонажа
@return Возвращает true, если можно создать персонаж, иначе false

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:CanBuildMetaHuman ``

## `` MetaHumanCharacterEditorSubsystem:CommitBodyState ``

Записывает состояние тела выбранного персонажа для сериализации. Это нужно сделать после использования
смешивания API для сохранения изменений
Требует добавить персонаж для редактирования с помощью TryAddObjectToEdit

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:CommitBodyState ``

## `` MetaHumanCharacterEditorSubsystem:CommitEyesSettings ``

@brief Фиксирует настройки глаз персонажа и обновляет связанные акторы

@param InCharacter Персонаж, для которого фиксируются настройки глаз
@param InEyesSettings Настройки глаз, фиксируемые для персонажа

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:CommitEyesSettings ``

## `` MetaHumanCharacterEditorSubsystem:CommitFaceState ``

Записывает состояние лица выбранного персонажа для сериализации. Это нужно сделать после использования
смешивания API для сохранения изменений
Требует добавить персонаж для редактирования с помощью TryAddObjectToEdit

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:CommitFaceState ``

## `` MetaHumanCharacterEditorSubsystem:CommitHeadModelSettings ``

Задать все настройки модели головы персонажа и применить изменения ко всем зарегистрированным акторам.

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:CommitHeadModelSettings ``

## `` MetaHumanCharacterEditorSubsystem:CommitMakeupSettings ``

@brief Фиксирует настройки макияжа персонажа и обновляет связанные акторы

@param InCharacter Персонаж, для которого фиксируются настройки макияжа
@param InMakeupSettings Настройки макияжа, фиксируемые для персонажа

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:CommitMakeupSettings ``

## `` MetaHumanCharacterEditorSubsystem:CommitPosedStateAsAPose ``

После подгонки состояния тела к позе завершает формирование состояний тела и лица, оценивая рассчитанное состояние тела в A-позе MetaHuman и обновляя состояние лица на его основе.

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:CommitPosedStateAsAPose ``

## `` MetaHumanCharacterEditorSubsystem:CommitSkinSettings ``

Задать все настройки оболочки персонажа и применить изменения ко всем зарегистрированным акторам.
При необходимости синтезирует текстуры на основе настроек оболочки При этом также будут отброшены любые
текстуры высокого разрешения, сохраненные в персонаже

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:CommitSkinSettings ``

## `` MetaHumanCharacterEditorSubsystem:CommitTargetMeshKeypoints ``

Зафиксировать ключевые точки целевой сетки для персонажа (отфильтровывает заданные ключевые точки, фиксирует только пользовательские)

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:CommitTargetMeshKeypoints ``

## `` MetaHumanCharacterEditorSubsystem:CompareBodyState ``

Оценить состояние тела для каждого из предоставляемых персонажей и сравнить вершины и нормали вершин
Необходимо, чтобы персонажи были добавлены для редактирования с помощью TryAddObjectToEdit
Возвращает true, если все соответствующие вершины и нормали вершин находятся в пределах InTolerance по отношению друг к другу при оценке по нормали вектора

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:CompareBodyState ``

## `` MetaHumanCharacterEditorSubsystem:CompareFaceState ``

Оценить состояние лица для каждого из предоставляемых персонажей и сравнить вершины и нормали вершин
Необходимо, чтобы персонажи были добавлены для редактирования с помощью TryAddObjectToEdit
Возвращает true, если все соответствующие вершины и нормали вершин находятся в пределах InTolerance по отношению друг к другу при оценке по нормали вектора

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:CompareFaceState ``

## `` MetaHumanCharacterEditorSubsystem:CompareFaceTextures ``

Сравнить текстуры лица двух указанных персонажей
НЕ требует добавлять персонажей для редактирования
Возвращает значение true, если текстуры лица идентичны в пределах указанного допуска для каждого канала каждого пикселя, иначе false

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:CompareFaceTextures ``

## `` MetaHumanCharacterEditorSubsystem:ConformToTargetMeshes ``

Синхронно подгоняет сетки тела и головы под целевые параметры.
Совместимый с Python или схемой Blueprint адаптер для функции ConformTargetMeshesAsync, который
выполняется с параметром bBlocking=true и возвращает результат работы вычислителя.
@param InMetaHumanCharacter Персонаж для подгонки. Должен быть открыт для редактирования.
@param InTargetMeshKey К какой ячейке целевой сетки (тело/голова/комбинированная) применяется
подгонка. Используется как ключ каждой сетки для хранения состояния целевой позы,
чтобы последовательные подгонки для разных сеток не
перезаписывали друг друга.
@param InConformTargetParams Входные данные вычислителя: данные целевой сетки, опорные точки, отслеживание лица, настройки вычислителя.
@return true, если вычислитель подгонки успешно завершил работу; false в случае недопустимых входных данных или ошибки вычислений.

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:ConformToTargetMeshes ``

## `` MetaHumanCharacterEditorSubsystem:FitFaceStateFromBodyWithEyesTeethDNA ``

Обновляет состояние лица, чтобы оно соответствовало текущему состоянию тела,
затем повторно подгоняет зубы и глаза, используя положения вершин, считанные из файла DNA лица. Форма головы определяется телом,
а не DNA — из DNA берутся только зубы (индекс сетки 1), левый глаз (3) и правый глаз (4).
Вызвается после ConformBody.
@param InMetaHumanCharacter  Персонаж, состояние лица которого будет обновлено.
@param InFaceDnaFilePath     Путь к файлу DNA лица для извлечения вершин зубов и глаз.
@return true, если состояние лица успешно обновлено.

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:FitFaceStateFromBodyWithEyesTeethDNA ``

## `` MetaHumanCharacterEditorSubsystem:FitFaceStateFromBodyWithEyesTeethTemplate ``

Обновляет состояние лица, чтобы оно соответствовало текущему состоянию тела, и при необходимости повторно подгоняет зубы и/или глаза, используя вершины, извлечённые
из предоставленных объектов сетки шаблона. Вызвается после ConformBody.
@param InMetaHumanCharacter  Персонаж, состояние лица которого будет обновлено.
@param InTeethMesh           Необязательная статичная или скелетная сетка в топологии зубов MetaHuman. Чтобы пропустить, передается значение null.
@param InLeftEyeMesh         Необязательная статичная или скелетная сетка в топологии левого глаза MetaHuman. Чтобы пропустить, передается значение null.
@param InRightEyeMesh        Необязательная статичная или скелетная сетка в топологии правого глаза MetaHuman. Чтобы пропустить, передается значение null.
@param bInMatchVerticesByUVs Если true, использовать соответствие UV-развёртки для сопоставления вершин шаблона с порядком архетипа DNA.
@return true, если состояние лица успешно обновлено.

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:FitFaceStateFromBodyWithEyesTeethTemplate ``

## `` MetaHumanCharacterEditorSubsystem:FitStateToTargetVertices ``

@brief Подогнать персонажа под заданные вершины.

Требует, чтобы персонаж был добавлен для редактирования с помощью TryAddObjectToEdit

@param InCharacter Подгоняемый персонаж
@param InParams Параметры, определяющие процесс подгонки, а также сетки
@return Возвращает true, если операция успешно выполнена; иначе — false

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:FitStateToTargetVertices ``

## `` MetaHumanCharacterEditorSubsystem:GetBodyConstraints ``

@brief Получает список ограничений тела из базовой параметрической модели тела

Требует, чтобы персонаж был добавлен для редактирования с помощью TryAddObjectToEdit

@param InCharacter Персонаж, для которого получаются ограничения тела
@param bScaleMeasurementRangesWithHeight масштаб измерения по высоте, помогающий сохранять реалистичные пропорции модели
@return Возвращает список ограничений тела, предоставляемых базовой параметрической моделью тела

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:GetBodyConstraints ``

## `` MetaHumanCharacterEditorSubsystem:GetFaceLandmarks ``

@brief Получает расположение ориентиров лица для указанного персонажа.

Требует, чтобы персонаж был добавлен для редактирования с помощью TryAddObjectToEdit

@param InCharacter Персонаж, для которого получаются ориентиры
@param OutFaceLandmarks Список расположений ориентиров лица

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:GetFaceLandmarks ``

## `` MetaHumanCharacterEditorSubsystem:GetFaceModelCoefficients ``

@brief Получает коэффициенты лежащей в основе модели лица указанного персонажа.

Требует добавления персонажа для редактирования с помощью TryAddObjectToEdit

@param InCharacter Персонаж, для которого получаются коэффициенты
@param OutCoefficients Заполняемый массив коэффициентов

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:GetFaceModelCoefficients ``

## `` MetaHumanCharacterEditorSubsystem:GetJointsForBodyConformingFromDNA ``

Получить данные шарнира тела для приведения в соответствие (из пути к файлам DNA).
Подходит для использования на Python и при работе со схемами Blueprint.

@param InBodyDnaFilePath             Абсолютный путь к файлу DNA тела
@param OutJointWorldTranslations     При успешном выполнении будет содержать значения переноса шарниров тела в координатах мира
@param OutJointRotations             При успешном выполнении будет содержать значения вращения шарниров тела
@return EImportErrorCode::Success в случае успеха, в противном случае — код ошибки с информацией о сбое

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:GetJointsForBodyConformingFromDNA ``

## `` MetaHumanCharacterEditorSubsystem:GetMeshDataForConforming ``

Извлечение вершин топологии и индексов треугольников из статичной или скелетной сетки.
Использует MeshDescription для возврата тех же данных, которые интерактивный инструмент подгонки использует внутри себя.
@param InMesh Исходная сетка (UStaticMesh или USkeletalMesh)
@param OutVertices Положения вершин топологии
@param OutTriangleIndices Индексы треугольников (3 на треугольник, ссылаются на OutVertices)
@return true, если извлечение выполнено успешно

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:GetMeshDataForConforming ``

## `` MetaHumanCharacterEditorSubsystem:GetMeshForBodyConformingFromDNA ``

Получить вершины сетки тела для приведения в соответствие (из путей к файлам DNA).

@param InMetaHumanCharacter  Персонаж для приведения в соответствие
@param InBodyDnaFilePath     Абсолютный путь к файлу DNA тела
@param InHeadDnaFilePath     Абсолютный путь к файлу DNA головы (необязательно, для пропуска следует передать пустую строку)
@param OutVertices           При успешном выполнении содержит вершины сетки тела
@return EImportErrorCode::Success в случае успеха, в противном случае — код ошибки с информацией о сбое

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:GetMeshForBodyConformingFromDNA ``

## `` MetaHumanCharacterEditorSubsystem:GetPresetBodyKeyPoints ``

Получить ключевые точки заготовки из API MetaHumanCreator (тело или голова) без их фиксации

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:GetPresetBodyKeyPoints ``

## `` MetaHumanCharacterEditorSubsystem:GetPreviewCollection ``

Возвращает коллекцию, используемую для создания предпросмотра персонажа.

Если персонаж не редактируется активно (т. е. функция TryAddObjectToEdit не была вызвана)
то будет возвращено значение nullptr, в противном случае всегда возвращается допустимая коллекция.

@param InCharacter Персонаж, для которого запрашивается коллекция предпросмотра.
@return Коллекция предпросмотра или nullptr, если InCharacter равен null
или не был добавлен для редактирования.

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:GetPreviewCollection ``

## `` MetaHumanCharacterEditorSubsystem:ImportBodyWholeRig ``

Импортировать тело как полностью оснащённого персонажа из путей к файлам DNA; устанавливает для персонажа фиксированный тип тела

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:ImportBodyWholeRig ``

## `` MetaHumanCharacterEditorSubsystem:ImportFromFaceDna ``

@brief Подгоняет состояние лица персонажа к DNA вводимого лица или импортирует DNA «как есть» в зависимости от доступных вариантов

Требует, чтобы персонаж для редактирования был добавлен с помощью TryAddObjectToEdit

@param InCharacter Персонаж, в который импортируется DNA
@param InDNAFilePath Путь к импортируемому файлу DNA
@param InImportParams Настройки выполнения операции импорта
@return Возвращает код, указывающий на удачное или неудачное выполнение

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:ImportFromFaceDna ``

## `` MetaHumanCharacterEditorSubsystem:ImportFromIdentity ``

Подгоняет состояние лица персонажа для соответствия сетке ресурса персоны ввода.
Подходит для использования на Python и при работе со схемами Blueprint.

@param InMetaHumanCharacter  Персонаж для импорта
@param InMetaHumanIdentity   Ресурс персоны MetaHuman для импорта
@param InImportParams        Параметры для управления импортом
@return EImportErrorCode::Success в случае успеха, в противном случае — код ошибки с информацией о сбое

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:ImportFromIdentity ``

## `` MetaHumanCharacterEditorSubsystem:ImportFromTemplate ``

@brief Подгоняет состояние лица персонажа для соответствия сетке входного ресурса. Это должна быть скелетная или статичная сетка с корректным количеством вершин.

Кроме того, для статичной сетки пользователь может (опционально) передать до трёх дополнительных сеток для правого глаза, левого глаза и зубов, и эти сетки
будут использоваться для подгонки, если не будут пустыми. Если дополнительные сетки присутствуют, будут использоваться именно они, и флаги в настройках импорта статичной сетки будут игнорироваться.
Сетки для глаз и зубов должны содержать корректное количество вершин для MetaHuman.

@param InCharacter Персонаж, в который импортируются сетки шаблона
@param InTemplateMesh Сетка головы (статичная или скелетная), которая должна соответствовать топологии сетки головы MetaHuman
@param InTemplateLeftEyeMesh Если не nullptr, это статичная сетка левого глаза, которая должна соответствовать топологии сетки левого глаза MetaHuman
@param InTemplateRightEyeMesh Если не nullptr, это статичная сетка правого глаза, которая должна соответствовать топологии сетки правого глаза MetaHuman
@param InTemplateTeethMesh это статичная сетка зубов, которая должна соответствовать топологии сетки зубов MetaHuman
@param InImportParams Параметры подгонки
@return Возвращает код, указывающий на удачное или неудачное выполнение

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:ImportFromTemplate ``

## `` MetaHumanCharacterEditorSubsystem:IsObjectAddedForEditing ``

Возвращает значение true, если объект зарегистрирован для редактирования

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:IsObjectAddedForEditing ``

## `` MetaHumanCharacterEditorSubsystem:OnEditPreviewCollection ``

Любой код, изменяющий коллекцию предпросмотра для персонажа, должен вызывать эту функцию
после выполнения изменений, чтобы применить их к ресурсу персонажа.

@param InCharacter Персонаж, чья коллекция предпросмотра была отредактирована.

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:OnEditPreviewCollection ``

## `` MetaHumanCharacterEditorSubsystem:RemoveFaceRig ``

Удалить лицевой каркас из InCharacter, вернув лицевую сетку к архетипу
DNA и отменив регистрацию всех целевых объектов морфинга.

@param InCharacter Персонаж, из которого нужно удалить лицевой каркас. Если null, действие не выполняется.

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:RemoveFaceRig ``

## `` MetaHumanCharacterEditorSubsystem:RemoveObjectToEdit ``

Сообщает подсистеме, что персонаж больше не редактируется.
Выгружает модель синтеза текстуры, когда из подсистемы
удаляется последнрий редактируемый объект

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:RemoveObjectToEdit ``

## `` MetaHumanCharacterEditorSubsystem:RequestAutoRigging ``

@brief Создать запрос для автоматической оснастки персонажа

Требует, чтобы персонаж был добавлен для редактирования с помощью TryAddObjectToEdit

@param InCharacter Персонаж для автоматической оснастки
@param InParams Параметры, определяющие процесс автоматической оснастки

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:RequestAutoRigging ``

## `` MetaHumanCharacterEditorSubsystem:RequestTextureSources ``

@brief Запрос текстур высокого разрешения для заданного персонажа.

Эта функция ничегно не делает, если уже существует ожидающий выполнения запрос

@param InCharacter Персонаж, для которого запрашивваются текстуры
@param InParams Параметры, контролирующие запрос

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:RequestTextureSources ``

## `` MetaHumanCharacterEditorSubsystem:RunCharacterEditorPipelineForPreview ``

Запускает конвейер редактора (качество предпросмотра) для заданного персонажа. Использовать при внесении изменений, которые должны отражаться в предпросмотре

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:RunCharacterEditorPipelineForPreview ``

## `` MetaHumanCharacterEditorSubsystem:SetBodyConstraints ``

@brief Задать ограничения тела и оценить параметрическое тело

Требует, чтобы персонаж был добавлен для редактирования с помощью TryAddObjectToEdit

@param InCharacter Персонаж для обновления ограничений
@param InBodyContrains Список ограничений тела для применения к персонажу

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:SetBodyConstraints ``

## `` MetaHumanCharacterEditorSubsystem:SetBodyJoints ``

Задать пользовательские шарниры тела

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:SetBodyJoints ``

## `` MetaHumanCharacterEditorSubsystem:SetBodyMesh ``

Задать пользовательскую нейтральную сетку тела

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:SetBodyMesh ``

## `` MetaHumanCharacterEditorSubsystem:SetFaceModelCoefficients ``

@brief Задаёт коэффициенты лежащей в основе модели лица указанного персонажа.

Требует добавления персонажа для редактирования с помощью TryAddObjectToEdit

@param InCharacter Обновляемый персонаж
@param InCoefficients Применяемые персонажи

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:SetFaceModelCoefficients ``

## `` MetaHumanCharacterEditorSubsystem:SpawnMetaHumanActor ``

@brief Создаёт актор редактора MetaHuman на основном уровне редактора

Созданный актор будет отражать любые изменения персонажа, пока он добавлен в подсистему
@param bKeepTransient Если true, созданный актор сохраняет свой флаг RF_Transient и не будет сохраняться на уровне

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:SpawnMetaHumanActor ``

## `` MetaHumanCharacterEditorSubsystem:TrackFaceLandmarksFromImage ``

Выполняет обнаружение ориентиров лица на изображении и возвращает контурные кривые отслеживания.
Используйте с фронтальным портретным изображением целевой сетки — обычно это результат отрисовки SceneCapture2D.
 Первый вызов после запуска редактора синхронно
загружает модели NNE для отслеживания контура лица (ресурс отслеживания по умолчанию),
поэтому это может занять несколько секунд; последующие вызовы используют кэшированные модели и выполняются быстро.
@param InImageData Необработанные данные пикселей (в формате BGRA8); длина должна быть равна InWidth * InHeight.
@param InWidth Ширина изображения в пикселях.
@param InHeight Высота изображения в пикселях.
@param OutCurveTrackingPoints Именованные контурные кривые (двумерные точки в пространстве изображения).
@return true, если были обнаружены какие-либо ориентиры; false при недопустимых входных данных, ошибке загрузки модели или если лицо не найдено.

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:TrackFaceLandmarksFromImage ``

## `` MetaHumanCharacterEditorSubsystem:TranslateFaceLandmarks ``

@brief Преобразует ориентиры лица на заданные значения дельты

Требует, чтобы персонаж был добавлен для редактирования с помощью TryAddObjectToEdit
Количество индексов ориентиров и значений дельты должно совпадать


@param InCharacter Персонаж, для которого преобразуются ориентиры
@param InLandmarkIndices Индекс каждого преобразуемого ориентира
@param InDeltas Список значений дельты преобразования, применяемых к каждому ориентиру

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:TranslateFaceLandmarks ``

## `` MetaHumanCharacterEditorSubsystem:TryAddObjectToEdit ``

Регистрирует объект для редактирования. Первый регистрируемый объект также
будет загружать модель синтеза текстуры для её использования

Большинство функций взятия персонажа этого класса требуют предварительной регистрации
персонажа для редактирования.

Вызвать RemoveObjectToEdit после завершения редактирования. Если TryAddObjectToEdit возвращает значение false,
персонаж не регистрируется, и поэтому нет необходимости вызова RemoveObjectToEdit.

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEditorSubsystem:TryAddObjectToEdit ``

## `` MetaHumanCharacterEnvironmentLightRig:SetRotation ``

Задаёт вращение устройства для освещения

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterEnvironmentLightRig:SetRotation ``

## `` MetaHumanCharacterExportBlueprintLibrary:ExportDCC ``

Экспортировать персонаж MetaHuman как пакет для создания цифрового контента во внешнюю папку на диске.

Создать архив/каталог, содержащий ресурсы MetaHuman для использования в инструментах для создания цифрового контента.
Персонаж должен быть корректным и иметь настроенную каркасную анимацию.

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterExportBlueprintLibrary:ExportDCC ``

## `` MetaHumanCharacterExportBlueprintLibrary:ExportDNA ``

Экспортировать ресурсы MetaHuman DNA (голова и (или) тело) в контент проекта.

Создаёт отдельные ресурсы UDNA.
Персонаж должен быть допустимым. Для экспорта DNA головы требуется DNA лица.
Как минимум один из bDNAHead/bDNABody должен быть true.

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterExportBlueprintLibrary:ExportDNA ``

## `` MetaHumanCharacterExportBlueprintLibrary:ExportGeometry ``

Экспортировать геометрию MetaHuman (скелетные сетки) в контент проекта.

Создаёт автономные ресурсы скелетной сетки с материалами, привязанными к постоянной топологии.
Персонаж должен быть корректным и доступным для редактирования. Как минимум у одного варианта сетки в параметрах должно быть задано значение true.

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterExportBlueprintLibrary:ExportGeometry ``

## `` MetaHumanCharacterExportBlueprintLibrary:ExportMaterials ``

Экспортировать материалы MetaHuman как постоянные ресурсы MIC в контент проекта.

Генерирует ресурсы персонажа, сохраняет текстуры, создаёт MIC для всех ячеек материалов лица и тела
и при необходимости применяет экспортированные материалы как переопределения на ресурсе персонажа.
Персонаж должен быть допустимым и иметь текстуры высокого разрешения.

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterExportBlueprintLibrary:ExportMaterials ``

## `` MetaHumanCharacterExportBlueprintLibrary:ExportPosedDNA ``

Экспортирует комбинированную позу DNA, полученную в результате предыдущего вызова ConformToTargetMeshes.

Считывает состояние позы тела, сохранённое для персонажа по ключу InParams.TargetMeshKey, преобразует
его в комбинированную DNA головы и тела через FState::StateToDna(BaseDNA, bIsCombine=true,
bUsePosedJoints=true) и записывает как ресурс UDNA по пути ProjectPath и/или файл .dna 
в ExternalPath. Это эквивалент кнопки "Сохранить позу" в редакторе (выполняемый без графического интерфейса),
расположенной в разделе действий ручного решения инструмента импорта сетки

Персонаж должен быть корректным, а функция ConformToTargetMeshes должна была быть вызвана с соответствующим TargetMeshKey.

`` /Script/MetaHumanCharacterEditor.MetaHumanCharacterExportBlueprintLibrary:ExportPosedDNA ``

