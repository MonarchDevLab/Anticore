; Texts of the Anticore installer that Tauri does not provide.
!macro AnticoreStrings LANG WELCOME WELCOMESUB INTRO FINISH FINISHSUB RUN BACK NEXT INUSE DNSFAIL
  LangString acWelcome ${LANG} "${WELCOME}"
  LangString acWelcomeSub ${LANG} "${WELCOMESUB}"
  LangString acIntro ${LANG} "${INTRO}"
  LangString acFinish ${LANG} "${FINISH}"
  LangString acFinishSub ${LANG} "${FINISHSUB}"
  LangString acRun ${LANG} "${RUN}"
  LangString acBack ${LANG} "${BACK}"
  LangString acNext ${LANG} "${NEXT}"
  LangString acInUse ${LANG} "${INUSE}"
  LangString acDnsFailed ${LANG} "${DNSFAIL}"
!macroend

!insertmacro AnticoreStrings ${LANG_ENGLISH} "Install Anticore" "Version ${VERSION}" \
  "If Anticore is running, Windows asks for administrator approval to stop it. A running Anticore service is started again afterwards.$\r$\n$\r$\nYour profiles, site list and settings are kept." \
  "Anticore is ready" "The installation is complete." "Open Anticore" "Back" "Next" \
  "Anticore is still running and its files are in use. Administrator approval is needed to stop it." \
  "Your previous DNS settings could not be restored. Administrator approval is needed.$\n$\nIgnore removes Anticore and leaves the current DNS settings in place."
!insertmacro AnticoreStrings ${LANG_TURKISH} "Anticore'u yükle" "Sürüm ${VERSION}" \
  "Anticore çalışıyorsa Windows onu durdurmak için yönetici onayı ister. Çalışan Anticore servisi yüklemeden sonra yeniden başlatılır.$\r$\n$\r$\nProfilleriniz, site listeniz ve ayarlarınız korunur." \
  "Anticore hazır" "Yükleme tamamlandı." "Anticore'u aç" "Geri" "İleri" \
  "Anticore hâlâ çalışıyor ve dosyaları kullanımda. Durdurmak için yönetici onayı gerekir." \
  "Önceki DNS ayarlarınız geri yüklenemedi. Yönetici onayı gerekir.$\n$\nYoksay, Anticore'u kaldırır ve şu anki DNS ayarlarını olduğu gibi bırakır."
!insertmacro AnticoreStrings ${LANG_GERMAN} "Anticore installieren" "Version ${VERSION}" \
  "Wenn Anticore läuft, bittet Windows um eine Administratorfreigabe, um es zu beenden. Ein laufender Anticore-Dienst wird danach wieder gestartet.$\r$\n$\r$\nProfile, Seitenliste und Einstellungen bleiben erhalten." \
  "Anticore ist bereit" "Die Installation ist abgeschlossen." "Anticore öffnen" "Zurück" "Weiter" \
  "Anticore läuft noch und seine Dateien werden verwendet. Zum Beenden ist eine Administratorfreigabe nötig." \
  "Die vorherigen DNS-Einstellungen konnten nicht wiederhergestellt werden. Eine Administratorfreigabe ist nötig.$\n$\nIgnorieren entfernt Anticore und behält die aktuellen DNS-Einstellungen bei."
!insertmacro AnticoreStrings ${LANG_FRENCH} "Installer Anticore" "Version ${VERSION}" \
  "Si Anticore est en cours d'exécution, Windows demande l'accord d'un administrateur pour l'arrêter. Un service Anticore actif est ensuite relancé.$\r$\n$\r$\nVos profils, votre liste de sites et vos réglages sont conservés." \
  "Anticore est prêt" "L'installation est terminée." "Ouvrir Anticore" "Précédent" "Suivant" \
  "Anticore est encore en cours d'exécution et ses fichiers sont utilisés. L'accord d'un administrateur est nécessaire pour l'arrêter." \
  "Vos réglages DNS précédents n'ont pas pu être rétablis. L'accord d'un administrateur est nécessaire.$\n$\nIgnorer supprime Anticore et conserve les réglages DNS actuels."
!insertmacro AnticoreStrings ${LANG_RUSSIAN} "Установка Anticore" "Версия ${VERSION}" \
  "Если Anticore запущен, Windows запросит разрешение администратора, чтобы его остановить. Работающая служба Anticore затем запустится снова.$\r$\n$\r$\nПрофили, список сайтов и настройки сохранятся." \
  "Anticore готов" "Установка завершена." "Открыть Anticore" "Назад" "Далее" \
  "Anticore ещё работает, и его файлы используются. Чтобы остановить его, нужно разрешение администратора." \
  "Не удалось восстановить прежние настройки DNS. Нужно разрешение администратора.$\n$\nКнопка «Пропустить» удалит Anticore и оставит текущие настройки DNS."

; Corrections to the texts that ship with Tauri and NSIS; the last definition wins.
!pragma warning push
!pragma warning disable 6030
LangString uninstallApp ${LANG_TURKISH} "Anticore'u kaldır"
LangString addOrReinstall ${LANG_TURKISH} "Yeniden yükle"
LangString alreadyInstalled ${LANG_TURKISH} "Anticore zaten yüklü"
LangString alreadyInstalled ${LANG_FRENCH} "Déjà installé"
LangString choowHowToInstall ${LANG_FRENCH} "Choisissez comment installer Anticore."
LangString MUI_UNTEXT_FINISH_TITLE ${LANG_TURKISH} "Kaldırma tamamlandı"
LangString MUI_UNTEXT_UNINSTALLING_SUBTITLE ${LANG_TURKISH} "Lütfen Anticore kaldırılırken bekleyin."
LangString older ${LANG_GERMAN} "ältere"
LangString unknown ${LANG_GERMAN} "unbekannte"
!pragma warning pop
