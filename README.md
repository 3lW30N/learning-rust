# Consigne
Créer un programme qui :
- Définit une `struct Contact` avec les champs `nom: String, email: String` et `age: u8`
- Crée un `Vec<Contact>` avec 3 contacts en dur au démarrage
- Implémente une fonction `afficher_tous` qui affiche chaque contact formaté proprement
- Implémente une fonction `rechercher` qui prend un `&str` et retourne un `Option<&Contact>` :
le premier contact dont le nom contient la chaîne donnée
- Dans le `main`, affiche tous les contacts, puis effectue une recherche et gère les deux cas du `Option` avec un match