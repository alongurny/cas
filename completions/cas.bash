# Completions of cas for bash, printed by `cas completions bash`.
_cas() {
    local cur=${COMP_WORDS[COMP_CWORD]} prev=${COMP_WORDS[COMP_CWORD-1]} cmd= at=0 i skip=0
    for ((i = 1; i < COMP_CWORD; i++)); do
        if ((skip)); then skip=0; continue; fi
        case ${COMP_WORDS[i]} in
            --store|--token-file|--ca|--meta|-j|-H|-n|--author|--notes|--annotate|--as|--tag|--change|--changelog|--from|--cert|--key|--max-body|--project|--root|--env|--budget|--slowest) skip=1 ;;
            -*) ;;
            *) cmd=${COMP_WORDS[i]}; at=$i; break ;;
        esac
    done
    case $prev in
        --store) COMPREPLY=($(compgen -f -- "$cur")); return ;;
        --token-file) COMPREPLY=($(compgen -f -- "$cur")); return ;;
        --ca) COMPREPLY=($(compgen -f -- "$cur")); return ;;
        --meta) COMPREPLY=($(compgen -f -- "$cur")); return ;;
        -j) COMPREPLY=(); return ;;
        -H) COMPREPLY=($(compgen -W "$(command cas __histories 2>/dev/null)" -- "$cur")); return ;;
        -n) COMPREPLY=(); return ;;
        --author) COMPREPLY=(); return ;;
        --notes) COMPREPLY=($(compgen -f -- "$cur")); return ;;
        --annotate) COMPREPLY=($(compgen -f -- "$cur")); return ;;
        --as) COMPREPLY=($(compgen -W "$(command cas __histories 2>/dev/null)" -- "$cur")); return ;;
        --tag) COMPREPLY=(); return ;;
        --change) COMPREPLY=($(compgen -W 'breaking feature patch security' -- "$cur")); return ;;
        --changelog) COMPREPLY=($(compgen -f -- "$cur")); return ;;
        --from) COMPREPLY=(); return ;;
        --cert) COMPREPLY=($(compgen -f -- "$cur")); return ;;
        --key) COMPREPLY=($(compgen -f -- "$cur")); return ;;
        --max-body) COMPREPLY=(); return ;;
        --project) COMPREPLY=(); return ;;
        --root) COMPREPLY=($(compgen -f -- "$cur")); return ;;
        --env) COMPREPLY=(); return ;;
        --budget) COMPREPLY=(); return ;;
        --slowest) COMPREPLY=(); return ;;
    esac
    if [[ $cur == -* ]]; then
        local opts='--store --token-file --ca --meta -j -H -n --help --version'
        case $cmd in
            commit) opts+=' --author --notes --annotate' ;;
            status) opts+=' --diff' ;;
            stash) opts+=' --author' ;;
            diff) opts+=' --annotated' ;;
            prove) opts+=' --all --quiet' ;;
            verify) opts+=' --all --quiet --from' ;;
            merge) opts+=' --author' ;;
            push) opts+=' --as' ;;
            pull) opts+=' --as' ;;
            publish) opts+=' --tag --change --changelog --as' ;;
            import-git) opts+=' --as' ;;
            gc) opts+=' --full' ;;
            serve) opts+=' --cert --key --open --max-body --prove' ;;
            lean) opts+=' --root --env --closure --budget --all --quiet --failed --slowest' ;;
        esac
        COMPREPLY=($(compgen -W "$opts" -- "$cur"))
        return
    fi
    case $cmd in
        '') COMPREPLY=($(compgen -W 'commit status reset clean stash watch checkout sparse log ls diff notes manifest prove verify summary path-log last-modified merge-base merge rebase push pull publish compatible import-git gc fsck rehash objects show annotated serve access lean signup login whoami password account token org projects project histories blame checks proposal issue release mirror events help completions version' -- "$cur")) ;;
        help) COMPREPLY=($(compgen -W 'commit status reset clean stash watch checkout sparse log ls diff notes manifest prove verify summary path-log last-modified merge-base merge rebase push pull publish compatible import-git gc fsck rehash objects show annotated serve access lean signup login whoami password account token org projects project histories blame checks proposal issue release mirror events help completions version' -- "$cur")) ;;
        merge|rebase) COMPREPLY=($(compgen -W "$(command cas __histories 2>/dev/null)" -- "$cur")) ;;
        commit) COMPREPLY=($(compgen -f -- "$cur")) ;;
        status) COMPREPLY=($(compgen -f -- "$cur")) ;;
        reset) COMPREPLY=($(compgen -f -- "$cur")) ;;
        clean) COMPREPLY=($(compgen -f -- "$cur")) ;;
        stash) COMPREPLY=($( ((COMP_CWORD == at + 1)) && compgen -W 'pop' -- "$cur") $(compgen -f -- "$cur")) ;;
        watch) COMPREPLY=($(compgen -f -- "$cur")) ;;
        checkout) COMPREPLY=($(compgen -f -- "$cur")) ;;
        sparse) COMPREPLY=($(compgen -f -- "$cur")) ;;
        push) COMPREPLY=($(compgen -f -- "$cur")) ;;
        pull) COMPREPLY=($(compgen -f -- "$cur")) ;;
        import-git) COMPREPLY=($(compgen -f -- "$cur")) ;;
        annotated) COMPREPLY=($( ((COMP_CWORD == at + 1)) && compgen -W 'make show' -- "$cur") $(compgen -f -- "$cur")) ;;
        serve) COMPREPLY=($(compgen -f -- "$cur")) ;;
        access) COMPREPLY=($( ((COMP_CWORD == at + 1)) && compgen -W 'show user grant revoke' -- "$cur") ) ;;
        lean) COMPREPLY=($( ((COMP_CWORD == at + 1)) && compgen -W 'import prove check show axioms report' -- "$cur") $(compgen -f -- "$cur")) ;;
        account) COMPREPLY=($( ((COMP_CWORD == at + 1)) && compgen -W 'edit' -- "$cur") ) ;;
        token) COMPREPLY=($( ((COMP_CWORD == at + 1)) && compgen -W 'list make revoke' -- "$cur") ) ;;
        org) COMPREPLY=($( ((COMP_CWORD == at + 1)) && compgen -W 'create member' -- "$cur") ) ;;
        project) COMPREPLY=($( ((COMP_CWORD == at + 1)) && compgen -W 'create show delete fork edit member protect gate label webhook runner' -- "$cur") ) ;;
        proposal) COMPREPLY=($( ((COMP_CWORD == at + 1)) && compgen -W 'list open show edit close reopen approve merge thread reply resolve promote' -- "$cur") ) ;;
        issue) COMPREPLY=($( ((COMP_CWORD == at + 1)) && compgen -W 'list open show comment edit close reopen label' -- "$cur") ) ;;
        release) COMPREPLY=($( ((COMP_CWORD == at + 1)) && compgen -W 'list publish archive' -- "$cur") ) ;;
        mirror) COMPREPLY=($( ((COMP_CWORD == at + 1)) && compgen -W 'add pull' -- "$cur") ) ;;
        completions) COMPREPLY=($( ((COMP_CWORD == at + 1)) && compgen -W 'fish bash zsh' -- "$cur") ) ;;
    esac
}
complete -o filenames -F _cas cas
