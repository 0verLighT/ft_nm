orb:
	orb create --arch amd64 ubuntu:22.04 ft-nm && orb -m ft-nm ./.orb/setup.sh

fclean-orb:
	orb delete ft-nm -f

ssh-terminal:
	ssh ft-nm@orb

.PHONY: orb fclean-orb
