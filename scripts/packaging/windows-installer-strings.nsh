; Texts of the installer that NSIS does not translate itself.
; product is the app's name as shown in the app (app-title in roamkey-i18n).

!macro STRINGS lang product close_running close_failed unsupported
  LangString product ${LANG_${lang}} "${product}"
  LangString close_running ${LANG_${lang}} "${close_running}"
  LangString close_failed ${LANG_${lang}} "${close_failed}"
  LangString unsupported ${LANG_${lang}} "${unsupported}"
!macroend

!insertmacro STRINGS ENGLISH "RoamKey" "RoamKey is running. Click OK to quit it and continue." "RoamKey is still running. Quit it, then try again." "RoamKey needs 64-bit Windows 10 or later."
!insertmacro STRINGS SIMPCHINESE "漫键" "漫键正在运行。点击“确定”将退出漫键并继续。" "漫键仍在运行。请先退出漫键，然后重试。" "漫键需要 64 位的 Windows 10 或更高版本。"
!insertmacro STRINGS TRADCHINESE "漫鍵" "漫鍵正在執行。點選「確定」會結束漫鍵並繼續。" "漫鍵仍在執行。請先結束漫鍵，然後再試一次。" "漫鍵需要 64 位元的 Windows 10 或以上版本。"
!insertmacro STRINGS JAPANESE "RoamKey" "RoamKeyが実行中です。［OK］をクリックすると、RoamKeyを終了して続行します。" "RoamKeyがまだ実行中です。RoamKeyを終了してから、もう一度お試しください。" "RoamKeyには64ビット版のWindows 10以降が必要です。"
!insertmacro STRINGS KOREAN "RoamKey" "RoamKey가 실행 중입니다. ‘확인’을 클릭하면 RoamKey를 종료하고 계속합니다." "RoamKey가 아직 실행 중입니다. RoamKey를 종료한 후 다시 시도하세요." "RoamKey를 사용하려면 64비트 Windows 10 이상이 필요합니다."
!insertmacro STRINGS FRENCH "RoamKey" "RoamKey est en cours d’exécution. Cliquez sur OK pour quitter l’application et continuer." "RoamKey est toujours en cours d’exécution. Quittez l’application, puis réessayez." "RoamKey nécessite Windows 10 64 bits ou une version ultérieure."
!insertmacro STRINGS GERMAN "RoamKey" "RoamKey wird gerade ausgeführt. Klicken Sie auf „OK“, um RoamKey zu beenden und fortzufahren." "RoamKey wird noch ausgeführt. Beenden Sie RoamKey und versuchen Sie es erneut." "RoamKey benötigt die 64-Bit-Version von Windows 10 oder neuer."
!insertmacro STRINGS SPANISH "RoamKey" "RoamKey se está ejecutando. Haz clic en Aceptar para salir de RoamKey y continuar." "RoamKey sigue en ejecución. Sal de RoamKey e inténtalo de nuevo." "RoamKey necesita Windows 10 de 64 bits o una versión posterior."
!insertmacro STRINGS PORTUGUESEBR "RoamKey" "O RoamKey está em execução. Clique em OK para encerrá-lo e continuar." "O RoamKey ainda está em execução. Encerre-o e tente novamente." "O RoamKey requer o Windows 10 de 64 bits ou posterior."
!insertmacro STRINGS ITALIAN "RoamKey" "RoamKey è in esecuzione. Fai clic su OK per uscire da RoamKey e continuare." "RoamKey è ancora in esecuzione. Esci da RoamKey e riprova." "RoamKey richiede Windows 10 a 64 bit o versioni successive."
!insertmacro STRINGS DUTCH "RoamKey" "RoamKey is actief. Klik op OK om RoamKey te stoppen en door te gaan." "RoamKey is nog steeds actief. Stop RoamKey en probeer het opnieuw." "RoamKey vereist de 64-bits versie van Windows 10 of nieuwer."
!insertmacro STRINGS POLISH "RoamKey" "Aplikacja RoamKey jest uruchomiona. Kliknij OK, aby ją zakończyć i kontynuować." "Aplikacja RoamKey jest nadal uruchomiona. Zakończ ją i spróbuj ponownie." "RoamKey wymaga 64-bitowego systemu Windows 10 lub nowszego."
!insertmacro STRINGS RUSSIAN "RoamKey" "Приложение RoamKey запущено. Нажмите «ОК», чтобы завершить его и продолжить." "Приложение RoamKey всё ещё запущено. Завершите его и повторите попытку." "Для RoamKey требуется 64-разрядная версия Windows 10 или новее."
!insertmacro STRINGS TURKISH "RoamKey" "RoamKey çalışıyor. RoamKey’den çıkıp devam etmek için Tamam’a tıklayın." "RoamKey hâlâ çalışıyor. RoamKey’den çıkıp yeniden deneyin." "RoamKey için 64 bit Windows 10 veya sonraki bir sürüm gerekir."
!insertmacro STRINGS ARABIC "RoamKey" "تطبيق RoamKey قيد التشغيل. انقر على «موافق» لإنهائه والمتابعة." "لا يزال تطبيق RoamKey قيد التشغيل. قم بإنهائه ثم حاول مرة أخرى." "يتطلب RoamKey نظام Windows 10 بإصدار 64 بت أو أحدث."
!insertmacro STRINGS HINDI "RoamKey" "RoamKey चल रहा है। इसे बंद करके जारी रखने के लिए OK पर क्लिक करें।" "RoamKey अब भी चल रहा है। इसे बंद करें, फिर दोबारा कोशिश करें।" "RoamKey के लिए 64-बिट Windows 10 या उसके बाद का संस्करण ज़रूरी है।"
!insertmacro STRINGS INDONESIAN "RoamKey" "RoamKey sedang berjalan. Klik OK untuk menutup RoamKey dan melanjutkan." "RoamKey masih berjalan. Tutup RoamKey, lalu coba lagi." "RoamKey memerlukan Windows 10 64-bit atau yang lebih baru."
!insertmacro STRINGS VIETNAMESE "RoamKey" "RoamKey đang chạy. Bấm OK để thoát RoamKey và tiếp tục." "RoamKey vẫn đang chạy. Hãy thoát RoamKey rồi thử lại." "RoamKey cần Windows 10 64-bit trở lên."
