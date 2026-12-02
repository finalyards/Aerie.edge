Claude:

```
 2. Muistiin varsinaista WS-protokollaa varten (ei koodia nyt): havainto, ettei "hello" tullut uudelleenyhdistyksessä, on
     tärkeä. Kun Edgen ja Minin välistä protokollaa suunnitellaan, kaikki yhteyskohtainen alustus (esim. tunnistautuminen tai
     tilan synkronointi) pitää tehdä jokaisen Connected-tapahtuman yhteydessä eikä vain kerran käynnistyksessä. Minin puolella
     sama laite voi hetkellisesti näkyä kahdella yhteydellä (vanha puoliavoin ja uusi). Siksi Minin kannattaa tunnistaa laite
     sertifikaatin CN:stä ja korvata vanha yhteys uudella.
```

